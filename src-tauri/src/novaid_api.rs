
use crate::novaid::Session;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::OnceLock;

pub const BASE: &str = "https://novarp.ru/api/id";

pub type Jar = BTreeMap<String, String>;

#[derive(Clone, Debug)]
pub struct PendingLogin {
    pub login: String,
    pub password: String,
    pub remember: bool,
    pub jar: Jar,
    pub csrf: String,
    pub method: String,
    pub challenge: String,
}

pub enum BeginResult {
    NeedCode { pending: PendingLogin, method: String },
    Success { session: Session },
    Failure { code: &'static str, message: String, retry_after: u32 },
}

fn client() -> &'static reqwest::blocking::Client {
    static C: OnceLock<reqwest::blocking::Client> = OnceLock::new();
    C.get_or_init(|| {
        reqwest::blocking::Client::builder()
            .user_agent("NOVA-Launcher/4.0.3")
            .timeout(std::time::Duration::from_secs(15))
            .build()
            .expect("reqwest client")
    })
}

fn jar_header(jar: &Jar) -> String {
    jar.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("; ")
}

fn collect_cookies(resp: &reqwest::blocking::Response, jar: &mut Jar) {
    for value in resp.headers().get_all(reqwest::header::SET_COOKIE).iter() {
        let Ok(text) = value.to_str() else { continue };
        let Some(pair) = text.split(';').next() else { continue };
        let Some((name, val)) = pair.split_once('=') else { continue };
        if matches!(name, "nova-id-session" | "XSRF-TOKEN") {
            jar.insert(name.to_string(), val.to_string());
        }
    }
}

fn request(
    method: reqwest::Method,
    path: &str,
    body: Option<&Value>,
    jar: &mut Jar,
    csrf: &str,
) -> Result<(u16, Value), String> {
    let url = format!("{BASE}{path}");
    let mut rb = client()
        .request(method, url)
        .header(reqwest::header::ACCEPT, "application/json")
        .header(reqwest::header::REFERER, "https://novarp.ru/auth")
        .header(reqwest::header::ORIGIN, "https://novarp.ru");
    if !jar.is_empty() {
        rb = rb.header(reqwest::header::COOKIE, jar_header(jar));
    }
    if !csrf.is_empty() {
        rb = rb.header("X-CSRF-TOKEN", csrf);
    }
    if let Some(body) = body {
        rb = rb.json(body);
    }
    let resp = rb.send().map_err(|_| "Nova ID временно недоступен".to_string())?;
    let status = resp.status().as_u16();
    collect_cookies(&resp, jar);
    let text = resp.text().map_err(|_| "Не удалось прочитать ответ Nova ID".to_string())?;
    let value = if text.trim().is_empty() { json!({}) } else { serde_json::from_str(&text).map_err(|_| "Некорректный ответ Nova ID".to_string())? };
    Ok((status, value))
}

fn message(v: &Value, fallback: &str) -> String {
    if let Some(errors) = v.get("errors").and_then(Value::as_object) {
        if let Some(first) = errors.values().find_map(|x| x.as_array().and_then(|a| a.first()).and_then(Value::as_str)) {
            return first.to_string();
        }
    }
    v.get("message").and_then(Value::as_str).unwrap_or(fallback).to_string()
}

fn retry(v: &Value) -> u32 {
    v.get("retry_after").and_then(Value::as_u64).unwrap_or(0).min(3600) as u32
}

fn failure(status: u16, v: &Value) -> BeginResult {
    if status == 429 || v.get("error_code").and_then(Value::as_str) == Some("RATE_LIMITED") {
        return BeginResult::Failure { code: "rate_limited", message: message(v, "Слишком много попыток"), retry_after: retry(v).max(1) };
    }
    if v.get("captcha_required").and_then(Value::as_bool) == Some(true) {
        return BeginResult::Failure { code: "captcha_required", message: "Nova ID запросил капчу. Войдите на сайте novarp.ru и повторите позже.".into(), retry_after: 0 };
    }
    if v.get("invalid").and_then(Value::as_bool) == Some(true) || status == 401 || status == 422 {
        return BeginResult::Failure { code: "invalid_credentials", message: message(v, "Неверный логин или пароль"), retry_after: 0 };
    }
    BeginResult::Failure { code: "network", message: message(v, "Nova ID временно недоступен"), retry_after: 0 }
}

