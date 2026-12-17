
use serde_json::{json, Value};
use std::fs;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

pub struct Fetched {
    pub value: Value,
    pub source: &'static str,
}

fn client() -> &'static reqwest::blocking::Client {
    static C: OnceLock<reqwest::blocking::Client> = OnceLock::new();
    C.get_or_init(|| {
        reqwest::blocking::Client::builder()
            .user_agent(concat!("NOVA-Launcher/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(8))
            .build()
            .expect("reqwest client")
    })
}

pub fn feed_url(name: &str) -> String {
    crate::content::get()["feeds"][name].as_str().unwrap_or("").trim().to_string()
}

fn cache_path(dir: &Path, name: &str) -> PathBuf {
    dir.join("cache").join(format!("{name}.json"))
}

fn write_cache(path: &Path, value: &Value) {
    if let (Some(parent), Ok(bytes)) = (path.parent(), serde_json::to_vec(value)) {
        let _ = fs::create_dir_all(parent);
        let tmp = path.with_extension("json.tmp");
        if fs::write(&tmp, bytes).is_ok() {
            let _ = fs::rename(&tmp, path);
        }
    }
}

fn read_cache(path: &Path) -> Option<Value> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

fn extract_https_host(url: &str) -> Option<&str> {
    let rest = url.strip_prefix("https://")?;
    let authority = rest.split(['/', '?', '#']).next()?;
    let host = authority.split(':').next()?;
    if host.is_empty() || !host.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-') {
        return None;
    }
    Some(host)
}

fn parse_doh_ipv4(v: &Value) -> Option<Ipv4Addr> {
    v["Answer"]
        .as_array()?
        .iter()
        .filter(|a| a["type"].as_i64() == Some(1))
        .find_map(|a| a["data"].as_str()?.parse::<Ipv4Addr>().ok())
}

fn resolve_via_doh(host: &str) -> Option<Ipv4Addr> {
    let doh_url = format!("https://dns.google/resolve?name={host}&type=A");
    let resp = client()
        .get(doh_url)
        .header(reqwest::header::ACCEPT, "application/dns-json")
        .send()
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let body = resp.json::<Value>().ok()?;
    parse_doh_ipv4(&body)
}

fn get_json(url: &str, accept: &str) -> Result<Value, String> {
    if !url.starts_with("https://") {
        return Err("разрешены только https-адреса".into());
    }
    let direct = client().get(url).header(reqwest::header::ACCEPT, accept).send();
    let resp = match direct {
        Ok(r) => r,
        Err(first_err) => {
            let Some(host) = extract_https_host(url) else {
                return Err(first_err.to_string());
            };
            let Some(ip) = resolve_via_doh(host) else {
                return Err(first_err.to_string());
            };
            let doh_client = reqwest::blocking::Client::builder()
                .user_agent(concat!("NOVA-Launcher/", env!("CARGO_PKG_VERSION")))
                .timeout(Duration::from_secs(8))
                .resolve(host, SocketAddr::new(IpAddr::V4(ip), 443))
                .build()
                .map_err(|e| e.to_string())?;
            doh_client
                .get(url)
                .header(reqwest::header::ACCEPT, accept)
                .send()
                .map_err(|e| e.to_string())?
        }
    };
    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status().as_u16()));
    }
    resp.json::<Value>().map_err(|e| e.to_string())
}

pub fn post_json(url: &str, body: &Value) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err("разрешены только https-адреса".into());
    }
    let direct = client().post(url).json(body).send();
    let resp = match direct {
        Ok(r) => r,
        Err(first_err) => {
            let host = extract_https_host(url).ok_or_else(|| first_err.to_string())?;
            let ip = resolve_via_doh(host).ok_or_else(|| first_err.to_string())?;
            reqwest::blocking::Client::builder()
                .user_agent(concat!("NOVA-Launcher/", env!("CARGO_PKG_VERSION")))
                .timeout(Duration::from_secs(8))
                .resolve(host, SocketAddr::new(IpAddr::V4(ip), 443))
                .build()
                .map_err(|e| e.to_string())?
                .post(url)
                .json(body)
                .send()
                .map_err(|e| e.to_string())?
        }
    };
    if resp.status().is_success() { Ok(()) } else { Err(format!("HTTP {}", resp.status().as_u16())) }
}

