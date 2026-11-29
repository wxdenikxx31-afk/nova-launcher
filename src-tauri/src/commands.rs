use serde_json::{json, Value};
use std::sync::atomic::Ordering;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

use crate::demo::{Auth, Game, Rng, RESOURCES_SIZE};
use crate::store::Store;
use crate::{content, system};

type Res<T = Value> = Result<T, String>;

async fn wait(ms: u64) {
    let jitter = (ms as f64 * (0.75 + Rng::new().next() * 0.5)) as u64;
    let _ = tauri::async_runtime::spawn_blocking(move || std::thread::sleep(Duration::from_millis(jitter))).await;
}

fn auth_ok(login: &str, extra: Value) -> Value {
    let mut v = json!({ "ok": true, "code": "ok", "message": "", "retryAfter": 0, "login": login });
    if let (Some(base), Some(add)) = (v.as_object_mut(), extra.as_object()) {
        base.extend(add.clone());
    }
    v
}

fn auth_fail(code: &str, message: &str, retry_after: u32) -> Value {
    json!({ "ok": false, "code": code, "message": message, "retryAfter": retry_after, "login": "" })
}

#[tauri::command]
pub fn app_info(app: AppHandle) -> Value {
    let webview = tauri::webview_version().unwrap_or_default();
    json!({
        "version": app.package_info().version.to_string(),
        "platform": std::env::consts::OS,
        "runtime": "tauri",
        "engine": format!("Tauri 2 · WebView2 {}", webview.split('.').next().unwrap_or("")),
    })
}

#[tauri::command]
pub fn app_links() -> Value {
    content::get()["links"].clone()
}

#[tauri::command]
pub fn open_external(app: AppHandle, url: String) -> bool {
    let allowed = url.starts_with("https://") || url.starts_with("http://") || url.starts_with("mailto:");
    allowed && app.opener().open_url(url, None::<&str>).is_ok()
}

#[tauri::command]
pub async fn net_servers() -> Value {
    static DRIFT: OnceLock<Mutex<Vec<i64>>> = OnceLock::new();
    wait(260).await;

    let servers = content::list("servers");
    let drift = DRIFT.get_or_init(|| Mutex::new(vec![0; servers.len()]));
    let mut drift = drift.lock().unwrap();
    let mut rng = Rng::new();
    let mut total = 0;

    let list: Vec<Value> = servers
        .into_iter()
        .enumerate()
        .map(|(i, mut s)| {
            drift[i] = (drift[i] + ((rng.next() - 0.5) * 24.0) as i64).clamp(-60, 60);
            let max = s["maxPlayers"].as_i64().unwrap_or(0);
            let online = (s["online"].as_i64().unwrap_or(0) + drift[i]).min(max);
            let queue = s["queue"].as_i64().unwrap_or(0);
            total += online;
            s["online"] = online.into();
            s["queue"] = if queue > 0 { (queue + drift[i] / 2).max(40).into() } else { 0.into() };
            s["ping"] = (s["ping"].as_i64().unwrap_or(20) + (rng.next() * 6.0) as i64).into();
            s
        })
        .collect();

    json!({ "ok": true, "online": total, "list": list, "error": "" })
}

#[tauri::command]
pub async fn net_news() -> Value {
    wait(380).await;
    let items: Vec<Value> = content::list("news")
        .into_iter()
        .map(|mut n| {
            if let Some(o) = n.as_object_mut() {
                o.remove("content");
                o.remove("views");
            }
            n
        })
        .collect();
    json!({ "ok": true, "items": items })
}

#[tauri::command]
pub async fn net_article(slug: String) -> Value {
    wait(220).await;
    let Some(mut item) = content::list("news").into_iter().find(|n| n["slug"] == slug.as_str()) else {
        return json!({ "ok": false });
    };
    let words = item["content"].as_str().unwrap_or("").split_whitespace().count();
    item["ok"] = true.into();
    item["readMinutes"] = (words / 160).max(1).into();
    item
}

#[tauri::command]
pub async fn net_changelog(page: usize, per_page: usize) -> Value {
    wait(300).await;
    let all = content::list("changelog");
    let per_page = per_page.max(1);
    let last_page = all.len().div_ceil(per_page).max(1);
    let items: Vec<Value> = all.iter().skip((page.max(1) - 1) * per_page).take(per_page).cloned().collect();
    json!({ "ok": true, "items": items, "currentPage": page, "lastPage": last_page, "total": all.len() })
}

