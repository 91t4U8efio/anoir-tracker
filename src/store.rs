//! Хранилище демо-состояния `DemoStore` на сигналах Leptos.

use std::sync::Arc;

use leptos::prelude::{Get, GetUntracked, ReadSignal, RwSignal, Set, Update};

use crate::demo::{
    Club, DemoData, Film, FilmNote, Influencer, PersistedState, Playlist, PlaylistItem, Post,
    PostVote, Question, QuestionVote, SessionRole, User,
};
use crate::demo_data::initial_data;

/// Версия формата сохранённого состояния.
pub const STATE_VERSION: u32 = 1;

/// Ключ демо-состояния в `localStorage`. Ключ темы `anoir.theme` не затрагивается.
pub const STORAGE_KEY: &str = "anoir.demo.v1";

/// Начальное состояние: роль `paid` и начальные данные.
pub fn initial_state() -> PersistedState {
    PersistedState {
        version: STATE_VERSION,
        role: SessionRole::Paid,
        data: initial_data(),
    }
}

/// Проверяет и разбирает сохранённое состояние. Неизвестная версия и повреждённый JSON
/// возвращают `None`.
pub fn parse_state(raw: &str) -> Option<PersistedState> {
    let state: PersistedState = serde_json::from_str(raw).ok()?;
    (state.version == STATE_VERSION).then_some(state)
}

/// Сериализует состояние для `localStorage`.
pub fn serialize_state(state: &PersistedState) -> String {
    serde_json::to_string(state).expect("demo state is always serializable")
}

/// Проверяет `next`: только локальный путь, начинается с одного `/` и не с `//`.
/// Управляющие ASCII-символы и обратный слэш отклоняются.
pub fn is_valid_next(next: &str) -> bool {
    let Some(rest) = next.strip_prefix('/') else {
        return false;
    };
    !rest.starts_with('/') && !next.chars().any(|c| c.is_ascii_control() || c == '\\')
}

/// Возвращает безопасный `next` или `None`, если путь отклонён.
pub fn validate_next(next: &str) -> Option<String> {
    is_valid_next(next).then(|| next.to_string())
}

/// Хранилище браузера или тестовый бэкенд.
pub trait StorageBackend: Send + Sync {
    fn get(&self, key: &str) -> Option<String>;
    fn set(&self, key: &str, value: &str);
}

/// `localStorage` браузера. Вне WASM ничего не хранит.
#[derive(Debug, Clone, Copy, Default)]
pub struct BrowserStorage;