pub fn fetch(url: &str, accept: &str, dir: &Path, cache: &str) -> Option<Fetched> {
    if url.is_empty() {
        return None;
    }
    let path = cache_path(dir, cache);
    match get_json(url, accept) {
        Ok(value) => {
            write_cache(&path, &value);
            Some(Fetched { value, source: "remote" })
        }
        Err(_) => read_cache(&path).map(|value| Fetched { value, source: "cache" }),
    }
}

fn items(v: &Value, key: &str) -> Vec<Value> {
    match v {
        Value::Array(a) => a.clone(),
        Value::Object(o) => o.get(key).and_then(|x| x.as_array()).cloned().unwrap_or_default(),
        _ => Vec::new(),
    }
}

fn s(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or("").to_string()
}

fn n(v: &Value, k: &str, d: i64) -> i64 {
    v[k].as_i64().unwrap_or(d)
}

pub fn normalize_servers(v: &Value) -> Vec<Value> {
    items(v, "servers")
        .into_iter()
        .filter_map(|x| {
            let id = x["id"].as_i64()?;
            let name = x["name"].as_str().filter(|t| !t.is_empty())?;
            let max = n(&x, "maxPlayers", 0).max(0);
            let tags: Vec<Value> = x["tags"]
                .as_array()
                .map(|a| a.iter().filter_map(|t| t.as_str()).map(|t| json!(t)).collect())
                .unwrap_or_default();
            let mut out = json!({
                "id": id,
                "name": name,
                "tag": if x["tag"].is_null() { format!("{id:02}") } else { s(&x, "tag") },
                "online": n(&x, "online", 0).max(0),
                "maxPlayers": max,
                "queue": n(&x, "queue", 0).max(0),
                "multiplier": n(&x, "multiplier", 1).max(1),
                "address": s(&x, "address"),
                "isOnline": x["isOnline"].as_bool().unwrap_or(true),
                "isNew": x["isNew"].as_bool().unwrap_or(false),
                "recommended": x["recommended"].as_bool().unwrap_or(false),
                "tags": tags,
            });
            if let Some(p) = x["ping"].as_i64() {
                out["ping"] = p.into();
            }
            Some(out)
        })
        .collect()
}

pub fn normalize_news(v: &Value) -> Vec<Value> {
    items(v, "news")
        .into_iter()
        .filter_map(|x| {
            let slug = x["slug"].as_str().filter(|t| !t.is_empty())?;
            let title = x["title"].as_str().filter(|t| !t.is_empty())?;
            let mut out = json!({
                "slug": slug,
                "title": title,
                "description": s(&x, "description"),
                "category": if x["category"].as_str().unwrap_or("").is_empty() { "Новости".to_string() } else { s(&x, "category") },
                "img": s(&x, "img"),
                "url": s(&x, "url"),
                "date": s(&x, "date"),
                "pinned": x["pinned"].as_bool().unwrap_or(false),
                "content": s(&x, "content"),
                "views": n(&x, "views", 0),
            });
            if let Some(e) = x["endsAt"].as_str() {
                out["endsAt"] = e.into();
            }
            Some(out)
        })
        .collect()
}