fn make_session(login: &str, remember: bool, jar: &Jar, csrf: &str) -> Session {
    let mut bytes = [0u8; 8];
    let _ = getrandom::getrandom(&mut bytes);
    Session {
        v: 2,
        id: format!("web_{}", crate::vault::hex_encode(&bytes)),
        login: login.to_string(),
        token: jar_header(jar),
        csrf: csrf.to_string(),
        issued_at: crate::novaid::now_secs(),
        remember,
    }
}

fn csrf_bootstrap() -> Result<(Jar, String), String> {
    let mut jar = Jar::new();
    let (status, v) = request(reqwest::Method::GET, "/csrf", None, &mut jar, "")?;
    let token = v.get("token").and_then(Value::as_str).unwrap_or_default().to_string();
    if status != 200 || token.is_empty() {
        return Err("Nova ID не выдал CSRF token".into());
    }
    Ok((jar, token))
}

pub fn begin_login(login: &str, password: &str, remember: bool) -> BeginResult {
    let login = login.trim();
    if login.is_empty() || password.chars().count() < 6 {
        return BeginResult::Failure { code: "invalid_credentials", message: "Неверный логин или пароль".into(), retry_after: 0 };
    }
    let Ok((mut jar, csrf)) = csrf_bootstrap() else {
        return BeginResult::Failure { code: "network", message: "Nova ID временно недоступен".into(), retry_after: 0 };
    };
    let body = json!({
        "login": login,
        "password": password,
        "remember": remember,
        "two_factor_code": "",
        "preview_challenge": "",
        "captcha_token": "",
        "redirect": "/profile",
    });
    let Ok((status, v)) = request(reqwest::Method::POST, "/login", Some(&body), &mut jar, &csrf) else {
        return BeginResult::Failure { code: "network", message: "Nova ID временно недоступен".into(), retry_after: 0 };
    };
    if v.get("success").and_then(Value::as_bool) == Some(true) && v.get("user").is_some() {
        return BeginResult::Success { session: make_session(login, remember, &jar, &csrf) };
    }
    if v.get("two_factor_required").and_then(Value::as_bool) == Some(true) {
        let method = v.get("two_factor_method").and_then(Value::as_str).unwrap_or("totp").to_string();
        let challenge = v.get("preview_challenge").and_then(Value::as_str).unwrap_or_default().to_string();
        let pending = PendingLogin { login: login.into(), password: password.into(), remember, jar, csrf, method: method.clone(), challenge };
        return BeginResult::NeedCode { pending, method };
    }
    failure(status, &v)
}

pub fn verify_login(pending: &PendingLogin, code: &str) -> BeginResult {
    let mut jar = pending.jar.clone();
    let mut body = json!({
        "login": pending.login,
        "password": pending.password,
        "remember": pending.remember,
        "two_factor_code": code.trim(),
        "captcha_token": "",
        "redirect": "/profile",
    });
    if !pending.challenge.is_empty() {
        body["preview_challenge"] = pending.challenge.clone().into();
    }
    let Ok((status, v)) = request(reqwest::Method::POST, "/login", Some(&body), &mut jar, &pending.csrf) else {
        return BeginResult::Failure { code: "network", message: "Nova ID временно недоступен".into(), retry_after: 0 };
    };
    if v.get("success").and_then(Value::as_bool) == Some(true) && v.get("user").is_some() {
        return BeginResult::Success { session: make_session(&pending.login, pending.remember, &jar, &pending.csrf) };
    }
    if v.get("two_factor_required").and_then(Value::as_bool) == Some(true) || status == 401 || status == 422 {
        return BeginResult::Failure { code: "invalid_code", message: message(&v, "Неверный код из authenticator"), retry_after: retry(&v) };
    }
    failure(status, &v)
}