#[tauri::command]
pub fn servers_saved(store: State<Store>) -> Value {
    store.read(|d| json!({ "id": d.saved_server.0, "address": d.saved_server.1 }))
}

#[tauri::command]
pub fn servers_save(store: State<Store>, id: u32, address: String) -> bool {
    store.write(|d| d.saved_server = (id, address));
    true
}

#[tauri::command]
pub fn auth_state(store: State<Store>, auth: State<Auth>) -> Value {
    let awaiting = auth.pending.lock().unwrap().is_some();
    store.read(|d| json!({ "signedIn": d.signed_in, "awaitingCode": awaiting, "login": d.login }))
}

#[tauri::command]
pub async fn auth_restore(store: State<'_, Store>) -> Res {
    wait(300).await;
    Ok(store.read(|d| if d.signed_in { auth_ok(&d.login, json!({})) } else { auth_fail("not_signed_in", "", 0) }))
}

#[tauri::command]
pub async fn auth_begin(auth: State<'_, Auth>, login: String, password: String) -> Res {
    wait(750).await;
    let login = login.trim().to_string();
    if login.is_empty() || password.chars().count() < 6 {
        return Ok(auth_fail("invalid_credentials", "Неверный логин или пароль", 0));
    }
    let name = login.split('@').next().unwrap_or(&login);
    let first: String = name.chars().take(1).collect();
    *auth.pending.lock().unwrap() = Some((login.clone(), 0));
    Ok(auth_ok(&login, json!({ "code": "code_sent", "maskedEmail": format!("{first}•••••@gmail.com") })))
}

#[tauri::command]
pub async fn auth_verify(store: State<'_, Store>, auth: State<'_, Auth>, code: String) -> Res {
    wait(650).await;
    let mut pending = auth.pending.lock().unwrap();
    let Some((login, attempts)) = pending.as_mut() else {
        return Ok(auth_fail("expired_code", "Код устарел, запросите новый", 0));
    };
    if *attempts >= 4 {
        return Ok(auth_fail("rate_limited", "Слишком много попыток", 30));
    }
    if code == "000000" || code.len() != 6 || !code.chars().all(|c| c.is_ascii_digit()) {
        *attempts += 1;
        return Ok(auth_fail("invalid_code", "Неверный код", 0));
    }
    let login = login.clone();
    *pending = None;
    store.write(|d| {
        d.signed_in = true;
        d.login = login.clone();
    });
    Ok(auth_ok(&login, json!({})))
}

#[tauri::command]
pub fn auth_cancel(auth: State<Auth>) {
    *auth.pending.lock().unwrap() = None;
}

#[tauri::command]
pub fn auth_sign_out(store: State<Store>) {
    store.write(|d| {
        d.signed_in = false;
        d.login.clear();
    });
}

#[tauri::command]
pub async fn auth_profile(store: State<'_, Store>) -> Res {
    wait(420).await;
    let (signed_in, login, revoked) = store.read(|d| (d.signed_in, d.login.clone(), d.revoked.clone()));
    if !signed_in {
        return Ok(Value::Null);
    }
    let mut p = content::get()["profile"].clone();
    p["login"] = login.into();
    if let Some(sessions) = p["sessions"].as_array_mut() {
        sessions.retain(|s| !revoked.iter().any(|r| s["id"] == r.as_str()));
    }
    Ok(p)
}

#[tauri::command]
pub async fn auth_revoke_session(store: State<'_, Store>, id: String) -> Res<bool> {
    wait(400).await;
    store.write(|d| d.revoked.push(id));
    Ok(true)
}

#[tauri::command]
pub async fn auth_recovery_begin(auth: State<'_, Auth>, email: String) -> Res {
    wait(700).await;
    let email = email.trim();
    let Some((name, domain)) = email.split_once('@').filter(|(n, d)| !n.is_empty() && d.contains('.')) else {
        return Ok(auth_fail("invalid_credentials", "Проверьте адрес почты", 0));
    };
    auth.recovery.store(true, Ordering::SeqCst);
    let first: String = name.chars().take(1).collect();
    Ok(auth_ok("", json!({ "code": "code_sent", "maskedEmail": format!("{first}•••••@{domain}") })))
}

#[tauri::command]
pub async fn auth_recovery_finish(auth: State<'_, Auth>, code: String, password: String) -> Res {
    wait(700).await;
    if !auth.recovery.load(Ordering::SeqCst) {
        return Ok(auth_fail("expired_code", "Начните восстановление заново", 0));
    }
    if code == "000000" {
        return Ok(auth_fail("invalid_code", "Неверный код", 0));
    }
    if password.chars().count() < 8 {
        return Ok(auth_fail("invalid_credentials", "Пароль слишком короткий", 0));
    }
    auth.recovery.store(false, Ordering::SeqCst);
    Ok(auth_ok("", json!({})))
}

