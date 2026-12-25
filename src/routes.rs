//! Маршруты приложения: заголовок экрана и активная вкладка нижней панели.

/// Вкладка нижней панели.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Feed,
    Catalogue,
    Shelf,
}

/// Экран, найденный по пути.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Page {
    Shelf,
    Login,
    Demo,
    Catalogue,
    Film(String),
    Notes,
    NoteNew,
    NoteEdit(String),
    Watched,
    Watchlist,
    Playlists,
    PlaylistNew,
    PlaylistEdit(String),
    PlaylistPublic(String),
    Feed,
    Host(String),
    Club(String),
    Screening { slug: String, id: String },
    Profile,
    Settings,
    Subscribe,
    NotFound,
}

fn normalized_segments(path: &str) -> Vec<&str> {
    let path = path.split(['?', '#']).next().unwrap_or("");
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() {
        return Vec::new();
    }
    trimmed
        .trim_start_matches('/')
        .split('/')
        .filter(|s| !s.is_empty())
        .collect()
}

impl Page {
    /// Определяет экран по клиентскому пути.
    pub fn from_path(path: &str) -> Self {
        let seg = normalized_segments(path);
        match seg.as_slice() {
            [] => Page::Shelf,
            ["login"] => Page::Login,
            ["demo"] => Page::Demo,
            ["feed"] => Page::Feed,
            ["films"] => Page::Catalogue,
            ["films", id] => Page::Film((*id).to_string()),
            ["notes"] => Page::Notes,
            ["notes", "new"] => Page::NoteNew,
            ["notes", id, "edit"] => Page::NoteEdit((*id).to_string()),
            ["watched"] => Page::Watched,
            ["watchlist"] => Page::Watchlist,
            ["playlists"] => Page::Playlists,
            ["playlists", "new"] => Page::PlaylistNew,
            ["playlists", id, "edit"] => Page::PlaylistEdit((*id).to_string()),
            ["p", id] => Page::PlaylistPublic((*id).to_string()),
            ["u", slug] => Page::Host((*slug).to_string()),
            ["club", slug] => Page::Club((*slug).to_string()),
            ["club", slug, "screenings", id] => Page::Screening {
                slug: (*slug).to_string(),
                id: (*id).to_string(),
            },
            ["profile"] => Page::Profile,
            ["settings"] => Page::Settings,
            ["subscribe"] => Page::Subscribe,
            _ => Page::NotFound,
        }
    }

    /// Заголовок экрана для `.page-head h1`.
    pub fn title(&self) -> &'static str {
        match self {
            Page::Shelf => "Моя полка",
            Page::Login => "Вход",
            Page::Demo => "Демо",
            Page::Catalogue => "Картотека",
            Page::Film(_) => "Карточка фильма",
            Page::Notes => "Список заметок",
            Page::NoteNew => "Новая заметка",
            Page::NoteEdit(_) => "Редактирование заметки",
            Page::Watched => "Просмотренные",
            Page::Watchlist => "Хочу посмотреть",
            Page::Playlists => "Мои плейлисты",
            Page::PlaylistNew => "Новый плейлист",
            Page::PlaylistEdit(_) => "Редактор плейлиста",
            Page::PlaylistPublic(_) => "Страница плейлиста или подборки",
            Page::Feed => "Лента",
            Page::Host(_) => "Страница ведущего",
            Page::Club(_) => "Клуб",
            Page::Screening { .. } => "Показ",
            Page::Profile => "Профиль",
            Page::Settings => "Настройки",
            Page::Subscribe => "Подписка на клуб",
            Page::NotFound => "Страница не найдена",
        }
    }

    /// Активная вкладка нижней панели. `None` — ни одна вкладка не активна.
    pub fn tab(&self) -> Option<Tab> {
        match self {
            Page::Feed => Some(Tab::Feed),
            Page::Catalogue
            | Page::Film(_)
            | Page::PlaylistPublic(_)
            | Page::Host(_)
            | Page::Club(_)
            | Page::Screening { .. } => Some(Tab::Catalogue),
            Page::Shelf
            | Page::Notes
            | Page::NoteNew
            | Page::NoteEdit(_)
            | Page::Watched
            | Page::Watchlist
            | Page::Playlists
            | Page::PlaylistNew
            | Page::PlaylistEdit(_)
            | Page::Profile
            | Page::Settings => Some(Tab::Shelf),
            Page::Login | Page::Demo | Page::Subscribe | Page::NotFound => None,
        }
    }
}

/// Заголовок экрана по пути.
pub fn title_for_path(path: &str) -> &'static str {
    Page::from_path(path).title()
}

/// Активная вкладка по пути.
pub fn tab_for_path(path: &str) -> Option<Tab> {
    Page::from_path(path).tab()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_documented_routes_have_titles() {
        let cases = [
            ("/", "Моя полка"),
            ("/login", "Вход"),
            ("/demo", "Демо"),
            ("/films", "Картотека"),
            ("/films/drive", "Карточка фильма"),
            ("/notes", "Список заметок"),
            ("/notes/new", "Новая заметка"),
            ("/notes/n-1/edit", "Редактирование заметки"),
            ("/watched", "Просмотренные"),
            ("/watchlist", "Хочу посмотреть"),
            ("/playlists", "Мои плейлисты"),
            ("/playlists/new", "Новый плейлист"),
            ("/playlists/pl-1/edit", "Редактор плейлиста"),
            ("/p/pl-1", "Страница плейлиста или подборки"),
            ("/feed", "Лента"),
            ("/u/anuar", "Страница ведущего"),
            ("/club/anuar", "Клуб"),
            ("/club/anuar/screenings/s-1", "Показ"),
            ("/profile", "Профиль"),
            ("/settings", "Настройки"),
            ("/subscribe", "Подписка на клуб"),
        ];
        for (path, title) in cases {
            assert_eq!(title_for_path(path), title, "path {path}");
        }
    }

    #[test]
    fn routes_with_query_or_trailing_slash_still_match() {
        assert_eq!(Page::from_path("/notes/new?next=/"), Page::NoteNew);
        assert_eq!(Page::from_path("/films/"), Page::Catalogue);
        assert_eq!(Page::from_path("/feed/"), Page::Feed);
        assert_eq!(Page::from_path("/notes/new/"), Page::NoteNew);
        assert_eq!(
            Page::from_path("/notes/n-1/edit/"),
            Page::NoteEdit("n-1".into())
        );
    }

    #[test]
    fn unknown_route_is_not_found_without_tab() {
        let page = Page::from_path("/nope/here");
        assert_eq!(page, Page::NotFound);
        assert_eq!(page.tab(), None);
    }

    #[test]
    fn active_tab_matches_spec() {
        assert_eq!(tab_for_path("/feed"), Some(Tab::Feed));
        for path in [
            "/films",
            "/films/drive",
            "/p/collection-1",
            "/u/anuar",
            "/club/anuar",
            "/club/anuar/screenings/s-1",
        ] {
            assert_eq!(tab_for_path(path), Some(Tab::Catalogue), "path {path}");
        }
        for path in [
            "/",
            "/notes",
            "/notes/new",
            "/notes/n-1/edit",
            "/watched",
            "/watchlist",
            "/playlists",
            "/playlists/new",
            "/playlists/pl-1/edit",
            "/profile",
            "/settings",
        ] {
            assert_eq!(tab_for_path(path), Some(Tab::Shelf), "path {path}");
        }
        for path in ["/login", "/demo", "/subscribe", "/unknown"] {
            assert_eq!(tab_for_path(path), None, "path {path}");
        }
    }
}