pub fn normalize_changelog(v: &Value) -> Vec<Value> {
    items(v, "changelog")
        .into_iter()
        .filter_map(|x| {
            let version = x["version"].as_str().filter(|t| !t.is_empty())?;
            let entries: Vec<Value> = x["entries"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .enumerate()
                        .filter_map(|(i, e)| {
                            let content = e["content"].as_str().filter(|t| !t.is_empty())?;
                            let kind = match e["type"].as_str() {
                                Some(k @ ("added" | "fixed" | "changed")) => k,
                                _ => "changed",
                            };
                            Some(json!({ "id": e["id"].as_i64().unwrap_or(i as i64 + 1), "type": kind, "content": content }))
                        })
                        .collect()
                })
                .unwrap_or_default();
            let mut out = json!({
                "id": x["id"].as_i64().unwrap_or(0),
                "version": version,
                "title": s(&x, "title"),
                "summary": s(&x, "summary"),
                "publishedAt": s(&x, "publishedAt"),
                "entries": entries,
            });
            if let Some(sv) = x["server"].as_str().filter(|t| !t.is_empty()) {
                out["server"] = sv.into();
            }
            if let Some(scale @ ("major" | "patch" | "hotfix")) = x["scale"].as_str() {
                out["scale"] = scale.into();
            }
            if let Some(hl) = x["highlights"].as_array() {
                let list: Vec<Value> = hl.iter().filter_map(|h| h.as_str()).filter(|h| !h.is_empty()).map(|h| json!(h)).collect();
                if !list.is_empty() {
                    out["highlights"] = json!(list);
                }
            }
            if let Some(secs) = x["sections"].as_array() {
                let sections: Vec<Value> = secs
                    .iter()
                    .enumerate()
                    .filter_map(|(si, sec)| {
                        let title = sec["title"].as_str().filter(|t| !t.is_empty())?;
                        let icon = sec["icon"].as_str().filter(|t| !t.is_empty()).unwrap_or("sparkles");
                        let bullets: Vec<Value> = sec["items"]
                            .as_array()?
                            .iter()
                            .enumerate()
                            .filter_map(|(bi, it)| {
                                let text = it["text"].as_str().filter(|t| !t.is_empty())?;
                                let kind = match it["kind"].as_str() {
                                    Some(k @ ("new" | "fix" | "balance" | "change")) => k,
                                    _ => "change",
                                };
                                let mut b = json!({
                                    "id": it["id"].as_i64().unwrap_or(bi as i64 + 1),
                                    "kind": kind,
                                    "text": text,
                                });
                                if let Some(subj) = it["subject"].as_str().filter(|t| !t.is_empty()) {
                                    b["subject"] = subj.into();
                                }
                                Some(b)
                            })
                            .collect();
                        if bullets.is_empty() {
                            return None;
                        }
                        let sid = sec["id"].as_str().filter(|t| !t.is_empty()).map(String::from).unwrap_or_else(|| format!("s{}", si + 1));
                        Some(json!({ "id": sid, "title": title, "icon": icon, "items": bullets }))
                    })
                    .collect();
                if !sections.is_empty() {
                    out["sections"] = json!(sections);
                }
            }
            Some(out)
        })
        .collect()
}

pub fn normalize_mods(v: &Value) -> Vec<Value> {
    items(v, "mods")
        .into_iter()
        .filter_map(|x| {
            let id = x["id"].as_str().filter(|t| is_safe_id(t))?;
            let title = x["title"].as_str().filter(|t| !t.is_empty())?;
            Some(json!({
                "id": id,
                "title": title,
                "description": s(&x, "description"),
                "category": s(&x, "category"),
                "version": s(&x, "version"),
                "author": s(&x, "author"),
                "size": n(&x, "size", 0).max(0),
                "url": s(&x, "url"),
                "sha256": s(&x, "sha256").to_lowercase(),
                "preview": s(&x, "preview"),
                "features": x["features"].as_array().map(|a| a.iter().filter_map(|f| f.as_str()).map(|f| json!(f)).collect::<Vec<_>>()).unwrap_or_default(),
            }))
        })
        .collect()
}

pub fn is_safe_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

