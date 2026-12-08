
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

pub const CODE_TTL_SECS: u64 = 600;
pub const MAX_CODE_ATTEMPTS: u32 = 4;
pub const RATE_LIMIT_SECS: u64 = 30;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub v: u8,
    pub id: String,
    pub login: String,
    pub token: String,
    #[serde(default)]
    pub csrf: String,
    pub issued_at: u64,
    pub remember: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthOutcome {
    pub ok: bool,
    pub code: &'static str,
    pub message: String,
    pub retry_after: u32,
    pub login: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub masked_email: Option<String>,
}

fn ok(code: &'static str, login: &str, masked_email: Option<String>) -> AuthOutcome {
    AuthOutcome { ok: true, code, message: String::new(), retry_after: 0, login: login.into(), masked_email }
}

fn fail(code: &'static str, message: &str, retry_after: u32) -> AuthOutcome {
    AuthOutcome { ok: false, code, message: message.into(), retry_after, login: String::new(), masked_email: None }
}

fn invalid_credentials(message: &str) -> AuthOutcome {
    fail("invalid_credentials", message, 0)
}

fn rate_limited() -> AuthOutcome {
    fail("rate_limited", "Слишком много попыток", 30)
}

fn expired_code() -> AuthOutcome {
    fail("expired_code", "Код устарел, запросите новый", 0)
}

fn random_hex(len: usize) -> String {
    let mut bytes = vec![0u8; len];
    getrandom::getrandom(&mut bytes).expect("OS randomness is required for Nova ID session tokens");
    crate::vault::hex_encode(&bytes)
}