fn game_path(store: &Store) -> String {
    let saved = store.read(|d| d.game_path.clone());
    if system::is_gta_dir(&saved) {
        return saved;
    }
    system::detect_gta().unwrap_or(saved)
}

fn ragemp_path(store: &Store) -> String {
    let saved = store.read(|d| d.ragemp_path.clone());
    if system::is_ragemp_dir(&saved) {
        return saved;
    }
    system::detect_ragemp().unwrap_or_default()
}

#[tauri::command]
pub fn game_status(store: State<Store>, game: State<Game>) -> Value {
    let gta = game_path(&store);
    let installed = store.read(|d| d.installed);
    let phase = game.phase();
    json!({
        "busy": !matches!(phase, "idle" | "running"),
        "installed": installed,
        "installDir": "",
        "gamePath": gta,
        "gamePathValid": system::is_gta_dir(&gta),
        "ragempPath": ragemp_path(&store),
        "sizeOnDisk": if installed { RESOURCES_SIZE } else { 0.0 },
        "lastFailKind": "",
    })
}

#[tauri::command]
pub fn game_play(app: AppHandle, game: State<Game>, server_id: u32) {
    let name = content::list("servers")
        .into_iter()
        .find(|s| s["id"] == server_id)
        .and_then(|s| s["name"].as_str().map(String::from))
        .unwrap_or_default();
    game.play(&app, name);
}

#[tauri::command]
pub fn game_repair(app: AppHandle, game: State<Game>) {
    game.repair(&app);
}

#[tauri::command]
pub fn game_cancel(app: AppHandle, game: State<Game>) {
    game.cancel(&app);
}

#[tauri::command]
pub fn game_pause(game: State<Game>, paused: bool) {
    game.pause(paused);
}

#[tauri::command]
pub async fn game_detect_gta(store: State<'_, Store>) -> Res<String> {
    let found = tauri::async_runtime::spawn_blocking(system::detect_gta).await.ok().flatten();
    if let Some(p) = &found {
        store.write(|d| d.game_path = p.clone());
    }
    Ok(found.unwrap_or_default())
}

fn pick(app: &AppHandle, title: &str) -> Option<String> {
    let win = app.get_webview_window("main")?;
    app.dialog()
        .file()
        .set_title(title)
        .set_parent(&win)
        .blocking_pick_folder()
        .and_then(|p| p.into_path().ok())
        .map(|p| p.to_string_lossy().into_owned())
}

#[tauri::command]
pub async fn game_pick_gta(app: AppHandle, store: State<'_, Store>) -> Res {
    let Some(path) = pick(&app, "Выберите папку с GTA V") else {
        return Ok(json!({ "path": "", "valid": false, "canceled": true }));
    };
    let valid = system::is_gta_dir(&path);
    if valid {
        store.write(|d| d.game_path = path.clone());
    }
    Ok(json!({ "path": path, "valid": valid, "canceled": false }))
}

#[tauri::command]
pub async fn game_pick_ragemp(app: AppHandle, store: State<'_, Store>) -> Res {
    let Some(path) = pick(&app, "Выберите папку RAGE Multiplayer") else {
        return Ok(json!({ "path": "", "valid": false, "canceled": true }));
    };
    let valid = system::is_ragemp_dir(&path);
    if valid {
        store.write(|d| d.ragemp_path = path.clone());
    }
    Ok(json!({ "path": path, "valid": valid, "canceled": false }))
}

#[tauri::command]
pub async fn updater_check(app: AppHandle) {
    use tauri::Emitter;
    wait(900).await;
    let _ = app.emit("updater:none", json!({}));
}

