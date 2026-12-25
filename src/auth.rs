//! Разбор параметров входа `/login`: состояние, безопасный `next` и `intent`.

use crate::store::validate_next;

/// Состояние экрана входа.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginState {
    /// Обычный экран входа.
    Ready,
    /// Ссылка истекла или уже использована.
    Expired,
    /// Не удалось подтвердить вход из Mini App.
    MiniApp,
}

impl LoginState {
    /// Разбирает значение параметра `state`.
    pub fn parse(value: Option<&str>) -> Self {
        match value {
            Some("expired") => LoginState::Expired,
            Some("miniapp") => LoginState::MiniApp,
            _ => LoginState::Ready,
        }
    }
}

/// Параметры экрана входа из строки запроса.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginParams {
    pub state: LoginState,
    pub next: Option<String>,
    pub intent: Option<String>,
}

impl LoginParams {
    /// Безопасный `next` после декодирования или `None`.
    pub fn safe_next(&self) -> Option<String> {
        self.next.as_deref().and_then(validate_next)
    }

    /// Путь возврата после входа: безопасный `next` или `/`.
    pub fn destination(&self) -> String {
        self.safe_next().unwrap_or_else(|| "/".to_string())
    }
}

/// Декодирует значение из строки запроса (`%2F` → `/`, `+` → пробел).
pub fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' if i + 2 < bytes.len() => {
                if let (Some(hi), Some(lo)) = (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                    out.push((hi << 4) | lo);
                    i += 3;
                } else {
                    out.push(b'%');
                    i += 1;
                }
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            byte => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Кодирует значение для строки запроса.
pub fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Достаёт декодированный параметр из строки запроса.
pub fn query_param(search: &str, key: &str) -> Option<String> {
    let query = search.trim_start_matches('?');
    for pair in query.split('&') {
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        if percent_decode(name) == key {
            return Some(percent_decode(value));
        }
    }
    None
}

/// Разбирает `state`, `next` и `intent` из строки запроса `/login`.
pub fn parse_login(search: &str) -> LoginParams {
    let state = LoginState::parse(query_param(search, "state").as_deref());
    LoginParams {
        state,
        next: query_param(search, "next"),
        intent: query_param(search, "intent"),
    }
}

/// Ссылка на `/login` с сохранёнными `next` и `intent`.
pub fn login_href(next: Option<&str>, intent: Option<&str>) -> String {
    let mut href = "/login".to_string();
    let mut first = true;
    for (key, value) in [("next", next), ("intent", intent)] {
        if let Some(value) = value {
            href.push(if first { '?' } else { '&' });
            first = false;
            href.push_str(key);
            href.push('=');
            href.push_str(&percent_encode(value));
        }
    }
    href
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_login_states() {
        assert_eq!(parse_login("").state, LoginState::Ready);
        assert_eq!(parse_login("?state=expired").state, LoginState::Expired);
        assert_eq!(parse_login("?state=miniapp").state, LoginState::MiniApp);
        assert_eq!(parse_login("?state=unknown").state, LoginState::Ready);
    }

    #[test]
    fn decodes_and_validates_next() {
        let params = parse_login("?state=expired&next=%2Ffeed%3Fx%3D1&intent=follow");
        assert_eq!(params.state, LoginState::Expired);
        assert_eq!(params.next.as_deref(), Some("/feed?x=1"));
        assert_eq!(params.intent.as_deref(), Some("follow"));
        assert_eq!(params.safe_next().as_deref(), Some("/feed?x=1"));
        assert_eq!(params.destination(), "/feed?x=1");

        assert_eq!(parse_login("?next=%2Ffeed").destination(), "/feed");
        assert_eq!(parse_login("?next=%2F%2Fevil.com").destination(), "/");
        assert_eq!(parse_login("?next=%2F%5Cevil.com").destination(), "/");
    }

    #[test]
    fn rejects_unsafe_next_and_falls_back_to_root() {
        for search in [
            "",
            "?next=//evil.com",
            "?next=https://evil.com",
            "?next=http%3A%2F%2Fevil.com",
            "?next=%2F%2Fevil.com",
            "?next=javascript%3Aalert(1)",
        ] {
            let params = parse_login(search);
            assert_eq!(params.safe_next(), None, "search: {search}");
            assert_eq!(params.destination(), "/", "search: {search}");
        }
    }

    #[test]
    fn builds_login_href_preserving_next_and_intent() {
        let href = login_href(Some("/feed?x=1&intent=like"), Some("follow"));
        assert_eq!(
            href,
            "/login?next=%2Ffeed%3Fx%3D1%26intent%3Dlike&intent=follow"
        );
        let params = parse_login(href.trim_start_matches("/login"));
        assert_eq!(params.next.as_deref(), Some("/feed?x=1&intent=like"));
        assert_eq!(params.intent.as_deref(), Some("follow"));
        assert_eq!(login_href(None, None), "/login");
    }
}