pub fn parse_release_body(body: &str) -> (String, Vec<(&'static str, String)>) {
    fn clean(line: &str) -> String {
        let mut out = String::new();
        let mut rest = line.trim().trim_start_matches(['-', '*', '+', '•']).trim();
        while let Some(i) = rest.find('[') {
            let (head, tail) = rest.split_at(i);
            out.push_str(head);
            match (tail.find("]("), tail.find(')')) {
                (Some(a), Some(b)) if a < b => {
                    out.push_str(&tail[1..a]);
                    rest = &tail[b + 1..];
                }
                _ => {
                    out.push('[');
                    rest = &tail[1..];
                }
            }
        }
        out.push_str(rest);
        out.replace("**", "").replace("__", "").replace('`', "").trim().to_string()
    }

    fn classify(text: &str) -> &'static str {
        let t = text.to_lowercase();
        if t.contains("исправ") || t.contains("почин") || t.contains("fix") {
            "fixed"
        } else if t.contains("добав") || t.contains("нов") || t.contains("появил") || t.contains("add") {
            "added"
        } else {
            "changed"
        }
    }

    let mut heading: Option<&'static str> = None;
    let mut entries = Vec::new();
    let mut summary = String::new();
    for raw in body.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with("**Full Changelog") || line.starts_with("---") {
            continue;
        }
        if line.starts_with('#') {
            let text = clean(line.trim_start_matches('#'));
            heading = Some(classify(&text)).filter(|_| {
                let t = text.to_lowercase();
                ["добав", "нов", "измен", "исправ", "fix", "add", "chang"].iter().any(|k| t.contains(k))
            });
            continue;
        }
        let bullet = line.starts_with(['-', '*', '+', '•']);
        let text = clean(line);
        if text.is_empty() {
            continue;
        }
        if summary.is_empty() {
            summary = text.clone();
        }
        let sentences: Vec<String> = if bullet {
            vec![text]
        } else {
            text.split_inclusive(['.', '!', '?']).map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect()
        };
        for sentence in sentences {
            entries.push((heading.unwrap_or_else(|| classify(&sentence)), sentence));
        }
    }
    (summary, entries)
}

