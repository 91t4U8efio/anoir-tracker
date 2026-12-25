//! Светлая и тёмная темы: выбор из адреса, сохранённого значения и по умолчанию.

/// Ключ выбранной темы в `localStorage`.
pub const STORAGE_KEY: &str = "anoir.theme";

/// Тема оформления.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    Light,
    Dark,
}

impl Theme {
    /// Значение для `localStorage` и параметра `theme`.
    pub fn as_str(self) -> &'static str {
        match self {
            Theme::Light => "light",
            Theme::Dark => "dark",
        }
    }

    /// Класс на `<body>`, как в макетах.
    pub fn as_class(self) -> &'static str {
        match self {
            Theme::Light => "theme-light",
            Theme::Dark => "theme-dark",
        }
    }

    /// Разбирает `light` или `dark` без учёта регистра и пробелов.
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "light" => Some(Theme::Light),
            "dark" => Some(Theme::Dark),
            _ => None,
        }
    }

    /// Противоположная тема.
    pub fn opposite(self) -> Self {
        match self {
            Theme::Light => Theme::Dark,
            Theme::Dark => Theme::Light,
        }
    }
}

/// Достаёт `theme` из строки запроса (`?theme=dark`, `?a=1&theme=light`).
pub fn parse_query_theme(search: &str) -> Option<Theme> {
    let query = search.trim_start_matches('?');
    for pair in query.split('&') {
        if let Some((key, value)) = pair.split_once('=') {
            if key == "theme" {
                return Theme::parse(value);
            }
        }
    }
    None
}

/// Выбирает тему: параметр адреса главнее сохранённого выбора, по умолчанию светлая.
pub fn resolve_theme(search: &str, stored: Option<&str>) -> Theme {
    parse_query_theme(search)
        .or_else(|| stored.and_then(Theme::parse))
        .unwrap_or(Theme::Light)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_light() {
        assert_eq!(resolve_theme("", None), Theme::Light);
        assert_eq!(resolve_theme("?foo=1", Some("bogus")), Theme::Light);
    }

    #[test]
    fn query_wins_over_stored_and_supports_both_themes() {
        assert_eq!(resolve_theme("?theme=dark", Some("light")), Theme::Dark);
        assert_eq!(resolve_theme("?theme=light", Some("dark")), Theme::Light);
        assert_eq!(resolve_theme("?a=1&theme=dark&b=2", None), Theme::Dark);
    }

    #[test]
    fn stored_value_is_used_without_query() {
        assert_eq!(resolve_theme("", Some("dark")), Theme::Dark);
        assert_eq!(resolve_theme("?theme=", Some("dark")), Theme::Dark);
    }

    #[test]
    fn invalid_query_falls_back_to_stored() {
        assert_eq!(resolve_theme("?theme=blue", Some("dark")), Theme::Dark);
    }

    #[test]
    fn theme_classes_match_mockups() {
        assert_eq!(Theme::Light.as_class(), "theme-light");
        assert_eq!(Theme::Dark.as_class(), "theme-dark");
        assert_eq!(Theme::Light.opposite(), Theme::Dark);
        assert_eq!(Theme::Dark.opposite(), Theme::Light);
    }
}

mod browser {
    use super::{Theme, STORAGE_KEY};

    fn local_storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok().flatten()
    }

    /// Сохранённая тема из `localStorage`.
    pub fn stored_theme() -> Option<Theme> {
        local_storage()?
            .get_item(STORAGE_KEY)
            .ok()
            .flatten()
            .and_then(|value| Theme::parse(&value))
    }

    /// Запоминает выбор темы в `localStorage`.
    pub fn store_theme(theme: Theme) {
        if let Some(storage) = local_storage() {
            let _ = storage.set_item(STORAGE_KEY, theme.as_str());
        }
    }

    /// Ставит класс темы на `<body>`.
    pub fn apply_theme(theme: Theme) {
        let Some(body) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.body())
        else {
            return;
        };
        let classes = body.class_list();
        let _ = classes.remove_1("theme-light");
        let _ = classes.remove_1("theme-dark");
        let _ = classes.add_1(theme.as_class());
    }

    /// Переключает тему и сохраняет выбор.
    pub fn toggle_theme(current: Theme) -> Theme {
        let next = current.opposite();
        store_theme(next);
        apply_theme(next);
        next
    }
}

pub use browser::{apply_theme, store_theme, stored_theme, toggle_theme};
