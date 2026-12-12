use serde_json::{json, Value};
use std::path::{Path, PathBuf};

#[cfg(windows)]
use winreg::{enums::*, RegKey};

const RAGE_KEY: &str = r"Software\RAGE-MP";

#[cfg(windows)]
fn rage_reg() -> Option<RegKey> {
    RegKey::predef(HKEY_CURRENT_USER).create_subkey(RAGE_KEY).ok().map(|(k, _)| k)
}

#[cfg(windows)]
fn reg_str(hive: winreg::HKEY, key: &str, name: &str) -> Option<String> {
    RegKey::predef(hive).open_subkey(key).ok()?.get_value::<String, _>(name).ok().filter(|s| !s.is_empty())
}

pub fn rage_dir() -> Option<PathBuf> {
    let mut cands: Vec<PathBuf> = Vec::new();
    #[cfg(windows)]
    if let Some(p) = reg_str(HKEY_CURRENT_USER, RAGE_KEY, "rage_path") {
        cands.push(p.into());
    }
    for d in ["C", "D", "E", "F"] {
        cands.push(format!(r"{d}:\RAGEMP").into());
        cands.push(format!(r"{d}:\Games\RAGEMP").into());
        cands.push(format!(r"{d}:\Program Files\RAGEMP").into());
    }
    cands.into_iter().find(|d| d.join("ragemp_v.exe").is_file())
}

pub fn edition(dir: &Path) -> Option<&'static str> {
    if dir.join("GTA5_Enhanced.exe").is_file() {
        Some("enhanced")
    } else if dir.join("GTA5.exe").is_file() && dir.join("PlayGTAV.exe").is_file() {
        Some("legacy")
    } else if dir.join("GTA5.exe").is_file() {
        Some("legacy")
    } else {
        None
    }
}

fn steam_libraries() -> Vec<PathBuf> {
    let mut libs = Vec::new();
    #[cfg(windows)]
    {
        let roots = [
            reg_str(HKEY_CURRENT_USER, r"Software\Valve\Steam", "SteamPath"),
            reg_str(HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Valve\Steam", "InstallPath"),
        ];
        for root in roots.into_iter().flatten() {
            let root = PathBuf::from(root.replace('/', "\\"));
            libs.push(root.clone());
            if let Ok(vdf) = std::fs::read_to_string(root.join("steamapps").join("libraryfolders.vdf")) {
                for line in vdf.lines() {
                    let t = line.trim();
                    if let Some(rest) = t.strip_prefix("\"path\"") {
                        let p = rest.trim().trim_matches('"').replace("\\\\", "\\");
                        libs.push(PathBuf::from(p));
                    }
                }
            }
        }
    }
    for d in ["C", "D", "E", "F"] {
        libs.push(format!(r"{d}:\Steam").into());
        libs.push(format!(r"{d}:\SteamLibrary").into());
        libs.push(format!(r"{d}:\Program Files (x86)\Steam").into());
    }
    libs.sort();
    libs.dedup();
    libs
}

pub fn games(extra: &[String]) -> Vec<Value> {
    let mut found: Vec<(PathBuf, &str)> = Vec::new();
    for extra in extra.iter().filter(|e| !e.is_empty()) {
        let low = extra.to_lowercase();
        let platform = if low.contains("steam") { "steam" } else if low.contains("epic") { "epic" } else { "rockstar" };
        found.push((extra.into(), platform));
    }
    for lib in steam_libraries() {
        for name in ["Grand Theft Auto V", "Grand Theft Auto V Enhanced"] {
            found.push((lib.join("steamapps").join("common").join(name), "steam"));
        }
    }
    #[cfg(windows)]
    for name in ["Grand Theft Auto V", "Grand Theft Auto V Enhanced", "GTAV"] {
        for key in [format!(r"SOFTWARE\WOW6432Node\Rockstar Games\{name}"), format!(r"SOFTWARE\Rockstar Games\{name}")] {
            if let Some(p) = reg_str(HKEY_LOCAL_MACHINE, &key, "InstallFolder") {
                found.push((p.into(), "rockstar"));
            }
        }
    }
    for d in ["C", "D", "E", "F"] {
        for name in ["GTAV", "GTAVEnhanced", "Grand Theft Auto V", "Grand Theft Auto V Enhanced"] {
            found.push((format!(r"{d}:\Program Files\Epic Games\{name}").into(), "epic"));
            found.push((format!(r"{d}:\Epic Games\{name}").into(), "epic"));
            found.push((format!(r"{d}:\Program Files\Rockstar Games\{name}").into(), "rockstar"));
        }
    }
    let mut out: Vec<Value> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for (dir, platform) in found {
        if let Some(ed) = edition(&dir) {
            let key = dir.to_string_lossy().to_lowercase();
            if seen.insert(key) {
                out.push(json!({ "path": dir.to_string_lossy(), "edition": ed, "platform": platform }));
            }
        }
    }
    out
}

pub fn current_game() -> String {
    #[cfg(windows)]
    {
        reg_str(HKEY_CURRENT_USER, RAGE_KEY, "game_v_path").unwrap_or_default()
    }
    #[cfg(not(windows))]
    String::new()
}

pub fn current_edition() -> &'static str {
    edition(Path::new(&current_game())).unwrap_or("")
}

pub fn select(path: &str, platform: &str) -> Result<(), String> {
    if edition(Path::new(path)).is_none() {
        return Err("в этой папке нет GTA5.exe или GTA5_Enhanced.exe".into());
    }
    #[cfg(windows)]
    {
        let k = rage_reg().ok_or("нет доступа к реестру RAGE:MP")?;
        k.set_value("game_v_path", &path.to_string()).map_err(|e| e.to_string())?;
        let t = if platform == "epic" { "egs" } else if platform == "rockstar" { "rgl" } else { "steam" };
        k.set_value("type", &t.to_string()).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn launch(address: &str) -> Result<(), String> {
    let dir = rage_dir().ok_or("RAGE:MP не найден")?;
    let (ip, port) = address.rsplit_once(':').unwrap_or((address, "22005"));
    #[cfg(windows)]
    {
        let k = rage_reg().ok_or("нет доступа к реестру RAGE:MP")?;
        for (n, v) in [("launch.type", "connect"), ("launch.ip", ip), ("launch.port", port), ("launch.password", "")] {
            k.set_value(n, &v.to_string()).map_err(|e| e.to_string())?;
        }
        k.set_value("rage_path", &dir.to_string_lossy().to_string()).map_err(|e| e.to_string())?;
    }
    std::process::Command::new(dir.join("ragemp_v.exe"))
        .current_dir(&dir)
        .spawn()
        .map_err(|e| format!("не удалось запустить RAGE:MP: {e}"))?;
    Ok(())
}
