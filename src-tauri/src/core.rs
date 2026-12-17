
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
#[cfg(not(windows))]
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter};

const HOST_JS: &str = include_str!("../core/host.cjs");

type Pending = Arc<Mutex<HashMap<u64, Sender<Value>>>>;

pub struct Core {
    inner: Mutex<Option<Running>>,
    seq: AtomicU64,
    pub dir: Mutex<Option<PathBuf>>,
}

struct Running {
    child: Proc,
    stdin: Box<dyn Write + Send>,
    pending: Pending,
}

#[cfg(windows)]
struct Proc(windows::Win32::Foundation::HANDLE);
#[cfg(windows)]
unsafe impl Send for Proc {}

#[cfg(windows)]
impl Proc {
    fn kill(&mut self) -> std::io::Result<()> {
        unsafe {
            let _ = windows::Win32::System::Threading::TerminateProcess(self.0, 1);
        }
        Ok(())
    }
    fn alive(&mut self) -> bool {
        unsafe { windows::Win32::System::Threading::WaitForSingleObject(self.0, 0) == windows::Win32::Foundation::WAIT_TIMEOUT }
    }
}

#[cfg(windows)]
impl Drop for Proc {
    fn drop(&mut self) {
        unsafe {
            let _ = windows::Win32::Foundation::CloseHandle(self.0);
        }
    }
}

#[cfg(not(windows))]
struct Proc(Child);
#[cfg(not(windows))]
impl Proc {
    fn kill(&mut self) -> std::io::Result<()> {
        self.0.kill()
    }
    fn alive(&mut self) -> bool {
        matches!(self.0.try_wait(), Ok(None))
    }
}

#[cfg(windows)]
fn spawn_core(dir: &Path, script: &Path) -> Result<(Proc, Box<dyn Write + Send>, Box<dyn std::io::Read + Send>), String> {
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::io::FromRawHandle;
    use windows::core::{PCWSTR, PWSTR};
    use windows::Win32::Foundation::{CloseHandle, SetHandleInformation, HANDLE, HANDLE_FLAGS, HANDLE_FLAG_INHERIT};
    use windows::Win32::Security::SECURITY_ATTRIBUTES;
    use windows::Win32::System::Pipes::CreatePipe;
    use windows::Win32::System::Threading::{
        CreateProcessW, CREATE_NO_WINDOW, CREATE_UNICODE_ENVIRONMENT, PROCESS_INFORMATION, STARTF_FORCEOFFFEEDBACK, STARTF_USESTDHANDLES, STARTUPINFOW,
    };

    let wide = |s: &std::ffi::OsStr| s.encode_wide().collect::<Vec<u16>>();
    let exe = dir.join("NOVALauncher.exe");
    let mut cmdline: Vec<u16> = wide(format!("\"{}\" \"{}\"", exe.display(), script.display()).as_ref());
    cmdline.push(0);
    let mut cwd = wide(dir.as_os_str());
    cwd.push(0);
    let mut env: Vec<u16> = Vec::new();
    let mut vars: Vec<(std::ffi::OsString, std::ffi::OsString)> =
        std::env::vars_os().filter(|(k, _)| !k.eq_ignore_ascii_case("ELECTRON_RUN_AS_NODE") && !k.eq_ignore_ascii_case("NOVA_HOST_DIR")).collect();
    vars.push(("ELECTRON_RUN_AS_NODE".into(), "1".into()));
    vars.push(("NOVA_HOST_DIR".into(), dir.as_os_str().to_owned()));
    for (k, v) in vars {
        env.extend(wide(&k));
        env.push('=' as u16);
        env.extend(wide(&v));
        env.push(0);
    }
    env.push(0);

    unsafe {
        let sa = SECURITY_ATTRIBUTES { nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32, lpSecurityDescriptor: std::ptr::null_mut(), bInheritHandle: true.into() };
        let (mut in_r, mut in_w, mut out_r, mut out_w) = (HANDLE::default(), HANDLE::default(), HANDLE::default(), HANDLE::default());
        CreatePipe(&mut in_r, &mut in_w, Some(&sa), 0).map_err(|e| format!("не удалось создать канал ядра: {e}"))?;
        CreatePipe(&mut out_r, &mut out_w, Some(&sa), 0).map_err(|e| format!("не удалось создать канал ядра: {e}"))?;
        let _ = SetHandleInformation(in_w, HANDLE_FLAG_INHERIT.0, HANDLE_FLAGS(0));
        let _ = SetHandleInformation(out_r, HANDLE_FLAG_INHERIT.0, HANDLE_FLAGS(0));

        let si = STARTUPINFOW {
            cb: std::mem::size_of::<STARTUPINFOW>() as u32,
            dwFlags: STARTF_USESTDHANDLES | STARTF_FORCEOFFFEEDBACK,
            hStdInput: in_r,
            hStdOutput: out_w,
            hStdError: HANDLE::default(),
            ..Default::default()
        };
        let mut pi = PROCESS_INFORMATION::default();
        let res = CreateProcessW(
            PCWSTR::null(),
            Some(PWSTR(cmdline.as_mut_ptr())),
            None,
            None,
            true,
            CREATE_NO_WINDOW | CREATE_UNICODE_ENVIRONMENT,
            Some(env.as_ptr() as *const _),
            PCWSTR(cwd.as_ptr()),
            &si,
            &mut pi,
        );
        let _ = CloseHandle(in_r);
        let _ = CloseHandle(out_w);
        if let Err(e) = res {
            let _ = CloseHandle(in_w);
            let _ = CloseHandle(out_r);
            return Err(format!("не удалось запустить ядро: {e}"));
        }
        let _ = CloseHandle(pi.hThread);
        let stdin = std::fs::File::from_raw_handle(in_w.0 as _);
        let stdout = std::fs::File::from_raw_handle(out_r.0 as _);
        Ok((Proc(pi.hProcess), Box::new(stdin), Box::new(stdout)))
    }
}

