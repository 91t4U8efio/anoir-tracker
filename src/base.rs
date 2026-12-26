//! Базовый путь приложения для работы в корне домена и в подкаталоге GitHub Pages.

use std::cell::RefCell;

thread_local! {
    static CURRENT_BASE: RefCell<String> = const { RefCell::new(String::new()) };
}

fn stored_base() -> String {
    CURRENT_BASE.with(|slot| {
        let value = slot.borrow();
        if value.is_empty() {
            "/".to_string()
        } else {
            value.clone()
        }
    })
}

/// Нормализует базовый путь к виду `/` или `/anoir-tracker/`.
pub fn normalize_base(raw: &str) -> String {
    let mut value = raw.trim();
    if value.is_empty() {
        return "/".to_string();
    }
    if let Some(index) = value.find("://") {
        let after_scheme = &value[index + 3..];
        value = after_scheme
            .find('/')
            .map(|slash| &after_scheme[slash..])
            .unwrap_or("/");
    }
    let path = value.split(['?', '#']).next().unwrap_or("").trim();
    let trimmed = path.trim_matches('/');
    if trimmed.is_empty() {
        "/".to_string()
    } else {
        format!("/{trimmed}/")
    }
}

fn is_external(path: &str) -> bool {
    path.starts_with("http://")
        || path.starts_with("https://")
        || path.starts_with("mailto:")
        || path.starts_with("tel:")
        || path.starts_with('#')
        || path.starts_with("data:")
        || path.starts_with("blob:")
        || path.starts_with("//")
        || path.starts_with("javascript:")
}

/// Добавляет базовый путь к внутреннему маршруту, не меняя внешние ссылки.
pub fn with_base(base: &str, path: &str) -> String {
    if path.is_empty() || is_external(path) || !path.starts_with('/') {
        return path.to_string();
    }
    let base = normalize_base(base);
    if base == "/" {
        return path.to_string();
    }
    let prefix = base.trim_end_matches('/');
    if path == prefix
        || path.starts_with(&format!("{prefix}/"))
        || path.starts_with(&format!("{prefix}?"))
        || path.starts_with(&format!("{prefix}#"))
    {
        return path.to_string();
    }
    if path == "/" {
        return base;
    }
    format!("{prefix}{path}")
}

/// Срезает базовый путь из `pathname` браузера.
pub fn strip_base(base: &str, pathname: &str) -> String {
    let base = normalize_base(base);
    if base == "/" {
        return pathname.to_string();
    }
    let prefix = base.trim_end_matches('/');
    if pathname == prefix {
        return "/".to_string();
    }
    if let Some(rest) = pathname.strip_prefix(prefix) {
        if rest.starts_with('/') {
            if rest == "/" {
                return "/".to_string();
            }
            return rest.to_string();
        }
    }
    pathname.to_string()
}

/// Текущий базовый путь, прочитанный из документа при старте.
pub fn current_base() -> String {
    stored_base()
}

/// Запоминает нормализованный базовый путь.
pub fn set_base(raw: &str) {
    let normalized = normalize_base(raw);
    CURRENT_BASE.with(|slot| *slot.borrow_mut() = normalized);
}

/// Значение для пропа `base` у `<Router>`: `None` для корня.
pub fn router_base() -> Option<String> {
    let base = stored_base();
    if base == "/" {
        None
    } else {
        Some(base.trim_end_matches('/').to_string())
    }
}

/// Читает `<base href>` документа один раз при старте приложения.
#[cfg(target_arch = "wasm32")]
pub fn init_from_document() {
    let href = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.query_selector("base").ok().flatten())
        .and_then(|element| element.get_attribute("href"));
    match href {
        Some(value) => set_base(&value),
        None => set_base("/"),
    }
}

/// Внутренний адрес для атрибута `href` с учётом текущей базы.
pub fn app_href(path: &str) -> String {
    with_base(&stored_base(), path)
}

/// Клиентский путь без текущей базы для сравнений и истории приложения.
pub fn route_path(pathname: &str) -> String {
    strip_base(&stored_base(), pathname)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_base_paths() {
        assert_eq!(normalize_base("/"), "/");
        assert_eq!(normalize_base(""), "/");
        assert_eq!(normalize_base("/anoir-tracker/"), "/anoir-tracker/");
        assert_eq!(normalize_base("/anoir-tracker"), "/anoir-tracker/");
        assert_eq!(
            normalize_base("https://91t4U8efio.github.io/anoir-tracker/"),
            "/anoir-tracker/"
        );
        assert_eq!(normalize_base("anoir-tracker"), "/anoir-tracker/");
    }

    #[test]
    fn with_base_keeps_root_paths_unchanged() {
        assert_eq!(with_base("/", "/films"), "/films");
        assert_eq!(with_base("/", "/"), "/");
        assert_eq!(with_base("/", "/p/night-city?x=1#h"), "/p/night-city?x=1#h");
    }

    #[test]
    fn with_base_prefixes_internal_paths() {
        let base = "/anoir-tracker/";
        assert_eq!(with_base(base, "/films"), "/anoir-tracker/films");
        assert_eq!(with_base(base, "/"), "/anoir-tracker/");
        assert_eq!(
            with_base(base, "/p/night-city?x=1#h"),
            "/anoir-tracker/p/night-city?x=1#h"
        );
        assert_eq!(
            with_base("/anoir-tracker", "/films"),
            "/anoir-tracker/films"
        );
        assert_eq!(with_base(base, "/?q=1"), "/anoir-tracker/?q=1");
        assert_eq!(
            with_base(base, "/anoir-tracker/films"),
            "/anoir-tracker/films"
        );
        assert!(!with_base(base, "/films").contains("//films"));
    }

    #[test]
    fn with_base_leaves_external_links_unchanged() {
        let base = "/anoir-tracker/";
        for link in [
            "https://example.ru/a",
            "http://example.ru/a",
            "mailto:hi@example.ru",
            "tel:+79990000000",
            "#anchor",
            "data:image/png;base64,AAA",
            "blob:https://example.ru/id",
            "//cdn.example.ru/a.js",
        ] {
            assert_eq!(with_base(base, link), link, "link {link}");
        }
        assert_eq!(with_base(base, "demo-posters/x.jpg"), "demo-posters/x.jpg");
    }

    #[test]
    fn strip_base_removes_only_matching_base() {
        let base = "/anoir-tracker/";
        assert_eq!(strip_base(base, "/anoir-tracker/films"), "/films");
        assert_eq!(strip_base(base, "/anoir-tracker/"), "/");
        assert_eq!(strip_base(base, "/anoir-tracker"), "/");
        assert_eq!(
            strip_base(base, "/anoir-tracker/club/anuar?x=1"),
            "/club/anuar?x=1"
        );
        assert_eq!(
            strip_base(base, "/anoir-tracker-other"),
            "/anoir-tracker-other"
        );
        assert_eq!(strip_base(base, "/films"), "/films");
        assert_eq!(strip_base("/", "/films"), "/films");
        assert_eq!(strip_base("/", "/"), "/");
    }

    #[test]
    fn app_href_and_route_path_use_current_base() {
        set_base("/anoir-tracker/");
        assert_eq!(app_href("/films"), "/anoir-tracker/films");
        assert_eq!(route_path("/anoir-tracker/films"), "/films");
        assert_eq!(router_base().as_deref(), Some("/anoir-tracker"));
        set_base("/");
        assert_eq!(app_href("/films"), "/films");
        assert_eq!(route_path("/films"), "/films");
        assert_eq!(router_base(), None);
    }
}
