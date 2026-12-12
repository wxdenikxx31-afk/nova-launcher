use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Data {
    pub settings: Value,
    pub saved_server: (u32, String),
    pub game_path: String,
    pub ragemp_path: String,
    pub installed: bool,
    pub revoked: Vec<String>,
    pub core_path: String,
    pub auth_session: String,
    pub mods: std::collections::BTreeMap<String, String>,
    pub game_paths: std::collections::BTreeMap<String, String>,
    pub install_id: String,
}

pub struct Store {
    path: PathBuf,
    data: Mutex<Data>,
}

impl Store {
    pub fn open(dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("launcher.json");
        let data = fs::read(&path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        Self { path, data: Mutex::new(data) }
    }

    pub fn read<T>(&self, f: impl FnOnce(&Data) -> T) -> T {
        f(&self.data.lock().unwrap())
    }

    pub fn write(&self, f: impl FnOnce(&mut Data)) {
        let snapshot = {
            let mut d = self.data.lock().unwrap();
            f(&mut d);
            d.clone()
        };
        let tmp = self.path.with_extension("json.tmp");
        if let Ok(bytes) = serde_json::to_vec_pretty(&snapshot) {
            if fs::write(&tmp, bytes).is_ok() {
                let _ = fs::rename(&tmp, &self.path);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_schema_has_sealed_session_without_plaintext_login() {
        let value = serde_json::to_value(Data::default()).unwrap();
        assert!(value.get("authSession").is_some(), "authSession must exist in schema v2");
        assert!(value.get("signedIn").is_none(), "signedIn legacy plaintext flag must not serialize");
        assert!(value.get("login").is_none(), "login plaintext field must not serialize");
    }
}
