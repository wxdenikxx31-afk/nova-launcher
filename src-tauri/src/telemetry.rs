
use crate::{feed, store::Store};
use serde_json::{json, Value};
use tauri::{AppHandle, Manager};

fn install_id(store: &Store) -> String {
    let saved = store.read(|d| d.install_id.clone());
    if saved.len() == 32 {
        return saved;
    }
    let mut bytes = [0u8; 16];
    let _ = getrandom::getrandom(&mut bytes);
    let id: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    store.write(|d| d.install_id = id.clone());
    id
}

fn enabled(store: &Store) -> bool {
    store.read(|d| d.settings.get("telemetry").and_then(Value::as_bool).unwrap_or(true))
}

pub fn send(app: &AppHandle, event: &str, extra: Value) {
    send_to(app, "/t", event, extra);
}

fn send_to(app: &AppHandle, path: &str, event: &str, extra: Value) {
    let store = app.state::<Store>();
    let base = feed::feed_url("telemetry");
    let url = base.strip_suffix("/t").map(|b| format!("{b}{path}")).unwrap_or_default();
    if url.is_empty() || !enabled(&store) {
        return;
    }
    let mut body = json!({
        "v": 1,
        "id": install_id(&store),
        "event": event,
        "version": app.package_info().version.to_string(),
        "os": std::env::consts::OS,
        "channel": if app.config().identifier.ends_with(".beta") { "beta" } else { "stable" },
    });
    if let (Some(dst), Some(src)) = (body.as_object_mut(), extra.as_object()) {
        dst.extend(src.clone());
    }
    std::thread::spawn(move || {
        let _ = feed::post_json(&url, &body);
    });
}

