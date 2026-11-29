
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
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
    child: Child,
    stdin: ChildStdin,
    pending: Pending,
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

        let mut cmd = Command::new(dir.join("NOVALauncher.exe"));
        cmd.arg(&script)
            .current_dir(&dir)
            .env("ELECTRON_RUN_AS_NODE", "1")
            .env("NOVA_HOST_DIR", &dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        let mut child = cmd.spawn().map_err(|e| format!("не удалось запустить ядро: {e}"))?;
        let stdin = child.stdin.take().ok_or("нет stdin")?;
        let stdout = child.stdout.take().ok_or("нет stdout")?;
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
            Some(r) => matches!(r.child.try_wait(), Ok(None)),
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