fn authed_request(session: &Session, method: reqwest::Method, path: &str) -> Result<(u16, Value), String> {
    let mut jar = Jar::new();
    for part in session.token.split(';') {
        if let Some((k, v)) = part.trim().split_once('=') {
            jar.insert(k.into(), v.into());
        }
    }
    request(method, path, None, &mut jar, &session.csrf)
}

fn jar_from_session(session: &Session) -> Jar {
    let mut jar = Jar::new();
    for part in session.token.split(';') {
        if let Some((k, v)) = part.trim().split_once('=') { jar.insert(k.into(), v.into()); }
    }
    jar
}

pub fn session_valid(session: &Session) -> Result<Option<String>, String> {
    let mut jar = jar_from_session(session);
    let (status, v) = request(reqwest::Method::GET, "/session/check", None, &mut jar, &session.csrf)?;
    if status == 401 || v.get("authenticated").and_then(Value::as_bool) != Some(true) { return Ok(None); }
    Ok(v.pointer("/user/login").and_then(Value::as_str).map(str::to_string).or(Some(session.login.clone())))
}

pub fn logout(session: &Session) {
    let mut jar = jar_from_session(session);
    let _ = request(reqwest::Method::POST, "/logout", Some(&json!({})), &mut jar, &session.csrf);
}

pub fn revoke_session(session: &Session, id: &str) -> Result<Value, String> {
    let mut jar = jar_from_session(session);
    let (status, v) = request(reqwest::Method::DELETE, &format!("/profile/sessions/{id}"), None, &mut jar, &session.csrf)?;
    if status >= 400 { return Err(message(&v, "Не удалось завершить сессию")); }
    Ok(v)
}

fn scalar(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(x)) => x.clone(),
        Some(Value::Number(x)) => x.to_string(),
        Some(Value::Bool(x)) => x.to_string(),
        _ => String::new(),
    }
}
fn s(v: &Value, keys: &[&str]) -> String { keys.iter().find_map(|k| v.get(*k)).map(Some).map(scalar).unwrap_or_default() }
fn n(v: &Value, keys: &[&str]) -> i64 {
    for k in keys {
        match v.get(*k) {
            Some(Value::Number(x)) => return x.as_i64().or_else(|| x.as_f64().map(|f| f as i64)).unwrap_or(0),
            Some(Value::String(x)) => return x.replace(' ', "").parse::<f64>().unwrap_or(0.0) as i64,
            _ => {}
        }
    }
    0
}
fn b(v: &Value, keys: &[&str]) -> bool { keys.iter().find_map(|k| v.get(*k).and_then(Value::as_bool)).unwrap_or(false) }
fn count(v: &Value, key: &str) -> usize {
    v.get(key).map(|x| if x.is_array() { x.as_array().map(|a| a.len()).unwrap_or(0) } else if x.is_object() { x.as_object().map(|o| o.len()).unwrap_or(0) } else { 0 }).unwrap_or(0)
}
fn iso_date(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(x)) => x.clone(),
        Some(Value::Number(x)) => {
            let mut sec = x.as_i64().or_else(|| x.as_f64().map(|f| f as i64)).unwrap_or(0);
            if sec > 10_000_000_000 { sec /= 1000; }
            if sec <= 0 { return String::new(); }
            let days = sec / 86400;
            let rem = sec % 86400;
            let z = days + 719468;
            let era = z.div_euclid(146097);
            let doe = z.rem_euclid(146097);
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let y = yoe + era * 400;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = mp + if mp < 10 { 3 } else { -9 };
            let year = y + if m <= 2 { 1 } else { 0 };
            format!("{year:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, (rem / 60) % 60, rem % 60)
        }
        _ => String::new(),
    }
}