#[cfg(not(windows))]
fn spawn_core(dir: &Path, script: &Path) -> Result<(Proc, Box<dyn Write + Send>, Box<dyn std::io::Read + Send>), String> {
    let mut child = Command::new(dir.join("NOVALauncher.exe"))
        .arg(script)
        .current_dir(dir)
        .env("ELECTRON_RUN_AS_NODE", "1")
        .env("NOVA_HOST_DIR", dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("не удалось запустить ядро: {e}"))?;
    let stdin = child.stdin.take().ok_or("нет stdin")?;
    let stdout = child.stdout.take().ok_or("нет stdout")?;
    Ok((Proc(child), Box::new(stdin), Box::new(stdout)))
}

impl Default for Core {
    fn default() -> Self {
        Self { inner: Mutex::new(None), seq: AtomicU64::new(1), dir: Mutex::new(None) }
    }
}

impl Drop for Core {
    fn drop(&mut self) {
        if let Some(mut r) = self.inner.lock().unwrap().take() {
            let _ = r.child.kill();
        }
    }
}

fn valid(dir: &Path) -> bool {
    dir.join("NOVALauncher.exe").is_file() && dir.join("resources").join("grandcore.node").is_file()
}

pub fn locate(saved: Option<String>) -> Option<PathBuf> {
    let mut cands: Vec<PathBuf> = Vec::new();
    if let Some(s) = saved.filter(|s| !s.is_empty()) {
        cands.push(PathBuf::from(s));
    }
    #[cfg(windows)]
    {
        use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
        use winreg::RegKey;
        for (hive, key) in [
            (HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Uninstall"),
            (HKEY_LOCAL_MACHINE, r"Software\Microsoft\Windows\CurrentVersion\Uninstall"),
            (HKEY_LOCAL_MACHINE, r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall"),
        ] {
            if let Ok(root) = RegKey::predef(hive).open_subkey(key) {
                for name in root.enum_keys().flatten() {
                    if let Ok(k) = root.open_subkey(&name) {
                        let display: String = k.get_value("DisplayName").unwrap_or_default();
                        if display.to_lowercase().contains("nova") {
                            if let Ok(loc) = k.get_value::<String, _>("InstallLocation") {
                                cands.push(PathBuf::from(loc.trim_matches('"')));
                            }
                        }
                    }
                }
            }
        }
    }
    for drive in ["C", "D", "E", "F"] {
        cands.push(PathBuf::from(format!(r"{drive}:\NOVA RP Launcher")));
        cands.push(PathBuf::from(format!(r"{drive}:\Program Files\NOVA RP Launcher")));
        cands.push(PathBuf::from(format!(r"{drive}:\Games\NOVA RP Launcher")));
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        cands.push(Path::new(&local).join("Programs").join("NOVA RP Launcher"));
    }
    cands.into_iter().find(|d| valid(d))
}

impl Core {
    pub fn start(&self, app: &AppHandle, dir: PathBuf, data_dir: &Path) -> Result<(), String> {
        let mut guard = self.inner.lock().unwrap();
        if guard.is_some() {
            return Ok(());
        }
        std::fs::create_dir_all(data_dir).map_err(|e| e.to_string())?;
        let script = data_dir.join("nova-core-host.cjs");
        std::fs::write(&script, HOST_JS).map_err(|e| e.to_string())?;

        let (child, stdin, stdout) = spawn_core(&dir, &script)?;
        let pending: Pending = Arc::new(Mutex::new(HashMap::new()));

        let p = pending.clone();
        let handle = app.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                let Ok(msg) = serde_json::from_str::<Value>(&line) else { continue };
                if let Some(ev) = msg.get("ev").and_then(Value::as_str) {
                    let _ = handle.emit("core-event", json!({ "channel": ev, "payload": msg["payload"] }));
                } else if let Some(id) = msg.get("id").and_then(Value::as_u64) {
                    if let Some(tx) = p.lock().unwrap().remove(&id) {
                        let _ = tx.send(msg);
                    }
                }
            }
            let _ = handle.emit("core-event", json!({ "channel": "core.exited", "payload": {} }));
        });

        *self.dir.lock().unwrap() = Some(dir);
        *guard = Some(Running { child, stdin, pending });
        Ok(())
    }

    pub fn running(&self) -> bool {
        let mut guard = self.inner.lock().unwrap();
        match guard.as_mut() {
            Some(r) => r.child.alive(),
            None => false,
        }
    }

    pub fn call(&self, ch: &str, args: Vec<Value>, timeout: Duration) -> Result<Value, String> {
        let id = self.seq.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = channel();
        {
            let mut guard = self.inner.lock().unwrap();
            let r = guard.as_mut().ok_or("ядро не запущено")?;
            r.pending.lock().unwrap().insert(id, tx);
            let line = json!({ "id": id, "ch": ch, "args": args }).to_string() + "\n";
            r.stdin.write_all(line.as_bytes()).map_err(|e| e.to_string())?;
            r.stdin.flush().map_err(|e| e.to_string())?;
        }
        let msg = rx.recv_timeout(timeout).map_err(|_| format!("ядро не ответило: {ch}"))?;
        if msg["ok"].as_bool() == Some(true) {
            Ok(msg["result"].clone())
        } else {
            Err(msg["error"].as_str().unwrap_or("ошибка ядра").to_string())
        }
    }
}