#[tauri::command]
pub async fn system_info(store: State<'_, Store>) -> Res {
    let dir = game_path(&store);
    let info = tauri::async_runtime::spawn_blocking(move || system::info(&dir))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    serde_json::to_value(info).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn settings_load(store: State<Store>) -> Value {
    store.read(|d| if d.settings.is_object() { d.settings.clone() } else { json!({}) })
}

#[tauri::command]
pub fn settings_save(store: State<Store>, settings: Value) {
    store.write(|d| d.settings = settings);
}

#[tauri::command]
pub fn core_status(core: State<std::sync::Arc<crate::core::Core>>) -> Value {
    let dir = core.dir.lock().unwrap().clone();
    json!({ "running": core.running(), "dir": dir.map(|d| d.to_string_lossy().to_string()).unwrap_or_default() })
}

#[tauri::command]
pub async fn core_call(core: State<'_, std::sync::Arc<crate::core::Core>>, ch: String, args: Vec<Value>) -> Result<Value, String> {
    let long = ch.starts_with("auth:") || ch.starts_with("ragemp:launch") || ch.starts_with("net:");
    let timeout = Duration::from_secs(if long { 120 } else { 30 });
    let core = core.inner().clone();
    tauri::async_runtime::spawn_blocking(move || core.call(&ch, args, timeout))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn core_pick_dir(app: AppHandle, title: String) -> Option<String> {
    let (tx, rx) = std::sync::mpsc::channel();
    app.dialog().file().set_title(title).pick_folder(move |p| {
        let _ = tx.send(p.map(|p| p.to_string()));
    });
    tauri::async_runtime::spawn_blocking(move || rx.recv().ok().flatten()).await.ok().flatten()
}

#[tauri::command]
pub fn core_connect(app: AppHandle, store: State<Store>, core: State<std::sync::Arc<crate::core::Core>>, dir: String) -> Result<Value, String> {
    let found = crate::core::locate(Some(dir.clone())).ok_or("в этой папке нет NOVALauncher.exe и grandcore.node")?;
    let data = app.path().app_data_dir().map_err(|e| e.to_string())?;
    core.start(&app, found.clone(), &data)?;
    store.write(|d| d.core_path = found.to_string_lossy().to_string());
    Ok(json!({ "running": core.running(), "dir": found.to_string_lossy() }))
}

const GAME_EXE: [&str; 2] = ["gta5.exe", "gta5_enhanced.exe"];
const BOOT_EXE: [&str; 4] = ["ragemp_v.exe", "playgtav.exe", "gtavlauncher.exe", "updater.exe"];

#[tauri::command]
pub async fn game_processes() -> Value {
    tauri::async_runtime::spawn_blocking(|| {
        let Ok(mut sys) = sysinfo::System::new() else { return json!({ "game": false, "boot": false }) };
        sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
        let (mut game, mut boot) = (false, false);
        for p in sys.processes().values() {
            let name = p.name().to_string_lossy().to_lowercase();
            if GAME_EXE.contains(&name.as_str()) {
                game = true;
            } else if BOOT_EXE.contains(&name.as_str()) {
                boot = true;
            }
        }
        json!({ "game": game, "boot": boot })
    })
    .await
    .unwrap_or_else(|_| json!({ "game": false, "boot": false }))
}

#[tauri::command]
pub async fn game_kill() -> usize {
    tauri::async_runtime::spawn_blocking(|| {
        let Ok(mut sys) = sysinfo::System::new() else { return 0 };
        sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
        sys.processes()
            .values()
            .filter(|p| {
                let n = p.name().to_string_lossy().to_lowercase();
                GAME_EXE.contains(&n.as_str()) || n == "ragemp_v.exe" || n == "playgtav.exe"
            })
            .filter(|p| p.kill())
            .count()
    })
    .await
    .unwrap_or(0)
}

#[tauri::command]
pub async fn rage_scan() -> Value {
    tauri::async_runtime::spawn_blocking(|| {
        json!({
            "rage": crate::rage::rage_dir().map(|p| p.to_string_lossy().to_string()).unwrap_or_default(),
            "games": crate::rage::games(),
            "current": crate::rage::current_game(),
        })
    })
    .await
    .unwrap_or(Value::Null)
}

#[tauri::command]
pub fn rage_select(path: String, platform: String) -> Result<(), String> {
    crate::rage::select(&path, &platform)
}

#[tauri::command]
pub fn rage_launch(address: String) -> Result<(), String> {
    crate::rage::launch(&address)
}

#[tauri::command]
pub async fn novaid_open(app: AppHandle, path: Option<String>) -> Result<(), String> {
    let link = format!("https://nova-rp.com/{}", path.unwrap_or_default().trim_start_matches('/'));
    let url = tauri::Url::parse(&link).map_err(|e| e.to_string())?;
    if let Some(w) = app.get_webview_window("novaid") {
        let _ = w.navigate(url);
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return Ok(());
    }
    tauri::WebviewWindowBuilder::new(&app, "novaid", tauri::WebviewUrl::External(url))
        .title("NOVA ID")
        .inner_size(1180.0, 760.0)
        .min_inner_size(900.0, 600.0)
        .center()
        .build()
        .map_err(|e| e.to_string())?;
    Ok(())
}
