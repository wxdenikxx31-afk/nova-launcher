use serde_json::{json, Value};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

use crate::demo::{Game, Rng, RESOURCES_SIZE};
use crate::novaid::{self, NovaId};
use crate::novaid_api;
use crate::store::Store;
use crate::{content, feed, mods, system};

type Res<T = Value> = Result<T, String>;

async fn net<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())
}

async fn wait(ms: u64) {
    let jitter = (ms as f64 * (0.75 + Rng::new().next() * 0.5)) as u64;
    let _ = tauri::async_runtime::spawn_blocking(move || std::thread::sleep(Duration::from_millis(jitter))).await;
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

fn data_dir(app: &AppHandle) -> std::path::PathBuf {
    app.path().app_data_dir().unwrap_or_default()
}

async fn remote_feed(app: &AppHandle, name: &'static str, normalize: fn(&Value) -> Vec<Value>) -> Option<(Vec<Value>, &'static str)> {
    let url = feed::feed_url(name);
    let dir = data_dir(app);
    let got = net(move || feed::fetch(&url, "application/json", &dir, name)).await.ok().flatten()?;
    Some((normalize(&got.value), got.source))
}

#[tauri::command]
pub async fn net_servers(app: AppHandle) -> Value {
    static DRIFT: OnceLock<Mutex<Vec<i64>>> = OnceLock::new();
    if let Some((list, source)) = remote_feed(&app, "servers", feed::normalize_servers).await {
        let online: i64 = list.iter().map(|s| s["online"].as_i64().unwrap_or(0)).sum();
        return json!({ "ok": !list.is_empty(), "online": online, "list": list, "error": "", "source": source });
    }
    if !feed::feed_url("servers").is_empty() {
        return json!({ "ok": false, "online": 0, "list": [], "error": "Не удалось получить список серверов", "source": "none" });
    }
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

    json!({ "ok": true, "online": total, "list": list, "error": "", "source": "demo" })
}

fn news_source(app_news: Option<(Vec<Value>, &'static str)>) -> (Vec<Value>, &'static str, bool) {
    match app_news {
        Some((list, source)) => (list, source, true),
        None if feed::feed_url("news").is_empty() => (content::list("news"), "demo", true),
        None => (Vec::new(), "none", false),
    }
}

#[tauri::command]
pub async fn net_news(app: AppHandle) -> Value {
    let remote = remote_feed(&app, "news", feed::normalize_news).await;
    if remote.is_none() {
        wait(380).await;
    }
    let (all, source, ok) = news_source(remote);
    let items: Vec<Value> = all
        .into_iter()
        .map(|mut n| {
            if let Some(o) = n.as_object_mut() {
                o.remove("content");
                o.remove("views");
            }
            n
        })
        .collect();
    json!({ "ok": ok && !items.is_empty(), "items": items, "source": source })
}

#[tauri::command]
pub async fn net_article(app: AppHandle, slug: String) -> Value {
    let remote = remote_feed(&app, "news", feed::normalize_news).await;
    let (all, _, _) = news_source(remote);
    let Some(mut item) = all.into_iter().find(|n| n["slug"] == slug.as_str()) else {
        return json!({ "ok": false });
    };
    let words = item["content"].as_str().unwrap_or("").split_whitespace().count();
    item["ok"] = true.into();
    item["readMinutes"] = (words / 160).max(1).into();
    item
}

#[tauri::command]
pub async fn net_changelog(app: AppHandle, page: usize, per_page: usize, server: Option<String>) -> Value {
    let server = server.map(|s| s.trim().to_string()).filter(|s| !s.is_empty() && s.len() < 40 && s.chars().all(|c| c.is_alphanumeric() || c == ' '));
    let remote = match &server {
        Some(sv) => {
            let base = feed::feed_url("changelog");
            if base.is_empty() {
                None
            } else {
                let url = format!("{base}{}server={}", if base.contains('?') { "&" } else { "?" }, sv.replace(' ', "%20"));
                let cache = format!("changelog-{}", sv.to_lowercase().replace(' ', "-"));
                let dir = data_dir(&app);
                net(move || feed::fetch(&url, "application/json", &dir, &cache))
                    .await
                    .ok()
                    .flatten()
                    .map(|got| (feed::normalize_changelog(&got.value), got.source))
            }
        }
        None => remote_feed(&app, "changelog", feed::normalize_changelog).await,
    };
    if let Some((all, source)) = remote {
        let mut out = feed::paginate(&all, page, per_page);
        out["source"] = source.into();
        return out;
    }
    if !feed::feed_url("changelog").is_empty() {
        return json!({ "ok": false, "items": [], "currentPage": 1, "lastPage": 1, "total": 0, "source": "none" });
    }
    wait(300).await;
    let mut out = feed::paginate(&content::list("changelog"), page, per_page);
    out["source"] = "demo".into();
    out
}

#[tauri::command]
pub async fn net_launcher_releases(app: AppHandle, store: State<'_, Store>, page: usize, per_page: usize) -> Result<Value, String> {
    let repo = content::get()["launcherRepo"].as_str().unwrap_or("").to_string();
    let beta = store.read(|d| d.settings["betaChannel"].as_bool().unwrap_or(false));
    let dir = data_dir(&app);
    let url = feed::releases_url(&repo);
    let got = net(move || feed::fetch(&url, "application/vnd.github+json", &dir, "launcher-releases")).await?;
    let Some(got) = got.filter(|_| !repo.is_empty()) else {
        return Ok(json!({ "ok": false, "items": [], "currentPage": 1, "lastPage": 1, "total": 0, "source": "none" }));
    };
    let mut out = feed::paginate(&feed::github_releases(&got.value, beta), page, per_page);
    out["source"] = got.source.into();
    Ok(out)
}

async fn mods_catalog(app: &AppHandle) -> (Vec<Value>, &'static str) {
    match remote_feed(app, "mods", feed::normalize_mods).await {
        Some(found) => found,
        None if feed::feed_url("mods").is_empty() => (feed::normalize_mods(&content::get()["mods"]), "demo"),
        None => (Vec::new(), "none"),
    }
}

fn mods_view(store: &Store, list: Vec<Value>, source: &str) -> Value {
    let installed = store.read(|d| d.mods.clone());
    let items: Vec<Value> = list
        .into_iter()
        .map(|mut m| {
            let id = m["id"].as_str().unwrap_or("").to_string();
            let version = installed.get(&id).cloned();
            m["installed"] = version.is_some().into();
            m["installedVersion"] = version.into();
            m["verified"] = (m["url"].as_str().unwrap_or("").is_empty() || m["sha256"].as_str().unwrap_or("").len() == 64).into();
            m
        })
        .collect();
    json!({ "ok": source != "none", "items": items, "source": source })
}

#[tauri::command]
pub async fn mods_list(app: AppHandle, store: State<'_, Store>) -> Res {
    let (list, source) = mods_catalog(&app).await;
    Ok(mods_view(&store, list, source))
}

#[tauri::command]
pub async fn mods_install(app: AppHandle, store: State<'_, Store>, id: String) -> Res {
    let (list, source) = mods_catalog(&app).await;
    let Some(m) = list.iter().find(|m| m["id"] == id.as_str()).cloned() else {
        return Ok(json!({ "ok": false, "message": "Мод не найден в каталоге" }));
    };
    let dir = data_dir(&app);
    let probe = m.clone();
    if let Err(message) = net(move || mods::install(&dir, &probe)).await? {
        return Ok(json!({ "ok": false, "message": message }));
    }
    let version = m["version"].as_str().unwrap_or("").to_string();
    store.write(|d| {
        d.mods.insert(id, version);
    });
    Ok(json!({ "ok": true, "message": "", "mods": mods_view(&store, list, source) }))
}

#[tauri::command]
pub async fn mods_remove(app: AppHandle, store: State<'_, Store>, id: String) -> Res {
    let dir = data_dir(&app);
    let probe = id.clone();
    if let Err(message) = net(move || mods::remove(&dir, &probe)).await? {
        return Ok(json!({ "ok": false, "message": message }));
    }
    store.write(|d| {
        d.mods.remove(&id);
    });
    let (list, source) = mods_catalog(&app).await;
    Ok(json!({ "ok": true, "message": "", "mods": mods_view(&store, list, source) }))
}

#[tauri::command]
pub fn session_write(app: AppHandle, context: Value) -> bool {
    let dir = data_dir(&app);
    let _ = std::fs::create_dir_all(&dir);
    let tmp = dir.join("session.json.tmp");
    serde_json::to_vec_pretty(&context).ok().is_some_and(|b| std::fs::write(&tmp, b).is_ok() && std::fs::rename(&tmp, dir.join("session.json")).is_ok())
}

#[tauri::command]
pub fn session_clear(app: AppHandle) {
    let _ = std::fs::remove_file(data_dir(&app).join("session.json"));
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

fn auth_outcome(out: novaid::AuthOutcome) -> Value {
    serde_json::to_value(out).unwrap_or_else(|_| json!({
        "ok": false,
        "code": "network",
        "message": "Не удалось обработать ответ Nova ID",
        "retryAfter": 0,
        "login": ""
    }))
}

fn persist_session(store: &Store, session: &novaid::Session) -> Result<(), String> {
    if session.remember {
        let sealed = novaid::seal_session(session)?;
        store.write(|d| d.auth_session = sealed);
    } else {
        store.write(|d| d.auth_session.clear());
    }
    Ok(())
}

fn finish_sign_in(store: &Store, auth: &NovaId, out: novaid::AuthOutcome) -> Value {
    if out.ok {
        let session = auth.with(|flow| flow.session());
        if let Some(session) = session {
            if let Err(_) = persist_session(store, &session) {
                auth.with(|flow| flow.sign_out());
                store.write(|d| d.auth_session.clear());
                return auth_fail("storage", "Не удалось защитить сессию на этом устройстве", 0);
            }
        }
    }
    auth_outcome(out)
}

#[tauri::command]
pub fn auth_state(auth: State<NovaId>) -> Value {
    auth.with(|flow| {
        let session = flow.session();
        json!({
            "signedIn": session.is_some(),
            "awaitingCode": flow.awaiting_code(),
            "login": session.map(|s| s.login).unwrap_or_default(),
        })
    })
}

#[tauri::command]
pub async fn auth_restore(store: State<'_, Store>, auth: State<'_, NovaId>) -> Res {
    wait(300).await;
    if let Some(session) = auth.with(|flow| flow.session()) {
        let out = auth.with(|flow| flow.restore_session(session));
        return Ok(auth_outcome(out));
    }

    let sealed = store.read(|d| d.auth_session.clone());
    if sealed.is_empty() {
        return Ok(auth_fail("not_signed_in", "", 0));
    }
    let Ok(session) = novaid::open_session(&sealed) else {
        store.write(|d| d.auth_session.clear());
        return Ok(auth_fail("not_signed_in", "", 0));
    };
    if !session.remember {
        store.write(|d| d.auth_session.clear());
        return Ok(auth_fail("not_signed_in", "", 0));
    }
    let probe = session.clone();
    let validation = net(move || novaid_api::session_valid(&probe)).await.unwrap_or_else(|_| Err("Nova ID временно недоступен".into()));
    match validation {
        Ok(Some(_)) => {
            let out = auth.with(|flow| flow.restore_session(session));
            Ok(auth_outcome(out))
        }
        Ok(None) => {
            store.write(|d| d.auth_session.clear());
            Ok(auth_fail("not_signed_in", "", 0))
        }
        Err(msg) => Ok(auth_fail("network", &msg, 0)),
    }
}

#[tauri::command]
pub async fn auth_begin(auth: State<'_, NovaId>, login: String, password: String) -> Res {
    match net(move || novaid_api::begin_login(&login, &password, true)).await? {
        novaid_api::BeginResult::NeedCode { pending, method } => {
            let login = pending.login.clone();
            *auth.pending_login.lock().unwrap() = Some(pending);
            Ok(json!({ "ok": true, "code": "code_sent", "message": "", "retryAfter": 0, "login": login, "twoFactorMethod": method }))
        }
        novaid_api::BeginResult::Success { session } => {
            let login = session.login.clone();
            let out = auth.with(|flow| flow.restore_session(session));
            Ok(json!({ "ok": out.ok, "code": if out.ok { "ok" } else { out.code }, "message": out.message, "retryAfter": 0, "login": login }))
        }
        novaid_api::BeginResult::Failure { code, message, retry_after } => Ok(auth_fail(code, &message, retry_after)),
    }
}

#[tauri::command]
pub async fn auth_verify(store: State<'_, Store>, auth: State<'_, NovaId>, code: String, remember: bool) -> Res {
    let pending = auth.pending_login.lock().unwrap().clone();
    let Some(mut pending) = pending else {
        return Ok(auth_fail("expired_code", "Начните вход заново", 0));
    };
    pending.remember = remember;
    let probe = pending.clone();
    match net(move || novaid_api::verify_login(&probe, &code)).await? {
        novaid_api::BeginResult::Success { session } => {
            *auth.pending_login.lock().unwrap() = None;
            let out = auth.with(|flow| flow.restore_session(session));
            Ok(finish_sign_in(&store, &auth, out))
        }
        novaid_api::BeginResult::Failure { code, message, retry_after } => Ok(auth_fail(code, &message, retry_after)),
        novaid_api::BeginResult::NeedCode { .. } => Ok(auth_fail("invalid_code", "Код не принят", 0)),
    }
}

#[tauri::command]
pub async fn auth_register_begin(auth: State<'_, NovaId>, login: String, email: String, password: String) -> Res {
    wait(800).await;
    Ok(auth_outcome(auth.with(|flow| flow.begin_registration(&login, &email, &password, novaid::now_secs()))))
}

#[tauri::command]
pub async fn auth_register_verify(store: State<'_, Store>, auth: State<'_, NovaId>, code: String, remember: bool) -> Res {
    wait(650).await;
    let out = auth.with(|flow| flow.verify_registration(&code, remember, novaid::now_secs()));
    Ok(finish_sign_in(&store, &auth, out))
}

#[tauri::command]
pub fn auth_cancel(auth: State<NovaId>) {
    auth.with(|flow| flow.cancel_pending());
    *auth.pending_login.lock().unwrap() = None;
}

#[tauri::command]
pub async fn auth_sign_out(store: State<'_, Store>, auth: State<'_, NovaId>) -> Res<()> {
    if let Some(session) = auth.with(|flow| flow.session()) {
        let _ = net(move || novaid_api::logout(&session)).await;
    }
    auth.with(|flow| flow.sign_out());
    *auth.pending_login.lock().unwrap() = None;
    store.write(|d| d.auth_session.clear());
    Ok(())
}

#[tauri::command]
pub async fn auth_profile(store: State<'_, Store>, auth: State<'_, NovaId>) -> Res {
    let Some(session) = auth.with(|flow| flow.session()) else {
        return Ok(Value::Null);
    };
    match net(move || novaid_api::fetch_profile(&session)).await? {
        Ok(profile) => Ok(profile),
        Err(msg) => {
            if msg.contains("истекла") {
                auth.with(|flow| flow.sign_out());
                store.write(|d| d.auth_session.clear());
                return Ok(Value::Null);
            }
            Err(msg)
        }
    }
}
#[tauri::command]
pub async fn auth_revoke_session(store: State<'_, Store>, auth: State<'_, NovaId>, id: String) -> Res<bool> {
    let Some(session) = auth.with(|flow| flow.session()) else { return Ok(false) };
    let current = session.id == id;
    let probe = session.clone();
    net(move || novaid_api::revoke_session(&probe, &id)).await??;
    if current {
        auth.with(|flow| flow.sign_out());
        store.write(|d| d.auth_session.clear());
    }
    Ok(true)
}
#[tauri::command]
pub async fn auth_recovery_begin(auth: State<'_, NovaId>, email: String) -> Res {
    wait(700).await;
    Ok(auth_outcome(auth.with(|flow| flow.begin_recovery(&email, novaid::now_secs()))))
}

#[tauri::command]
pub async fn auth_recovery_finish(auth: State<'_, NovaId>, code: String, password: String) -> Res {
    wait(700).await;
    Ok(auth_outcome(auth.with(|flow| flow.finish_recovery(&code, &password, novaid::now_secs()))))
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
    crate::telemetry::send(&app, "play", json!({ "server": name, "edition": crate::rage::current_edition() }));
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
pub async fn game_pick_edition(app: AppHandle, store: State<'_, Store>, edition: String) -> Res {
    let title = if edition == "enhanced" { "Папка GTA V Enhanced" } else { "Папка GTA V Legacy" };
    let Some(path) = pick(&app, title) else {
        return Ok(json!({ "path": "", "valid": false, "canceled": true }));
    };
    let valid = crate::rage::edition(std::path::Path::new(&path)) == Some(edition.as_str());
    if valid {
        store.write(|d| {
            d.game_paths.insert(edition.clone(), path.clone());
        });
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
const ENHANCED_EXE: &str = "gta5_enhanced.exe";
const BOOT_EXE: [&str; 4] = ["ragemp_v.exe", "playgtav.exe", "gtavlauncher.exe", "updater.exe"];

const GAME_MIN_BYTES: u64 = 5 * 1024 * 1024;

fn genuine_game(name: &str, size: Option<u64>) -> bool {
    GAME_EXE.contains(&name) && size.map_or(true, |s| s >= GAME_MIN_BYTES)
}

fn is_game(p: &sysinfo::Process) -> bool {
    let size = p.exe().and_then(|e| std::fs::metadata(e).ok()).map(|m| m.len());
    genuine_game(&p.name().to_string_lossy().to_lowercase(), size)
}

#[tauri::command]
pub async fn game_processes() -> Value {
    tauri::async_runtime::spawn_blocking(|| {
        let Ok(mut sys) = sysinfo::System::new() else { return json!({ "game": false, "boot": false, "edition": "" }) };
        sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
        let rage = crate::rage::rage_dir();
        let names: Vec<String> = sys
            .processes()
            .values()
            .map(|p| (p, p.name().to_string_lossy().to_lowercase()))
            .filter(|(p, n)| !GAME_EXE.contains(&n.as_str()) || is_game(p))
            .filter(|(p, n)| n != "updater.exe" || (rage.is_some() && p.exe().and_then(|e| e.parent()) == rage.as_deref()))
            .map(|(_, n)| n)
            .collect();
        processes_state(&names)
    })
    .await
    .unwrap_or_else(|_| json!({ "game": false, "boot": false, "edition": "" }))
}

fn processes_state(names: &[String]) -> Value {
    let has = |wanted: &str| names.iter().any(|n| n == wanted);
    let edition = if has(ENHANCED_EXE) {
        "enhanced"
    } else if has("gta5.exe") {
        "legacy"
    } else {
        ""
    };
    let boot = BOOT_EXE.iter().any(|b| has(b));
    json!({ "game": !edition.is_empty(), "boot": boot, "edition": edition })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(names: &[&str]) -> Vec<String> {
        names.iter().map(|n| n.to_string()).collect()
    }

    #[test]
    fn ignores_programs_that_only_share_the_game_name() {
        assert!(!genuine_game("gta5.exe", Some(5_120)));
        assert!(genuine_game("gta5.exe", Some(21_242_680)));
        assert!(genuine_game("gta5_enhanced.exe", None));
        assert!(!genuine_game("explorer.exe", Some(21_242_680)));
    }

    #[test]
    fn process_file_size_is_readable() {
        let mut sys = sysinfo::System::new().unwrap();
        sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
        let me = sys.process(sysinfo::Pid::from_u32(std::process::id())).unwrap();
        assert!(std::fs::metadata(me.exe().unwrap()).unwrap().len() > 0);
        assert!(!is_game(me));
    }

    #[test]
    fn detects_legacy_enhanced_and_loader() {
        assert_eq!(processes_state(&list(&["gta5.exe"]))["edition"], "legacy");
        assert_eq!(processes_state(&list(&["gta5_enhanced.exe", "ragemp_v.exe"]))["edition"], "enhanced");
        let idle = processes_state(&list(&["ragemp_v.exe"]));
        assert_eq!((idle["game"].as_bool(), idle["boot"].as_bool()), (Some(false), Some(true)));
        assert_eq!(processes_state(&list(&["explorer.exe"]))["game"], false);
    }
}

const LOADER_EXE: [&str; 3] = ["ragemp_v.exe", "playgtav.exe", "gtavlauncher.exe"];

fn kill_loaders(with_game: bool) -> usize {
    let Ok(mut sys) = sysinfo::System::new() else { return 0 };
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    let name = |p: &sysinfo::Process| p.name().to_string_lossy().to_lowercase();
    if !with_game && sys.processes().values().any(is_game) {
        return 0;
    }
    sys.processes()
        .values()
        .filter(|p| {
            let n = name(p);
            LOADER_EXE.contains(&n.as_str()) || (with_game && is_game(p))
        })
        .filter(|p| p.kill())
        .count()
}

#[tauri::command]
pub async fn game_kill() -> usize {
    tauri::async_runtime::spawn_blocking(|| kill_loaders(true)).await.unwrap_or(0)
}

#[tauri::command]
pub async fn game_clear_stale() -> usize {
    tauri::async_runtime::spawn_blocking(|| kill_loaders(false)).await.unwrap_or(0)
}

#[tauri::command]
pub async fn rage_scan(store: State<'_, Store>) -> Result<Value, String> {
    let extra = store.read(|d| {
        let mut v: Vec<String> = d.game_paths.values().cloned().collect();
        v.push(d.game_path.clone());
        v
    });
    Ok(tauri::async_runtime::spawn_blocking(move || {
        json!({
            "rage": crate::rage::rage_dir().map(|p| p.to_string_lossy().to_string()).unwrap_or_default(),
            "games": crate::rage::games(&extra),
            "current": crate::rage::current_game(),
        })
    })
    .await
    .unwrap_or(Value::Null))
}

#[tauri::command]
pub fn rage_select(path: String, platform: String) -> Result<(), String> {
    crate::rage::select(&path, &platform)
}

#[tauri::command]
pub fn rage_launch(app: AppHandle, address: String) -> Result<(), String> {
    crate::rage::launch(&address)?;
    crate::telemetry::send(&app, "play", json!({ "server": address, "edition": crate::rage::current_edition() }));
    Ok(())
}