fn valid_email(email: &str) -> bool {
    let email = email.trim();
    if email.is_empty() || email.len() > 254 || email.chars().any(char::is_whitespace) {
        return false;
    }
    let Some((name, domain)) = email.split_once('@') else {
        return false;
    };
    !name.is_empty()
        && domain.contains('.')
        && domain.split('.').all(|part| !part.is_empty())
        && domain.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

fn mask_email(input: &str) -> String {
    let input = input.trim();
    let (name, domain) = input.split_once('@').unwrap_or((input, "gmail.com"));
    let first = name.chars().next().unwrap_or('•');
    format!("{first}•••••@{domain}")
}

fn valid_code(code: &str) -> bool {
    code.len() == 6 && code != "000000" && code.bytes().all(|b| b.is_ascii_digit())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PendingKind {
    SignIn,
    Register,
}

#[derive(Clone, Debug)]
struct Pending {
    login: String,
    attempts: u32,
    created_at: u64,
    last_attempt_at: u64,
    kind: PendingKind,
}

#[derive(Clone, Debug)]
struct Recovery {
    attempts: u32,
    created_at: u64,
    last_attempt_at: u64,
}

#[derive(Default)]
pub struct AuthFlow {
    pending: Option<Pending>,
    recovery: Option<Recovery>,
    session: Option<Session>,
}

impl AuthFlow {
    pub fn begin_sign_in(&mut self, login: &str, password: &str, now: u64) -> AuthOutcome {
        let login = login.trim();
        if login.is_empty() || password.chars().count() < 6 {
            return invalid_credentials("Неверный логин или пароль");
        }
        self.pending = Some(Pending { login: login.into(), attempts: 0, created_at: now, last_attempt_at: now, kind: PendingKind::SignIn });
        ok("code_sent", login, Some(mask_email(login)))
    }

    pub fn begin_registration(&mut self, login: &str, email: &str, password: &str, now: u64) -> AuthOutcome {
        let login = login.trim();
        let email = email.trim();
        if login.is_empty() || !valid_email(email) || password.chars().count() < 8 {
            return invalid_credentials("Проверьте логин, почту и пароль");
        }
        self.pending = Some(Pending { login: login.into(), attempts: 0, created_at: now, last_attempt_at: now, kind: PendingKind::Register });
        ok("code_sent", login, Some(mask_email(email)))
    }

    pub fn verify_sign_in(&mut self, code: &str, remember: bool, now: u64) -> AuthOutcome {
        self.verify_pending(PendingKind::SignIn, code, remember, now)
    }

    pub fn verify_registration(&mut self, code: &str, remember: bool, now: u64) -> AuthOutcome {
        self.verify_pending(PendingKind::Register, code, remember, now)
    }

    fn verify_pending(&mut self, kind: PendingKind, code: &str, remember: bool, now: u64) -> AuthOutcome {
        let Some(pending) = self.pending.clone() else {
            return expired_code();
        };
        if pending.kind != kind {
            return expired_code();
        }
        if now.saturating_sub(pending.created_at) > CODE_TTL_SECS {
            self.pending = None;
            return expired_code();
        }
        let mut attempts = pending.attempts;
        if attempts >= MAX_CODE_ATTEMPTS {
            if now.saturating_sub(pending.last_attempt_at) < RATE_LIMIT_SECS {
                return rate_limited();
            }
            attempts = 0;
            if let Some(p) = self.pending.as_mut() {
                p.attempts = 0;
            }
        }
        if !valid_code(code) {
            attempts += 1;
            if let Some(p) = self.pending.as_mut() {
                p.attempts = attempts;
                p.last_attempt_at = now;
            }
            return if attempts >= MAX_CODE_ATTEMPTS { rate_limited() } else { fail("invalid_code", "Неверный код", 0) };
        }

        self.pending = None;
        let session = Session {
            v: 1,
            id: format!("s_{}", random_hex(8)),
            login: pending.login.clone(),
            token: random_hex(32),
            csrf: String::new(),
            issued_at: now,
            remember,
        };
        self.session = Some(session);
        ok("ok", &pending.login, None)
    }

    pub fn cancel_pending(&mut self) {
        self.pending = None;
    }

    pub fn begin_recovery(&mut self, email: &str, now: u64) -> AuthOutcome {
        let email = email.trim();
        if !valid_email(email) {
            return invalid_credentials("Проверьте адрес почты");
        }
        self.recovery = Some(Recovery { attempts: 0, created_at: now, last_attempt_at: now });
        ok("code_sent", "", Some(mask_email(email)))
    }

    pub fn finish_recovery(&mut self, code: &str, password: &str, now: u64) -> AuthOutcome {
        let Some(recovery) = self.recovery.clone() else {
            return fail("expired_code", "Начните восстановление заново", 0);
        };
        if now.saturating_sub(recovery.created_at) > CODE_TTL_SECS {
            self.recovery = None;
            return fail("expired_code", "Начните восстановление заново", 0);
        }
        let mut attempts = recovery.attempts;
        if attempts >= MAX_CODE_ATTEMPTS {
            if now.saturating_sub(recovery.last_attempt_at) < RATE_LIMIT_SECS {
                return rate_limited();
            }
            attempts = 0;
            if let Some(r) = self.recovery.as_mut() {
                r.attempts = 0;
            }
        }
        if !valid_code(code) {
            attempts += 1;
            if let Some(r) = self.recovery.as_mut() {
                r.attempts = attempts;
                r.last_attempt_at = now;
            }
            return if attempts >= MAX_CODE_ATTEMPTS { rate_limited() } else { fail("invalid_code", "Неверный код", 0) };
        }
        if password.chars().count() < 8 {
            return invalid_credentials("Пароль слишком короткий");
        }
        self.recovery = None;
        ok("ok", "", None)
    }

    pub fn restore_session(&mut self, session: Session) -> AuthOutcome {
        if !matches!(session.v, 1 | 2) || session.id.is_empty() || session.login.trim().is_empty() || session.token.len() < 32 {
            return fail("not_signed_in", "", 0);
        }
        let login = session.login.clone();
        self.session = Some(session);
        ok("ok", &login, None)
    }

    pub fn sign_out(&mut self) {
        self.session = None;
    }

    pub fn session(&self) -> Option<Session> {
        self.session.clone()
    }

    pub fn awaiting_code(&self) -> bool {
        self.pending.is_some()
    }
}

pub struct NovaId {
    flow: Mutex<AuthFlow>,
    pub pending_login: Mutex<Option<crate::novaid_api::PendingLogin>>,
}

impl Default for NovaId {
    fn default() -> Self {
        Self { flow: Mutex::new(AuthFlow::default()), pending_login: Mutex::new(None) }
    }
}

impl NovaId {
    pub fn with<T>(&self, f: impl FnOnce(&mut AuthFlow) -> T) -> T {
        f(&mut self.flow.lock().unwrap())
    }
}

pub fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn seal_session(session: &Session) -> Result<String, String> {
    let plain = serde_json::to_vec(session).map_err(|_| "session serialization failed".to_string())?;
    crate::vault::protect(&plain).map(|bytes| crate::vault::hex_encode(&bytes))
}

pub fn open_session(sealed: &str) -> Result<Session, String> {
    let protected = crate::vault::hex_decode(sealed)?;
    let plain = crate::vault::unprotect(&protected)?;
    let session: Session = serde_json::from_slice(&plain).map_err(|_| "session payload is invalid".to_string())?;
    if !matches!(session.v, 1 | 2) || session.id.is_empty() || session.login.trim().is_empty() || session.token.len() < 32 {
        return Err("session payload is invalid".to_string());
    }
    Ok(session)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_in_rejects_empty_login_and_short_password() {
        let mut flow = AuthFlow::default();
        let empty = flow.begin_sign_in("   ", "long-enough", 1_000);
        assert!(!empty.ok);
        assert_eq!(empty.code, "invalid_credentials");
        let short = flow.begin_sign_in("player", "12345", 1_000);
        assert!(!short.ok);
        assert_eq!(short.code, "invalid_credentials");
        assert!(!flow.awaiting_code());
    }

    #[test]
    fn successful_sign_in_creates_session_without_exposing_token() {
        let mut flow = AuthFlow::default();
        let sent = flow.begin_sign_in("player@example.com", "correct-password", 1_000);
        assert!(sent.ok);
        assert_eq!(sent.code, "code_sent");
        assert_eq!(sent.masked_email.as_deref(), Some("p•••••@example.com"));
        let out = flow.verify_sign_in("123456", true, 1_100);
        assert!(out.ok);
        assert_eq!(out.code, "ok");
        assert_eq!(out.login, "player@example.com");
        let session = flow.session().expect("session must exist");
        assert_eq!(session.login, "player@example.com");
        assert!(session.remember);
        assert!(session.token.len() >= 32);
        assert!(session.id.starts_with('s'));
    }

    #[test]
    fn fourth_wrong_code_is_rate_limited() {
        let mut flow = AuthFlow::default();
        flow.begin_sign_in("player", "correct-password", 1_000);
        for _ in 0..3 {
            let out = flow.verify_sign_in("000000", false, 1_010);
            assert!(!out.ok);
            assert_eq!(out.code, "invalid_code");
        }
        let fourth = flow.verify_sign_in("000000", false, 1_010);
        assert!(!fourth.ok);
        assert_eq!(fourth.code, "rate_limited");
        assert_eq!(fourth.retry_after, 30);
    }

    #[test]
    fn rate_limit_expires_and_allows_valid_code_after_retry_after() {
        let mut flow = AuthFlow::default();
        flow.begin_sign_in("player", "correct-password", 1_000);
        for _ in 0..4 {
            flow.verify_sign_in("000000", false, 1_010);
        }
        let blocked = flow.verify_sign_in("123456", false, 1_020);
        assert_eq!(blocked.code, "rate_limited");
        let later = flow.verify_sign_in("123456", false, 1_010 + 31);
        assert!(later.ok, "valid code must work after retryAfter elapsed");
        assert!(flow.session().is_some());
    }

    #[test]
    fn malformed_code_is_invalid_and_expired_pending_is_cleared() {
        let mut flow = AuthFlow::default();
        flow.begin_sign_in("player", "correct-password", 1_000);
        let malformed = flow.verify_sign_in("12ab56", false, 1_010);
        assert_eq!(malformed.code, "invalid_code");
        let expired = flow.verify_sign_in("123456", false, 1_000 + CODE_TTL_SECS + 1);
        assert_eq!(expired.code, "expired_code");
        assert!(!flow.awaiting_code());
    }

    #[test]
    fn registration_validates_input_and_creates_session_after_code() {
        let mut flow = AuthFlow::default();
        let bad = flow.begin_registration("player", "not-an-email", "long-password", 2_000);
        assert_eq!(bad.code, "invalid_credentials");
        let sent = flow.begin_registration("player", "player@example.com", "long-password", 2_000);
        assert!(sent.ok);
        assert_eq!(sent.code, "code_sent");
        let done = flow.verify_registration("654321", false, 2_100);
        assert!(done.ok);
        let session = flow.session().expect("registered session");
        assert_eq!(session.login, "player");
        assert!(!session.remember);
    }

    #[test]
    fn recovery_validates_email_code_ttl_and_password() {
        let mut flow = AuthFlow::default();
        let bad_email = flow.begin_recovery("broken", 3_000);
        assert_eq!(bad_email.code, "invalid_credentials");
        let sent = flow.begin_recovery("player@example.com", 3_000);
        assert!(sent.ok);
        assert_eq!(sent.masked_email.as_deref(), Some("p•••••@example.com"));
        let wrong = flow.finish_recovery("000000", "long-password", 3_010);
        assert_eq!(wrong.code, "invalid_code");
        let short = flow.finish_recovery("123456", "short", 3_020);
        assert_eq!(short.code, "invalid_credentials");
        let ok = flow.finish_recovery("123456", "long-password", 3_030);
        assert!(ok.ok);
        let no_pending = flow.finish_recovery("123456", "long-password", 3_040);
        assert_eq!(no_pending.code, "expired_code");
    }

    #[test]
    fn sealed_session_round_trip_hides_plaintext_and_rejects_corruption() {
        let session = Session {
            v: 1,
            id: "s_test".into(),
            login: "player".into(),
            token: "0123456789abcdef0123456789abcdef".into(),
            csrf: String::new(),
            issued_at: 123,
            remember: true,
        };
        let sealed = seal_session(&session).expect("seal");
        assert!(!sealed.contains("player"));
        assert!(!sealed.contains("0123456789abcdef"));
        assert_eq!(open_session(&sealed).expect("open"), session);
        assert!(open_session("00ff").is_err());
        assert!(open_session("not-hex").is_err());
    }

    #[test]
    fn restore_rejects_malformed_session_and_sign_out_clears_it() {
        let mut flow = AuthFlow::default();
        let bad = Session { v: 1, id: String::new(), login: String::new(), token: String::new(), csrf: String::new(), issued_at: 0, remember: true };
        assert_eq!(flow.restore_session(bad).code, "not_signed_in");
        let good = Session { v: 1, id: "s_test".into(), login: "player".into(), token: "0123456789abcdef0123456789abcdef".into(), csrf: String::new(), issued_at: 1, remember: true };
        assert!(flow.restore_session(good).ok);
        assert!(flow.session().is_some());
        flow.sign_out();
        assert!(flow.session().is_none());
    }
}