pub fn github_releases(raw: &Value, beta: bool) -> Vec<Value> {
    raw.as_array()
        .map(|a| {
            a.iter()
                .filter(|r| !r["draft"].as_bool().unwrap_or(false) && (beta || !r["prerelease"].as_bool().unwrap_or(false)))
                .filter_map(|r| {
                    let tag = r["tag_name"].as_str()?;
                    let (summary, entries) = parse_release_body(r["body"].as_str().unwrap_or(""));
                    let entries: Vec<Value> = entries
                        .into_iter()
                        .enumerate()
                        .map(|(i, (k, c))| json!({ "id": i + 1, "type": k, "content": c }))
                        .collect();
                    Some(json!({
                        "id": r["id"].as_i64().unwrap_or(0),
                        "version": tag.trim_start_matches(['v', 'V']),
                        "title": r["name"].as_str().filter(|t| !t.is_empty()).unwrap_or(tag),
                        "summary": summary,
                        "publishedAt": r["published_at"].as_str().unwrap_or(""),
                        "entries": entries,
                    }))
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn releases_url(repo: &str) -> String {
    format!("https://api.github.com/repos/{repo}/releases?per_page=30")
}

pub fn paginate(all: &[Value], page: usize, per_page: usize) -> Value {
    let per_page = per_page.max(1);
    let page = page.max(1);
    let last = all.len().div_ceil(per_page).max(1);
    let items: Vec<Value> = all.iter().skip((page - 1) * per_page).take(per_page).cloned().collect();
    json!({ "ok": true, "items": items, "currentPage": page, "lastPage": last, "total": all.len() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn servers_fill_defaults_and_skip_broken() {
        let raw = json!({ "servers": [
            { "id": 7, "name": "Aurora", "online": 50, "maxPlayers": 100, "tags": ["ММ", 5] },
            { "id": 8 },
            { "name": "no id" }
        ]});
        let list = normalize_servers(&raw);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0]["tag"], "07");
        assert_eq!(list[0]["multiplier"], 1);
        assert_eq!(list[0]["tags"], json!(["ММ"]));
        assert!(list[0].get("ping").is_none());
    }

    #[test]
    fn feeds_accept_bare_arrays() {
        assert_eq!(normalize_news(&json!([{ "slug": "a", "title": "T" }])).len(), 1);
        let cl = normalize_changelog(&json!([{
            "version": "05.12",
            "scale": "hotfix",
            "highlights": ["Одежда"],
            "sections": [{
                "id": "s1",
                "title": "Одежда",
                "icon": "shirt",
                "items": [{ "id": 1, "kind": "fix", "subject": "Шарф", "text": "поправили форму" }]
            }]
        }]));
        assert_eq!(cl.len(), 1);
        assert_eq!(cl[0]["scale"], "hotfix");
        assert_eq!(cl[0]["sections"][0]["icon"], "shirt");
        assert_eq!(cl[0]["sections"][0]["items"][0]["subject"], "Шарф");
    }

    #[test]
    fn mods_reject_unsafe_ids() {
        let raw = json!([{ "id": "../evil", "title": "x" }, { "id": "ok-1", "title": "y", "sha256": "ABC" }]);
        let list = normalize_mods(&raw);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0]["sha256"], "abc");
    }

    #[test]
    fn release_body_sentences_and_bullets() {
        let (summary, e) = parse_release_body("Добавлена вкладка. Исправлен вылет.");
        assert_eq!(summary, "Добавлена вкладка. Исправлен вылет.");
        assert_eq!(e[0].0, "added");
        assert_eq!(e[1].0, "fixed");

        let (_, e) = parse_release_body("## Исправлено\n- Вылет при [входе](https://x.y)\n## Изменено\n- **Быстрее** старт");
        assert_eq!(e[0], ("fixed", "Вылет при входе".to_string()));
        assert_eq!(e[1], ("changed", "Быстрее старт".to_string()));
    }

    #[test]
    fn github_hides_drafts_and_prereleases_unless_beta() {
        let raw = json!([
            { "tag_name": "v2.0.0-rc", "prerelease": true, "body": "x" },
            { "tag_name": "v1.0.0", "name": "NOVA 1.0", "body": "Hi", "published_at": "2026-01-01T00:00:00Z" },
            { "tag_name": "v0", "draft": true }
        ]);
        assert_eq!(github_releases(&raw, false).len(), 1);
        assert_eq!(github_releases(&raw, true).len(), 2);
        assert_eq!(github_releases(&raw, false)[0]["version"], "1.0.0");
    }

    #[test]
    fn doh_helpers_extract_host_and_ipv4() {
        assert_eq!(
            extract_https_host("https://nova-updates-worker.wxdenikxx31.workers.dev/changelog.json"),
            Some("nova-updates-worker.wxdenikxx31.workers.dev")
        );
        assert_eq!(extract_https_host("http://example.com"), None);
        let sample = json!({
            "Answer": [
                { "type": 5, "data": "alias.example." },
                { "type": 1, "data": "188.114.97.0" }
            ]
        });
        assert_eq!(parse_doh_ipv4(&sample), Some(Ipv4Addr::new(188, 114, 97, 0)));
    }

    #[test]
    #[ignore]
    fn live_worker_fetch_over_doh() {
        let dir = std::env::temp_dir().join("nova-feed-live-test");
        let got = fetch(
            "https://nova-updates-worker.wxdenikxx31.workers.dev/changelog.json",
            "application/json",
            &dir,
            "changelog",
        )
        .expect("must fetch live worker feed");
        let list = normalize_changelog(&got.value);
        assert!(list.len() >= 6, "expected >= 6 releases, got {}", list.len());
        assert!(list[0]["sections"].as_array().is_some_and(|a| !a.is_empty()));
        let _ = fs::remove_dir_all(dir);
    }
}