pub fn fetch_profile(session: &Session) -> Result<Value, String> {
    let mut jar = jar_from_session(session);
    let (status, data) = request(reqwest::Method::GET, "/profile/data", None, &mut jar, &session.csrf)?;
    if status == 401 { return Err("Сессия Nova ID истекла".into()); }
    if status != 200 || !data.get("user").is_some_and(|u| u.is_object()) { return Err(message(&data, "Не удалось загрузить профиль Nova ID")); }
    let user = &data["user"];
    let mut characters = Vec::new();
    let mut vehicles = Vec::new();
    let mut hours_total = 0i64;
    if let Some(accounts) = data.get("server_accounts").and_then(Value::as_array) {
        for account in accounts {
            let server = s(account, &["server_name", "name"]);
            for c in account.get("characters").and_then(Value::as_array).into_iter().flatten() {
                let seconds = n(c, &["online_seconds", "seconds_online", "played_seconds"]);
                let hours = if seconds > 0 { seconds / 3600 } else { n(c, &["hours", "online_hours", "played_hours", "online_time"]) };
                hours_total += hours;
                let char_name = s(c,&["username","name","full_name","nickname"]);
                if let Some(list) = c.pointer("/assets/vehicles").and_then(Value::as_array) {
                    for v in list {
                        vehicles.push(json!({
                            "id": n(v,&["id"]), "title": s(v,&["title","model"]), "model": s(v,&["model","title"]),
                            "plate": s(v,&["plate"]), "kind": s(v,&["kind"]), "fuel": n(v,&["fuel"]),
                            "insured": b(v,&["insured"]), "locked": b(v,&["locked"]), "location": s(v,&["location"]),
                            "owner": s(v,&["owner"]), "character": char_name, "server": server,
                        }));
                    }
                }
                characters.push(json!({
                    "id": n(c,&["id","character_id"]), "name": s(c,&["username","name","full_name","nickname"]), "server": server,
                    "level": n(c,&["level","lvl"]), "hours": hours, "faction": s(c,&["faction","fraction","organization"]),
                    "job": s(c,&["member","Member","Rank","job","work"]), "cash": n(c,&["money","cash","money_cash"]), "bank": n(c,&["BankMoney","bank","bank_money","money_bank"]),
                    "lastSeen": iso_date(c.get("LastEnter").or_else(|| c.get("last_seen")).or_else(|| c.get("last_online")).or_else(|| c.get("updated_at"))),
                    "property": c.get("assets").map(|a| count(a,"houses")+count(a,"businesses")+count(a,"storages")).unwrap_or_else(|| n(c,&["property_count","properties"]) as usize),
                    "vehicles": c.get("assets").map(|a| count(a,"vehicles")).unwrap_or_else(|| n(c,&["vehicle_count","cars_count"]) as usize),
                }));
            }
        }
    }
    let sessions: Vec<Value> = data.get("sessions").and_then(Value::as_array).cloned().unwrap_or_default().iter().map(|x| json!({
        "id": x.get("id").map(|v| v.as_str().map(str::to_string).unwrap_or_else(|| v.to_string())).unwrap_or_default(),
        "device": format!("{} / {}", s(x,&["browser"]), s(x,&["os"])).trim_matches(|c| c==' '||c=='/').to_string(),
        "location": s(x,&["location","ip"]), "lastActive": s(x,&["last_active","last_seen","last_seen_at","updated_at"]),
        "current": b(x,&["current","is_current"]),
    })).collect();
    let prime = data.get("server_accounts").and_then(Value::as_array).and_then(|a| a.first()).and_then(|a| a.get("prime")).cloned().unwrap_or(json!({}));
    let vip_until = s(&prime, &["until", "expires_at", "active_until", "freeze_date"]);
    let prime_active = n(&prime,&["days","active_days"]) > 0;
    let mut login = s(user,&["login","username","name"]); if login.is_empty() { login = session.login.clone(); }
    Ok(json!({
        "login": login, "novaId": s(user,&["grand_id","nova_id","id"]), "email": s(user,&["email","masked_email"]),
        "createdAt": s(user,&["created_at","registered_at","registration_date"]),
        "status": if prime_active { "vip" } else { "player" }, "vipUntil": vip_until,
        "coins": n(user,&["coins","balance","nova_coins","donate_coins"]), "hoursTotal": hours_total,
        "twoFactor": b(user,&["two_factor_enabled","totp_enabled"]), "characters": characters, "vehicles": vehicles, "sessions": sessions,
        "activity": [], "achievements": [],
    }))
}
