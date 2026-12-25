//! Кодирование и разбор параметров строки запроса.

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_and_decodes_query_values() {
        assert_eq!(percent_encode("/feed?x=1"), "%2Ffeed%3Fx%3D1");
        assert_eq!(percent_decode("%2Ffeed%3Fx%3D1"), "/feed?x=1");
        assert_eq!(percent_decode("a+b"), "a b");
        assert_eq!(percent_decode("100%"), "100%");
        assert_eq!(percent_encode("семь"), "%D1%81%D0%B5%D0%BC%D1%8C");
        assert_eq!(percent_decode("%D1%81%D0%B5%D0%BC%D1%8C"), "семь");
    }

    #[test]
    fn reads_named_query_parameter() {
        assert_eq!(
            query_param("?q=%D1%81%D0%B5%D0%BC%D1%8C&type=films", "q").as_deref(),
            Some("семь")
        );
        assert_eq!(query_param("q=a+b&type=films", "q").as_deref(), Some("a b"));
        assert_eq!(query_param("?type=films", "q"), None);
        assert_eq!(query_param("", "q"), None);
    }
}
