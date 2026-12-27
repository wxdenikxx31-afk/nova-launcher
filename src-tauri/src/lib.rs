mod commands;
mod content;
mod core;
mod rage;
mod demo;
mod feed;
mod mods;
mod novaid;
mod novaid_api;
mod store;
mod telemetry;
mod system;
mod vault;

use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Manager};

static SHOWN: AtomicBool = AtomicBool::new(false);

fn reveal(app: &AppHandle) {
    if SHOWN.swap(true, Ordering::SeqCst) {
        return;
    }
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.set_focus();
    }
}

#[tauri::command]
fn window_ready(app: AppHandle) {
    reveal(&app);
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.unminimize();
                let _ = win.show();
                let _ = win.set_focus();
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            let store = store::Store::open(dir.clone());
            let saved = store.read(|d| d.core_path.clone());
            app.manage(store);
            let core = core::Core::default();
            if let Some(found) = core::locate(Some(saved)) {
                let _ = core.start(app.handle(), found, &dir);
            }
            app.manage(std::sync::Arc::new(core));
            app.manage(demo::Game::default());
            app.manage(novaid::NovaId::default());
            telemetry::send(app.handle(), "launch", serde_json::json!({}));
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_secs(5));
                reveal(&handle);
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            window_ready,
            commands::app_info,
            commands::app_links,
            commands::open_external,
            commands::net_servers,
            commands::net_news,
            commands::net_article,
            commands::net_changelog,
            commands::net_launcher_releases,
            commands::mods_list,
            commands::mods_install,
            commands::mods_remove,
            commands::session_write,
            commands::session_clear,
            commands::servers_saved,
            commands::servers_save,
            commands::auth_state,
            commands::auth_restore,
            commands::auth_begin,
            commands::auth_verify,
            commands::auth_register_begin,
            commands::auth_register_verify,
            commands::auth_cancel,
            commands::auth_sign_out,
            commands::auth_profile,
            commands::auth_revoke_session,
            commands::auth_recovery_begin,
            commands::auth_recovery_finish,
            commands::game_status,
            commands::game_play,
            commands::game_repair,
            commands::game_cancel,
            commands::game_pause,
            commands::game_detect_gta,
            commands::game_pick_gta,
            commands::game_pick_edition,
            commands::game_pick_ragemp,
            commands::updater_check,
            commands::system_info,
            commands::settings_load,
            commands::settings_save,
            commands::core_status,
            commands::core_call,
            commands::core_pick_dir,
            commands::core_connect,
            commands::game_processes,
            commands::game_kill,
            commands::game_clear_stale,
            commands::rage_scan,
            commands::rage_select,
            commands::rage_launch,
        ])
        .run(tauri::generate_context!())
        .expect("failed to start NOVA Launcher");
}