impl StorageBackend for BrowserStorage {
    #[cfg(target_arch = "wasm32")]
    fn get(&self, key: &str) -> Option<String> {
        web_sys::window()?
            .local_storage()
            .ok()
            .flatten()?
            .get_item(key)
            .ok()
            .flatten()
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn get(&self, _key: &str) -> Option<String> {
        None
    }

    #[cfg(target_arch = "wasm32")]
    fn set(&self, key: &str, value: &str) {
        if let Some(storage) =
            web_sys::window().and_then(|window| window.local_storage().ok().flatten())
        {
            let _ = storage.set_item(key, value);
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn set(&self, _key: &str, _value: &str) {}
}

/// Отслеживаемые текущим пользователем объекты.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Follows {
    pub playlist_ids: Vec<String>,
    pub club_ids: Vec<String>,
    pub influencer_ids: Vec<String>,
    pub playlists: Vec<Playlist>,
    pub clubs: Vec<Club>,
    pub influencers: Vec<Influencer>,
}

/// Демо-хранилище: состояние в сигнале Leptos и сохранение в `localStorage`.
#[derive(Clone)]
pub struct DemoStore {
    state: RwSignal<PersistedState>,
    storage: Arc<dyn StorageBackend>,
}

impl Default for DemoStore {
    fn default() -> Self {
        Self::new()
    }
}

impl DemoStore {
    /// Создаёт хранилище с браузерным `localStorage`.
    pub fn new() -> Self {
        Self::with_storage(Arc::new(BrowserStorage))
    }

    /// Создаёт хранилище с произвольным бэкендом (используется в тестах).
    pub fn with_storage(storage: Arc<dyn StorageBackend>) -> Self {
        let loaded = storage
            .get(STORAGE_KEY)
            .as_deref()
            .and_then(parse_state)
            .unwrap_or_else(initial_state);
        let state = RwSignal::new(loaded);
        Self { state, storage }
    }

    /// Реактивный снимок состояния для чтения в компонентах.
    pub fn signal(&self) -> ReadSignal<PersistedState> {
        self.state.read_only()
    }

    /// Текущее состояние целиком.
    pub fn snapshot(&self) -> PersistedState {
        self.state.get()
    }

    /// Текущие данные без роли и версии.
    pub fn data(&self) -> DemoData {
        self.state.get().data
    }

    /// Текущая роль сессии.
    pub fn role(&self) -> SessionRole {
        self.state.get().role
    }

    /// Переключает роль и сохраняет состояние.
    pub fn set_role(&self, role: SessionRole) {
        self.state.update(|state| {
            state.role = role;
            if let Some(maria) = state.data.users.iter_mut().find(|user| user.id == "maria") {
                if let Some(subscription) = &mut maria.subscription {
                    match role {
                        SessionRole::Free => subscription.active = false,
                        SessionRole::Paid => subscription.active = true,
                        SessionRole::Guest | SessionRole::Host => {}
                    }
                }
            }
        });
        self.save();
    }

    /// Изменяет данные и сохраняет состояние.
    pub fn update_data(&self, f: impl FnOnce(&mut DemoData)) {
        self.state.update(|state| f(&mut state.data));
        self.save();
    }

    /// Сбрасывает состояние к начальным данным и роли `paid`.
    pub fn reset(&self) {
        self.state.set(initial_state());
        self.save();
    }

    fn save(&self) {
        let raw = serialize_state(&self.state.get_untracked());
        self.storage.set(STORAGE_KEY, &raw);
    }

    /// Идентификатор текущего пользователя или `None` для гостя.
    pub fn current_user_id(&self) -> Option<&'static str> {
        self.role().user_id()
    }

    /// Текущий пользователь с учётом роли. У бесплатного подписка неактивна.
    pub fn current_user(&self) -> Option<User> {
        let state = self.state.get();
        let user_id = state.role.user_id()?;
        let mut user = state
            .data
            .users
            .iter()
            .find(|user| user.id == user_id)?
            .clone();
        if state.role == SessionRole::Free {
            if let Some(subscription) = &mut user.subscription {
                subscription.active = false;
            }
        }
        Some(user)
    }

    /// Есть ли у текущей роли платные права.
    pub fn is_paid(&self) -> bool {
        self.role().is_paid()
    }

    /// Все фильмы.
    pub fn films(&self) -> Vec<Film> {
        self.state.get().data.films
    }

    /// Фильм по идентификатору.
    pub fn film(&self, id: &str) -> Option<Film> {
        self.state
            .get()
            .data
            .films
            .into_iter()
            .find(|film| film.id == id)
    }

    /// Заметки текущего пользователя без мягко удалённых, сначала новые.
    pub fn notes(&self) -> Vec<FilmNote> {
        let state = self.state.get();
        let Some(user_id) = state.role.user_id() else {
            return Vec::new();
        };
        let mut notes: Vec<FilmNote> = state
            .data
            .film_notes
            .into_iter()
            .filter(|note| note.user_id == user_id && note.deleted_at.is_none())
            .collect();
        notes.sort_by(|a, b| {
            b.watched_on
                .cmp(&a.watched_on)
                .then_with(|| b.created_at.cmp(&a.created_at))
        });
        notes
    }

    /// «Хочу посмотреть» текущего пользователя в порядке добавления.
    pub fn watchlist(&self) -> Vec<Film> {
        let state = self.state.get();
        let Some(user_id) = state.role.user_id() else {
            return Vec::new();
        };
        let mut items: Vec<_> = state
            .data
            .watchlist_items
            .iter()
            .filter(|item| item.user_id == user_id)
            .collect();
        items.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        items
            .into_iter()
            .filter_map(|item| {
                state
                    .data
                    .films
                    .iter()
                    .find(|film| film.id == item.film_id)
                    .cloned()
            })
            .collect()
    }

    /// «Просмотренные»: объединение заметок, личных отметок и отметок показа без дублей.
    pub fn watched(&self) -> Vec<Film> {
        let state = self.state.get();
        let Some(user_id) = state.role.user_id() else {
            return Vec::new();
        };
        let mut sources: Vec<(String, String)> = Vec::new();

        for note in &state.data.film_notes {
            if note.user_id == user_id && note.deleted_at.is_none() {
                sources.push((
                    note.film_id.clone(),
                    format!("{}T12:00:00Z", note.watched_on),
                ));
            }
        }
        for watch in &state.data.film_watches {
            if watch.user_id == user_id {
                sources.push((watch.film_id.clone(), watch.watched_at.clone()));
            }
        }
        for watch in &state.data.club_watches {
            if watch.user_id != user_id {
                continue;
            }
            if let Some(screening) = state
                .data
                .club_screenings
                .iter()
                .find(|screening| screening.id == watch.screening_id)
            {
                sources.push((screening.film_id.clone(), watch.watched_at.clone()));
            }
        }

        sources.sort_by(|a, b| b.1.cmp(&a.1));

        let mut seen = Vec::new();
        let mut films = Vec::new();
        for (film_id, _) in sources {
            if seen.contains(&film_id) {
                continue;
            }
            if let Some(film) = state.data.films.iter().find(|film| film.id == film_id) {
                seen.push(film_id);
                films.push(film.clone());
            }
        }
        films
    }

    /// Свои пользовательские плейлисты текущего пользователя.
    pub fn own_playlists(&self) -> Vec<Playlist> {
        let state = self.state.get();
        let Some(user_id) = state.role.user_id() else {
            return Vec::new();
        };
        state
            .data
            .playlists
            .into_iter()
            .filter(|playlist| {
                playlist.kind == crate::demo::PlaylistKind::User && playlist.owner_id == user_id
            })
            .collect()
    }

    /// Подборки ведущих.
    pub fn collections(&self) -> Vec<Playlist> {
        self.state
            .get()
            .data
            .playlists
            .into_iter()
            .filter(|playlist| playlist.kind == crate::demo::PlaylistKind::Curated)
            .collect()
    }

    /// Элементы плейлиста по порядку.
    pub fn playlist_items(&self, playlist_id: &str) -> Vec<PlaylistItem> {
        let mut items: Vec<PlaylistItem> = self
            .state
            .get()
            .data
            .playlist_items
            .into_iter()
            .filter(|item| item.playlist_id == playlist_id)
            .collect();
        items.sort_by_key(|item| item.position);
        items
    }

    /// Отслеживания текущего пользователя: плейлисты, подборки, клубы и ведущие.
    pub fn follows(&self) -> Follows {
        let state = self.state.get();
        let Some(user_id) = state.role.user_id() else {
            return Follows::default();
        };
        let playlist_ids: Vec<String> = state
            .data
            .playlist_follows
            .iter()
            .filter(|follow| follow.user_id == user_id)
            .map(|follow| follow.playlist_id.clone())
            .collect();
        let club_ids: Vec<String> = state
            .data
            .club_follows
            .iter()
            .filter(|follow| follow.user_id == user_id)
            .map(|follow| follow.club_id.clone())
            .collect();
        let influencer_ids: Vec<String> = state
            .data
            .influencer_follows
            .iter()
            .filter(|follow| follow.user_id == user_id)
            .map(|follow| follow.influencer_id.clone())
            .collect();

        let playlists = playlist_ids
            .iter()
            .filter_map(|id| {
                state
                    .data
                    .playlists
                    .iter()
                    .find(|playlist| &playlist.id == id)
                    .cloned()
            })
            .collect();
        let clubs = club_ids
            .iter()
            .filter_map(|id| state.data.clubs.iter().find(|club| &club.id == id).cloned())
            .collect();
        let influencers = influencer_ids
            .iter()
            .filter_map(|id| {
                state
                    .data
                    .influencers
                    .iter()
                    .find(|influencer| &influencer.id == id)
                    .cloned()
            })
            .collect();

        Follows {
            playlist_ids,
            club_ids,
            influencer_ids,
            playlists,
            clubs,
            influencers,
        }
    }

    /// Новые фильмы отслеживаемой подборки или плейлиста: добавленные после `last_seen_at`.
    pub fn new_film_ids(&self, playlist_id: &str) -> Vec<String> {
        let state = self.state.get();
        let Some(user_id) = state.role.user_id() else {
            return Vec::new();
        };
        let Some(follow) = state
            .data
            .playlist_follows
            .iter()
            .find(|follow| follow.user_id == user_id && follow.playlist_id == playlist_id)
        else {
            return Vec::new();
        };
        let mut items: Vec<&PlaylistItem> = state
            .data
            .playlist_items
            .iter()
            .filter(|item| item.playlist_id == playlist_id)
            .collect();
        items.sort_by_key(|item| item.position);
        items
            .into_iter()
            .filter(|item| item.added_at.as_str() > follow.last_seen_at.as_str())
            .map(|item| item.film_id.clone())
            .collect()
    }

    /// Новые фильмы отслеживаемой подборки или плейлиста как объекты.
    pub fn new_films(&self, playlist_id: &str) -> Vec<Film> {
        let state = self.state.get();
        self.new_film_ids(playlist_id)
            .into_iter()
            .filter_map(|film_id| {
                state
                    .data
                    .films
                    .iter()
                    .find(|film| film.id == film_id)
                    .cloned()
            })
            .collect()
    }

    /// Голоса текущего пользователя за посты.
    pub fn post_votes(&self) -> Vec<PostVote> {
        let state = self.state.get();
        let Some(user_id) = state.role.user_id() else {
            return Vec::new();
        };
        state
            .data
            .post_votes
            .into_iter()
            .filter(|vote| vote.user_id == user_id)
            .collect()
    }

    /// Голоса текущего пользователя за вопросы.
    pub fn question_votes(&self) -> Vec<QuestionVote> {
        let state = self.state.get();
        let Some(user_id) = state.role.user_id() else {
            return Vec::new();
        };
        state
            .data
            .question_votes
            .into_iter()
            .filter(|vote| vote.user_id == user_id)
            .collect()
    }

    /// Все видимые посты показа.
    pub fn visible_posts(&self, screening_id: &str) -> Vec<Post> {
        self.state
            .get()
            .data
            .posts
            .into_iter()
            .filter(|post| post.screening_id == screening_id && post.deleted_at.is_none())
            .collect()
    }

    /// Заметка текущего пользователя к фильму без мягко удалённых.
    pub fn note_for_film(&self, film_id: &str) -> Option<FilmNote> {
        let state = self.state.get();
        let user_id = state.role.user_id()?;
        crate::film::find_note(&state.data, user_id, film_id).cloned()
    }

    /// Опубликованные отзывы фильма любых авторов в порядке данных.
    pub fn film_reviews(&self, film_id: &str) -> Vec<FilmNote> {
        crate::film::published_reviews(&self.state.get().data, film_id)
    }

    /// Ставит оценку фильму текущего пользователя.
    pub fn rate_film(&self, film_id: &str, rating: f32) {
        let Some(user_id) = self.current_user_id() else {
            return;
        };
        self.update_data(|data| {
            crate::film::set_rating(data, user_id, film_id, Some(rating));
        });
    }

    /// Снимает оценку фильма у текущего пользователя.
    pub fn clear_film_rating(&self, film_id: &str) {
        let Some(user_id) = self.current_user_id() else {
            return;
        };
        self.update_data(|data| {
            crate::film::set_rating(data, user_id, film_id, None);
        });
    }

    /// Отмечен ли фильм просмотренным текущим пользователем.
    pub fn is_watched(&self, film_id: &str) -> bool {
        let state = self.state.get();
        let Some(user_id) = state.role.user_id() else {
            return false;
        };
        crate::film::is_watched(&state.data, user_id, film_id)
    }

    /// Есть ли фильм в «Хочу посмотреть» текущего пользователя.
    pub fn is_in_watchlist(&self, film_id: &str) -> bool {
        let state = self.state.get();
        let Some(user_id) = state.role.user_id() else {
            return false;
        };
        crate::film::is_in_watchlist(&state.data, user_id, film_id)
    }

    /// Переключает отметку «Посмотрел» на карточке фильма.
    pub fn toggle_watched(&self, film_id: &str) {
        let Some(user_id) = self.current_user_id() else {
            return;
        };
        self.update_data(|data| {
            crate::film::toggle_watched(data, user_id, film_id);
        });
    }

    /// Переключает фильм в «Хочу посмотреть».
    pub fn toggle_watchlist(&self, film_id: &str) {
        let Some(user_id) = self.current_user_id() else {
            return;
        };
        self.update_data(|data| {
            crate::film::toggle_watchlist(data, user_id, film_id);
        });
    }

    /// Добавляет фильм в конец своего плейлиста. `true` — фильм добавлен.
    pub fn add_film_to_playlist(&self, playlist_id: &str, film_id: &str) -> bool {
        let Some(user_id) = self.current_user_id() else {
            return false;
        };
        let mut added = false;
        self.update_data(|data| {
            added = crate::film::add_film_to_playlist(data, user_id, playlist_id, film_id)
                == crate::film::PlaylistAdd::Added;
        });
        added
    }

    /// Достигнут ли лимит бесплатного на создание плейлистов.
    pub fn playlist_limit_reached(&self) -> bool {
        crate::film::playlist_limit_reached(self.role(), self.own_playlists().len())
    }

    /// Все видимые вопросы показа.
    pub fn visible_questions(&self, screening_id: &str) -> Vec<Question> {
        let mut questions: Vec<Question> = self
            .state
            .get()
            .data
            .questions
            .into_iter()
            .filter(|question| {
                question.screening_id == screening_id && question.deleted_at.is_none()
            })
            .collect();
        questions.sort_by(|a, b| {
            b.votes_count
                .cmp(&a.votes_count)
                .then_with(|| b.created_at.cmp(&a.created_at))
        });
        questions
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::collections::HashMap;
    use std::sync::Mutex;

    use leptos::prelude::untrack;

    use super::*;
    use crate::demo::demo_datetime;
    use crate::demo::{
        ClubMaterial, ClubScreening, MaterialKind, NotificationSettings, PlaylistKind,
        ScreeningStatus, UserRole, Visibility, DEMO_NOW,
    };

    #[derive(Default)]
    pub(crate) struct MemoryStorage {
        values: Mutex<HashMap<String, String>>,
    }

    impl StorageBackend for MemoryStorage {
        fn get(&self, key: &str) -> Option<String> {
            self.values.lock().unwrap().get(key).cloned()
        }

        fn set(&self, key: &str, value: &str) {
            self.values
                .lock()
                .unwrap()
                .insert(key.to_string(), value.to_string());
        }
    }

    fn store() -> DemoStore {
        DemoStore::with_storage(Arc::new(MemoryStorage::default()))
    }

    #[test]
    fn initial_data_matches_mockups_and_counters() {
        untrack(|| {
            let store = store();
            let state = store.snapshot();
            assert_eq!(state.version, STATE_VERSION);
            assert_eq!(state.role, SessionRole::Paid);
            let data = &state.data;

            // Фильмы и пользователи.
            let film_ids: Vec<&str> = data.films.iter().map(|film| film.id.as_str()).collect();
            assert_eq!(
                film_ids,
                [
                    "seven",
                    "sunrise",
                    "sunset",
                    "before-midnight",
                    "after-midnight",
                    "death",
                    "collateral",
                    "drive",
                    "zodiac"
                ]
            );
            assert_eq!(data.users.len(), 7);
            let maria = data.users.iter().find(|user| user.id == "maria").unwrap();
            assert_eq!(maria.username, "maria_k");
            assert_eq!(maria.email.as_deref(), Some("maria@example.ru"));
            assert_eq!(maria.display_name, "Мария К.");
            assert_eq!(
                maria.bio,
                "Смотрю медленно, записываю мысли. Люблю тихое кино и разговоры после."
            );
            assert_eq!(
                maria.notification_settings,
                NotificationSettings {
                    new_film: true,
                    deadline: true,
                    material: false,
                    subscription_ending: true,
                }
            );
            let subscription = maria.subscription.as_ref().unwrap();
            assert!(subscription.active);
            assert_eq!(subscription.until, "2027-01-14");
            let anuar = data.users.iter().find(|user| user.id == "anuar").unwrap();
            assert_eq!(anuar.role, UserRole::Host);
            let influencer = data
                .influencers
                .iter()
                .find(|influencer| influencer.user_id == "anuar")
                .unwrap();
            assert_eq!(influencer.slug, "anuar");
            assert_eq!(influencer.code, "ANUAR");

            // Заметки, просмотренные, хочу посмотреть.
            assert_eq!(store.notes().len(), 4);
            assert!(store.notes().iter().any(|note| note.is_published));
            assert_eq!(store.watchlist().len(), 4);
            assert_eq!(store.watched().len(), 5);
            let watched_ids = store.watched();
            let watched: Vec<&str> = watched_ids.iter().map(|f| f.id.as_str()).collect();
            assert_eq!(
                watched,
                ["sunrise", "after-midnight", "drive", "seven", "sunset"]
            );
            let watchlist_films = store.watchlist();
            let watchlist_ids: Vec<&str> = watchlist_films.iter().map(|f| f.id.as_str()).collect();
            assert_eq!(
                watchlist_ids,
                ["before-midnight", "death", "zodiac", "collateral"]
            );
            for id in &watchlist_ids {
                assert!(!watched.contains(id), "списки пересекаются по {id}");
            }
            assert!(store
                .notes()
                .iter()
                .any(|note| note.film_id == "after-midnight"));
            assert_eq!(
                data.club_watches
                    .iter()
                    .filter(|watch| watch.user_id == "maria" && watch.screening_id == "active")
                    .count(),
                1
            );

            // Плейлисты и подборки.
            assert_eq!(store.own_playlists().len(), 3);
            let own_playlists = store.own_playlists();
            assert_eq!(
                own_playlists
                    .iter()
                    .map(|p| p.id.as_str())
                    .collect::<Vec<_>>(),
                ["vechernee-kino", "poezdka-za-gorod", "nochnye-goroda"]
            );
            assert_eq!(store.collections().len(), 2);
            assert_eq!(store.playlist_items("vechernee-kino").len(), 3);
            assert_eq!(store.playlist_items("poezdka-za-gorod").len(), 4);
            assert_eq!(store.playlist_items("nochnye-goroda").len(), 4);
            assert_eq!(store.playlist_items("doroga-domoy").len(), 4);
            assert_eq!(store.playlist_items("night-city").len(), 4);
            assert_eq!(store.playlist_items("quiet-endings").len(), 4);
            let doroga = data
                .playlists
                .iter()
                .find(|p| p.id == "doroga-domoy")
                .unwrap();
            assert_eq!(doroga.owner_id, "pavel");
            assert_eq!(doroga.visibility, Visibility::Public);
            assert_eq!(doroga.followers_count, 15);
            assert_eq!(
                data.playlists
                    .iter()
                    .find(|p| p.id == "night-city")
                    .unwrap()
                    .followers_count,
                26
            );
            assert_eq!(
                data.playlists
                    .iter()
                    .find(|p| p.id == "quiet-endings")
                    .unwrap()
                    .followers_count,
                18
            );
            assert_eq!(
                data.playlists
                    .iter()
                    .find(|p| p.id == "vechernee-kino")
                    .unwrap()
                    .visibility,
                Visibility::Private
            );
            assert_eq!(
                data.playlists
                    .iter()
                    .find(|p| p.id == "poezdka-za-gorod")
                    .unwrap()
                    .visibility,
                Visibility::Private
            );
            assert_eq!(
                data.playlists
                    .iter()
                    .find(|p| p.id == "nochnye-goroda")
                    .unwrap()
                    .visibility,
                Visibility::Public
            );
            for curated in store.collections() {
                assert_eq!(curated.kind, PlaylistKind::Curated);
                assert_eq!(curated.visibility, Visibility::Public);
                assert!(curated.canvas.is_some());
                for item in store.playlist_items(&curated.id) {
                    assert!(!item.note.is_empty());
                    assert!(!item.recommendation.is_empty());
                }
            }
            for playlist in store.own_playlists() {
                assert_eq!(playlist.kind, PlaylistKind::User);
                assert!(playlist.canvas.is_none());
                for item in store.playlist_items(&playlist.id) {
                    assert!(item.note.is_empty());
                    assert!(item.recommendation.is_empty());
                }
            }

            // Отслеживания и новые фильмы.
            let follows = store.follows();
            assert_eq!(
                follows.playlist_ids,
                ["doroga-domoy", "night-city", "quiet-endings"]
            );
            assert_eq!(follows.club_ids, ["anuar"]);
            assert_eq!(follows.influencer_ids, ["anuar"]);
            assert_eq!(follows.playlists.len(), 3);
            assert_eq!(follows.clubs.len(), 1);
            assert_eq!(follows.influencers.len(), 1);
            assert_eq!(store.new_film_ids("night-city"), ["collateral", "zodiac"]);
            assert_eq!(store.new_film_ids("doroga-domoy"), ["drive"]);
            assert!(store.new_film_ids("quiet-endings").is_empty());

            // Клуб, показы, материалы.
            assert_eq!(data.clubs.len(), 1);
            let club = &data.clubs[0];
            assert_eq!(club.id, "anuar");
            assert_eq!(club.title, "Клуб Ануара");
            assert_eq!(club.host_id, "anuar");
            let active: Vec<&ClubScreening> = data
                .club_screenings
                .iter()
                .filter(|s| s.status == ScreeningStatus::Active)
                .collect();
            assert_eq!(active.len(), 1);
            assert_eq!(active[0].id, "active");
            assert_eq!(active[0].film_id, "after-midnight");
            assert_eq!(active[0].watchers_count, 128);
            assert_eq!(active[0].deadline_at, demo_datetime(14, "09:00:00"));
            let archive_ids: Vec<&str> = data
                .club_screenings
                .iter()
                .filter(|s| s.status == ScreeningStatus::Archive)
                .map(|s| s.id.as_str())
                .collect();
            assert_eq!(archive_ids, ["seven", "drive", "zodiac"]);
            let main_materials: Vec<&ClubMaterial> = data
                .club_materials
                .iter()
                .filter(|m| m.screening_id == "active" && m.is_main)
                .collect();
            assert_eq!(main_materials.len(), 1);
            assert_eq!(main_materials[0].kind, MaterialKind::Stream);
            assert_eq!(main_materials[0].title, "Финальное обсуждение на Twitch");
            let feed_materials: Vec<&ClubMaterial> = data
                .club_materials
                .iter()
                .filter(|m| m.screening_id == "active" && !m.is_main)
                .collect();
            assert_eq!(feed_materials.len(), 5);
            assert_eq!(feed_materials.iter().filter(|m| m.is_pinned).count(), 3);

            // Посты, вопросы, голоса.
            let visible_posts = store.visible_posts("active");
            assert_eq!(visible_posts.len(), 12);
            assert_eq!(data.posts.len(), 13);
            let deleted: Vec<&Post> = data
                .posts
                .iter()
                .filter(|post| post.deleted_at.is_some())
                .collect();
            assert_eq!(deleted.len(), 1);
            assert_eq!(deleted[0].parent_id.as_deref(), Some("post-igor-root"));
            assert_eq!(deleted[0].deleted_by_id.as_deref(), Some("anuar"));
            let visible_questions = store.visible_questions("active");
            assert_eq!(visible_questions.len(), 4);
            assert_eq!(
                visible_questions
                    .iter()
                    .map(|q| q.votes_count)
                    .collect::<Vec<_>>(),
                [9, 7, 5, 3]
            );
            let maria_post_votes = store.post_votes();
            assert_eq!(maria_post_votes.len(), 2);
            assert_eq!(store.question_votes().len(), 1);
            assert_eq!(store.question_votes()[0].question_id, "question-bridge");
        });
    }

    #[test]
    fn watched_unions_sources_without_duplicates() {
        untrack(|| {
            let store = store();
            let before = store.watched();
            assert_eq!(before.len(), 5);
            assert_eq!(
                before
                    .iter()
                    .filter(|film| film.id == "after-midnight")
                    .count(),
                1
            );

            // Дубль личной отметки не добавляет фильм второй раз.
            store.update_data(|data| {
                data.film_watches.push(crate::demo::FilmWatch {
                    user_id: "maria".to_string(),
                    film_id: "after-midnight".to_string(),
                    watched_at: demo_datetime(-1, "09:00:00"),
                });
            });
            assert_eq!(store.watched().len(), 5);

            // Убираем заметку: фильм остаётся из-за отметки показа.
            store.update_data(|data| {
                data.film_notes
                    .retain(|note| note.id != "note-after-midnight");
            });
            let ids: Vec<String> = store.watched().into_iter().map(|f| f.id).collect();
            assert!(ids.contains(&"after-midnight".to_string()));
            assert_eq!(ids.len(), 5);

            // Убираем все источники: фильм исчезает.
            store.update_data(|data| {
                data.club_watches
                    .retain(|watch| watch.screening_id != "active");
                data.film_watches
                    .retain(|watch| watch.film_id != "after-midnight");
            });
            let ids: Vec<String> = store.watched().into_iter().map(|f| f.id).collect();
            assert!(!ids.contains(&"after-midnight".to_string()));
            assert_eq!(ids.len(), 4);

            // Добавляем фильм из «Хочу посмотреть» через заметку.
            store.update_data(|data| {
                data.film_notes.push(FilmNote {
                    id: "note-zodiac".to_string(),
                    user_id: "maria".to_string(),
                    film_id: "zodiac".to_string(),
                    watched_on: crate::demo::demo_date(0),
                    rating: Some(4.0),
                    is_rewatch: false,
                    is_liked: false,
                    text: String::new(),
                    is_published: false,
                    created_at: DEMO_NOW.to_string(),
                    updated_at: DEMO_NOW.to_string(),
                    deleted_at: None,
                });
            });
            let ids: Vec<String> = store.watched().into_iter().map(|f| f.id).collect();
            assert_eq!(ids[0], "zodiac");
            assert_eq!(ids.len(), 5);
        });
    }

    #[test]
    fn load_save_and_reset_state() {
        untrack(|| {
            let storage = Arc::new(MemoryStorage::default());
            let store = DemoStore::with_storage(storage.clone());
            assert_eq!(store.role(), SessionRole::Paid);

            store.set_role(SessionRole::Host);
            let saved = storage.get(STORAGE_KEY).expect("состояние сохранено");
            assert!(saved.contains("\"host\""));
            assert!(storage.get("anoir.theme").is_none());
            assert_eq!(STORAGE_KEY, "anoir.demo.v1");

            let reloaded = DemoStore::with_storage(storage.clone());
            assert_eq!(reloaded.role(), SessionRole::Host);
            assert_eq!(
                reloaded.current_user().unwrap().display_name,
                "Ануар Тлегенов"
            );

            reloaded.set_role(SessionRole::Paid);
            reloaded.update_data(|data| {
                data.users
                    .iter_mut()
                    .find(|user| user.id == "maria")
                    .unwrap()
                    .bio = "Новое описание".to_string();
            });
            let reloaded_again = DemoStore::with_storage(storage.clone());
            assert_eq!(reloaded_again.current_user().unwrap().bio, "Новое описание");

            reloaded_again.reset();
            let after_reset = DemoStore::with_storage(storage);
            assert_eq!(after_reset.role(), SessionRole::Paid);
            assert_eq!(after_reset.snapshot(), initial_state());
        });
    }

    #[test]
    fn corrupt_storage_falls_back_to_initial_state() {
        untrack(|| {
            let mut cases: Vec<String> = vec![
                "не json".to_string(),
                "{".to_string(),
                "null".to_string(),
                "[]".to_string(),
                r#"{"version":1,"role":"paid"}"#.to_string(),
                r#"{"version":1,"role":"unknown","data":{}}"#.to_string(),
                r#"{"version":1,"role":"paid","data":"oops"}"#.to_string(),
                r#"{"version":1,"role":"paid","data":{"users":"oops"}}"#.to_string(),
            ];
            let mut unknown_version = serde_json::to_value(initial_state()).unwrap();
            unknown_version["version"] = serde_json::json!(999);
            cases.push(unknown_version.to_string());
            let mut missing_data = serde_json::to_value(initial_state()).unwrap();
            missing_data.as_object_mut().unwrap().remove("data");
            cases.push(missing_data.to_string());
            let mut wrong_field = serde_json::to_value(initial_state()).unwrap();
            wrong_field["data"]["films"][0]["year"] = serde_json::json!("not a year");
            cases.push(wrong_field.to_string());

            for raw in cases {
                let storage = Arc::new(MemoryStorage::default());
                storage.set(STORAGE_KEY, &raw);
                let store = DemoStore::with_storage(storage);
                assert_eq!(store.role(), SessionRole::Paid, "raw: {raw}");
                assert_eq!(store.films().len(), 9, "raw: {raw}");
                assert_eq!(store.notes().len(), 4, "raw: {raw}");
                assert_eq!(store.watched().len(), 5, "raw: {raw}");
            }
        });
    }

    #[test]
    fn role_switching_and_persistence() {
        untrack(|| {
            let storage = Arc::new(MemoryStorage::default());
            let store = DemoStore::with_storage(storage.clone());

            store.set_role(SessionRole::Guest);
            assert!(store.current_user().is_none());
            assert!(store.notes().is_empty());
            assert!(store.watchlist().is_empty());
            assert!(store.watched().is_empty());
            assert!(store.own_playlists().is_empty());
            assert!(!store.is_paid());

            store.set_role(SessionRole::Free);
            let maria = store.current_user().unwrap();
            assert_eq!(maria.id, "maria");
            assert_eq!(maria.display_name, "Мария К.");
            assert!(!maria.subscription.unwrap().active);
            assert!(!store.is_paid());
            assert_eq!(store.notes().len(), 4);
            assert!(
                !store
                    .snapshot()
                    .data
                    .users
                    .iter()
                    .find(|user| user.id == "maria")
                    .unwrap()
                    .subscription
                    .as_ref()
                    .unwrap()
                    .active
            );

            store.set_role(SessionRole::Paid);
            let maria = store.current_user().unwrap();
            assert!(maria.subscription.unwrap().active);
            assert!(store.is_paid());
            assert!(
                store
                    .snapshot()
                    .data
                    .users
                    .iter()
                    .find(|user| user.id == "maria")
                    .unwrap()
                    .subscription
                    .as_ref()
                    .unwrap()
                    .active
            );

            store.set_role(SessionRole::Host);
            let anuar = store.current_user().unwrap();
            assert_eq!(anuar.id, "anuar");
            assert_eq!(anuar.display_name, "Ануар Тлегенов");
            assert!(store.is_paid());

            let reloaded = DemoStore::with_storage(storage);
            assert_eq!(reloaded.role(), SessionRole::Host);
        });
    }

    #[test]
    fn film_card_mutations_persist_through_store() {
        untrack(|| {
            let storage = Arc::new(MemoryStorage::default());
            let store = DemoStore::with_storage(storage.clone());

            store.rate_film("before-midnight", 4.0);
            let reloaded = DemoStore::with_storage(storage.clone());
            let note = reloaded.note_for_film("before-midnight").unwrap();
            assert_eq!(note.rating, Some(4.0));
            assert_eq!(note.watched_on, crate::demo::demo_date(0));
            assert!(!reloaded.is_in_watchlist("before-midnight"));
            assert_eq!(reloaded.film_reviews("seven").len(), 2);

            reloaded.clear_film_rating("before-midnight");
            assert!(reloaded.note_for_film("before-midnight").is_none());
            assert!(!reloaded.is_watched("before-midnight"));

            reloaded.toggle_watched("before-midnight");
            reloaded.toggle_watchlist("sunrise");
            assert!(reloaded.is_watched("before-midnight"));
            assert!(reloaded.is_in_watchlist("sunrise"));
            assert!(reloaded.add_film_to_playlist("vechernee-kino", "drive"));
            assert!(!reloaded.add_film_to_playlist("vechernee-kino", "drive"));
            assert_eq!(reloaded.playlist_items("vechernee-kino").len(), 4);

            let saved = DemoStore::with_storage(storage.clone());
            assert!(saved.is_watched("before-midnight"));
            assert!(saved.is_in_watchlist("sunrise"));
            assert_eq!(saved.playlist_items("vechernee-kino").len(), 4);

            saved.set_role(SessionRole::Guest);
            saved.rate_film("zodiac", 5.0);
            saved.toggle_watchlist("zodiac");
            assert!(saved
                .snapshot()
                .data
                .film_notes
                .iter()
                .all(|note| !(note.user_id == "maria" && note.film_id == "zodiac")));
        });
    }

    #[test]
    fn next_validation_accepts_only_local_paths() {
        untrack(|| {
            for valid in [
                "/",
                "/films",
                "/films/drive",
                "/club/anuar/screenings/active?tab=posts#q",
                "/subscribe?next=%2F",
            ] {
                assert!(is_valid_next(valid), "должен приниматься: {valid}");
                assert_eq!(validate_next(valid).as_deref(), Some(valid));
            }
            for invalid in [
                "",
                "films",
                "//host",
                "http://example.com",
                "https://example.com/path",
                "javascript:alert(1)",
                "/\\host",
                "///host",
                "/\\",
                "/\t/evil",
                "/\n/evil",
                "/\r/evil",
                "/films/\u{0000}",
                "/films?next=\\host",
            ] {
                assert!(!is_valid_next(invalid), "должен отклоняться: {invalid}");
                assert_eq!(validate_next(invalid), None);
            }
        });
    }
}
