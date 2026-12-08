
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

const MAX_BYTES: u64 = 512 * 1024 * 1024;

pub fn root(dir: &Path) -> PathBuf {
    dir.join("mods")
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

fn file_name(url: &str, id: &str) -> String {
    let raw = url.split(['?', '#']).next().unwrap_or("").rsplit('/').next().unwrap_or("");
    let clean: String = raw.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')).collect();
    if clean.is_empty() || clean.starts_with('.') { format!("{id}.bin") } else { clean }
}

pub fn install(dir: &Path, m: &Value) -> Result<(), String> {
    let id = m["id"].as_str().filter(|i| crate::feed::is_safe_id(i)).ok_or("некорректный id мода")?;
    let url = m["url"].as_str().unwrap_or("");
    if url.is_empty() {
        return Ok(());
    }
    let expected = m["sha256"].as_str().unwrap_or("").to_lowercase();
    if expected.len() != 64 {
        return Err("у мода нет контрольной суммы SHA-256 — установка отклонена".into());
    }
    if !url.starts_with("https://") {
        return Err("файл мода должен раздаваться по https".into());
    }
    let resp = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|e| e.to_string())?
        .get(url)
        .send()
        .map_err(|e| format!("не удалось скачать: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("сервер ответил HTTP {}", resp.status().as_u16()));
    }
    if resp.content_length().is_some_and(|l| l > MAX_BYTES) {
        return Err("файл слишком большой".into());
    }
    let mut bytes = Vec::new();
    resp.take(MAX_BYTES + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err("файл слишком большой".into());
    }
    if sha256_hex(&bytes) != expected {
        return Err("контрольная сумма не совпала — файл не сохранён".into());
    }
    let target = root(dir).join(id);
    let _ = fs::remove_dir_all(&target);
    fs::create_dir_all(&target).map_err(|e| e.to_string())?;
    fs::write(target.join(file_name(url, id)), bytes).map_err(|e| e.to_string())
}

pub fn remove(dir: &Path, id: &str) -> Result<(), String> {
    if !crate::feed::is_safe_id(id) {
        return Err("некорректный id мода".into());
    }
    let target = root(dir).join(id);
    if target.exists() {
        fs::remove_dir_all(target).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_known_vector() {
        assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    #[test]
    fn file_name_is_sanitized() {
        assert_eq!(file_name("https://x.y/a/../b c.zip?t=1", "m"), "bc.zip");
        assert_eq!(file_name("https://x.y/", "m"), "m.bin");
    }

    #[test]
    fn install_refuses_without_checksum_and_unsafe_ids() {
        let tmp = std::env::temp_dir().join("nova-mods-test");
        let m = serde_json::json!({ "id": "a", "url": "https://x.y/f.zip", "sha256": "" });
        assert!(install(&tmp, &m).is_err());
        assert!(install(&tmp, &serde_json::json!({ "id": "../a" })).is_err());
        assert!(remove(&tmp, "../a").is_err());
    }
}
