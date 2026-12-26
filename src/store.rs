//! Хранилище демо-состояния `DemoStore` на сигналах Leptos.

use std::sync::Arc;

use leptos::prelude::{Get, GetUntracked, ReadSignal, RwSignal, Set, Update};

use crate::demo::{
    Club, ClubFollow, DemoData, Film, FilmNote, Influencer, InfluencerFollow, PersistedState,
    Playlist, PlaylistFollow, PlaylistItem, PlaylistKind, Post, PostVote, Question, QuestionVote,
    User, Visibility, DEMO_NOW,
};
use crate::demo_data::initial_data;
use crate::screening_discussion::{ReplyDraft, ScreeningDrafts};

/// Версия формата сохранённого состояния.
pub const STATE_VERSION: u32 = 2;

/// Ключ демо-состояния в `localStorage`. Ключ темы `anoir.theme` не затрагивается.
pub const STORAGE_KEY: &str = "anoir.demo.v1";

/// Ключ черновиков форм показа в `localStorage` (не ломает старый `anoir.demo.v1`).
pub const SCREENING_DRAFTS_KEY: &str = "anoir.screening.drafts.v1";

/// Падение черновиков показа к пустому значению.
pub fn parse_screening_drafts(raw: &str) -> ScreeningDrafts {
    serde_json::from_str(raw).unwrap_or_default()
}

/// Сериализация черновиков показа.
pub fn serialize_screening_drafts(drafts: &ScreeningDrafts) -> String {
    serde_json::to_string(drafts).expect("screening drafts are always serializable")
}

/// Идентификатор единственного пользователя демо: Мария К. с активной подпиской.
pub const CURRENT_USER_ID: &str = "maria";

/// Начальное состояние: начальные данные платного пользователя.
pub fn initial_state() -> PersistedState {
    PersistedState {
        version: STATE_VERSION,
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
    drafts: RwSignal<ScreeningDrafts>,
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
        let drafts = storage
            .get(SCREENING_DRAFTS_KEY)
            .as_deref()
            .map(parse_screening_drafts)
            .unwrap_or_default();
        let state = RwSignal::new(loaded);
        Self {
            state,
            drafts: RwSignal::new(drafts),
            storage,
        }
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

    /// Изменяет данные и сохраняет состояние.
    pub fn update_data(&self, f: impl FnOnce(&mut DemoData)) {
        self.state.update(|state| f(&mut state.data));
        self.save();
    }

    /// Сбрасывает состояние к начальным данным и очищает черновики показа.
    pub fn reset(&self) {
        self.state.set(initial_state());
        self.save();
        self.drafts.set(ScreeningDrafts::default());
        self.save_drafts();
    }

    fn save(&self) {
        let raw = serialize_state(&self.state.get_untracked());
        self.storage.set(STORAGE_KEY, &raw);
    }

    fn save_drafts(&self) {
        let raw = serialize_screening_drafts(&self.drafts.get_untracked());
        self.storage.set(SCREENING_DRAFTS_KEY, &raw);
    }

    /// Текущие черновики форм показа.
    pub fn screening_drafts(&self) -> ScreeningDrafts {
        self.drafts.get()
    }

    /// Сохраняет черновик формы поста.
    pub fn set_post_draft(&self, text: &str) {
        self.drafts.update(|drafts| drafts.post = text.to_string());
        self.save_drafts();
    }

    /// Очищает черновик формы поста.
    pub fn clear_post_draft(&self) {
        self.drafts.update(|drafts| drafts.post.clear());
        self.save_drafts();
    }

    /// Сохраняет черновик формы вопроса.
    pub fn set_question_draft(&self, text: &str) {
        self.drafts
            .update(|drafts| drafts.question = text.to_string());
        self.save_drafts();
    }

    /// Очищает черновик формы вопроса.
    pub fn clear_question_draft(&self) {
        self.drafts.update(|drafts| drafts.question.clear());
        self.save_drafts();
    }

    /// Сохраняет черновик ответа вместе с целью.
    pub fn set_reply_draft(&self, target_id: &str, text: &str) {
        self.drafts.update(|drafts| {
            drafts.reply = Some(ReplyDraft {
                target_id: target_id.to_string(),
                text: text.to_string(),
            });
        });
        self.save_drafts();
    }

    /// Очищает черновик ответа.
    pub fn clear_reply_draft(&self) {
        self.drafts.update(|drafts| drafts.reply = None);
        self.save_drafts();
    }

    /// Очищает все черновики показа.
    pub fn clear_screening_drafts(&self) {
        self.drafts.set(ScreeningDrafts::default());
        self.save_drafts();
    }

    /// Идентификатор текущего пользователя демо.
    pub fn current_user_id(&self) -> &'static str {
        CURRENT_USER_ID
    }

    /// Текущий пользователь демо.
    pub fn current_user(&self) -> Option<User> {
        self.state
            .get()
            .data
            .users
            .into_iter()
            .find(|user| user.id == CURRENT_USER_ID)
    }

    /// Сохраняет изменения профиля текущего пользователя и пишет состояние в хранилище.
    pub fn update_profile(&self, update: &crate::profile::ProfileUpdate) -> bool {
        let mut updated = false;
        self.update_data(|data| {
            updated = crate::profile::apply_profile_update(data, CURRENT_USER_ID, update);
        });
        updated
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
        let user_id = CURRENT_USER_ID;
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
        let user_id = CURRENT_USER_ID;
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
        let user_id = CURRENT_USER_ID;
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
        let user_id = CURRENT_USER_ID;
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

    /// Плейлист или подборка по идентификатору.
    pub fn playlist(&self, id: &str) -> Option<Playlist> {
        self.state
            .get()
            .data
            .playlists
            .into_iter()
            .find(|playlist| playlist.id == id)
    }

    /// Свой пользовательский плейлист текущего пользователя.
    pub fn is_own_playlist(&self, id: &str) -> bool {
        self.state.get().data.playlists.iter().any(|playlist| {
            playlist.id == id
                && playlist.kind == PlaylistKind::User
                && playlist.owner_id == CURRENT_USER_ID
        })
    }

    /// Отслеживает ли текущий пользователь этот плейлист или подборку.
    pub fn is_playlist_followed(&self, playlist_id: &str) -> bool {
        self.state
            .get()
            .data
            .playlist_follows
            .iter()
            .any(|follow| follow.user_id == CURRENT_USER_ID && follow.playlist_id == playlist_id)
    }

    /// Подписывает текущего пользователя на чужой публичный плейлист или подборку.
    /// Увеличивает число следящих на 1. `true` — подписка добавлена.
    pub fn follow_playlist(&self, playlist_id: &str) -> bool {
        let can_follow = self
            .state
            .get_untracked()
            .data
            .playlists
            .iter()
            .any(|playlist| {
                playlist.id == playlist_id
                    && matches!(playlist.kind, PlaylistKind::User | PlaylistKind::Curated)
                    && playlist.owner_id != CURRENT_USER_ID
                    && playlist.visibility == Visibility::Public
            });
        if !can_follow || self.is_playlist_followed(playlist_id) {
            return false;
        }
        self.update_data(|data| {
            data.playlist_follows.push(PlaylistFollow {
                user_id: CURRENT_USER_ID.to_string(),
                playlist_id: playlist_id.to_string(),
                created_at: DEMO_NOW.to_string(),
                last_seen_at: DEMO_NOW.to_string(),
            });
            if let Some(playlist) = data
                .playlists
                .iter_mut()
                .find(|playlist| playlist.id == playlist_id)
            {
                playlist.followers_count += 1;
            }
        });
        true
    }

    /// Отписывает текущего пользователя от отслеживаемого плейлиста.
    /// Уменьшает число следящих на 1. `true` — подписка удалена.
    pub fn unfollow_playlist(&self, playlist_id: &str) -> bool {
        if !self.is_playlist_followed(playlist_id) {
            return false;
        }
        self.update_data(|data| {
            data.playlist_follows.retain(|follow| {
                !(follow.user_id == CURRENT_USER_ID && follow.playlist_id == playlist_id)
            });
            if let Some(playlist) = data
                .playlists
                .iter_mut()
                .find(|playlist| playlist.id == playlist_id)
            {
                playlist.followers_count = playlist.followers_count.saturating_sub(1);
            }
        });
        true
    }

    /// Отслеживает ли текущий пользователь этот клуб.
    pub fn is_club_followed(&self, club_id: &str) -> bool {
        self.state
            .get()
            .data
            .club_follows
            .iter()
            .any(|follow| follow.user_id == CURRENT_USER_ID && follow.club_id == club_id)
    }

    /// Подписывает текущего пользователя на клуб. Повторная подписка ничего не меняет.
    pub fn follow_club(&self, club_id: &str) -> bool {
        let exists = self
            .state
            .get_untracked()
            .data
            .clubs
            .iter()
            .any(|club| club.id == club_id);
        if !exists || self.is_club_followed(club_id) {
            return false;
        }
        self.update_data(|data| {
            data.club_follows.push(ClubFollow {
                club_id: club_id.to_string(),
                user_id: CURRENT_USER_ID.to_string(),
                created_at: DEMO_NOW.to_string(),
            });
        });
        true
    }

    /// Отписывает текущего пользователя от клуба. `true` — подписка удалена.
    pub fn unfollow_club(&self, club_id: &str) -> bool {
        if !self.is_club_followed(club_id) {
            return false;
        }
        self.update_data(|data| {
            data.club_follows
                .retain(|follow| !(follow.user_id == CURRENT_USER_ID && follow.club_id == club_id));
        });
        true
    }

    /// Отслеживает ли текущий пользователь этого ведущего.
    pub fn is_influencer_followed(&self, influencer_id: &str) -> bool {
        self.state
            .get()
            .data
            .influencer_follows
            .iter()
            .any(|follow| {
                follow.user_id == CURRENT_USER_ID && follow.influencer_id == influencer_id
            })
    }

    /// Подписывает текущего пользователя на активного ведущего.
    /// Повторная подписка ничего не меняет.
    pub fn follow_influencer(&self, influencer_id: &str) -> bool {
        let exists = self
            .state
            .get_untracked()
            .data
            .influencers
            .iter()
            .any(|influencer| influencer.id == influencer_id && influencer.is_active);
        if !exists || self.is_influencer_followed(influencer_id) {
            return false;
        }
        self.update_data(|data| {
            data.influencer_follows.push(InfluencerFollow {
                user_id: CURRENT_USER_ID.to_string(),
                influencer_id: influencer_id.to_string(),
                created_at: DEMO_NOW.to_string(),
            });
        });
        true
    }

    /// Отписывает текущего пользователя от ведущего. `true` — подписка удалена.
    pub fn unfollow_influencer(&self, influencer_id: &str) -> bool {
        if !self.is_influencer_followed(influencer_id) {
            return false;
        }
        self.update_data(|data| {
            data.influencer_follows.retain(|follow| {
                !(follow.user_id == CURRENT_USER_ID && follow.influencer_id == influencer_id)
            });
        });
        true
    }

    /// Обновляет `last_seen_at` отслеживаемого плейлиста до `DEMO_NOW`.
    /// Свои и неотслеживаемые плейлисты не меняет.
    pub fn mark_playlist_seen(&self, playlist_id: &str) {
        let needs_update = self
            .state
            .get_untracked()
            .data
            .playlist_follows
            .iter()
            .any(|follow| {
                follow.user_id == CURRENT_USER_ID
                    && follow.playlist_id == playlist_id
                    && follow.last_seen_at != DEMO_NOW
            });
        if !needs_update {
            return;
        }
        self.update_data(|data| {
            if let Some(follow) = data.playlist_follows.iter_mut().find(|follow| {
                follow.user_id == CURRENT_USER_ID && follow.playlist_id == playlist_id
            }) {
                follow.last_seen_at = DEMO_NOW.to_string();
            }
        });
    }

    /// Создаёт новый приватный плейлист текущего пользователя.
    pub fn create_playlist(
        &self,
        draft: &crate::playlist_editor::PlaylistDraft,
    ) -> Result<String, &'static str> {
        let mut id = String::new();
        let mut result = Err(crate::playlist_editor::TITLE_ERROR);
        self.update_data(|data| {
            match crate::playlist_editor::create_playlist(data, CURRENT_USER_ID, draft) {
                Ok(created) => {
                    id = created;
                    result = Ok(());
                }
                Err(error) => result = Err(error),
            }
        });
        result.map(|_| id)
    }

    /// Обновляет свой плейлист из черновика.
    pub fn update_playlist(
        &self,
        playlist_id: &str,
        draft: &crate::playlist_editor::PlaylistDraft,
    ) -> Result<(), &'static str> {
        let mut result = Err("Плейлист не найден.");
        self.update_data(|data| {
            result =
                crate::playlist_editor::update_playlist(data, CURRENT_USER_ID, playlist_id, draft);
        });
        result
    }

    /// Меняет публичность своего плейлиста и сохраняет состояние.
    pub fn set_playlist_visibility(&self, playlist_id: &str, is_public: bool) -> bool {
        let mut updated = false;
        self.update_data(|data| {
            updated = crate::playlist_editor::set_playlist_visibility(
                data,
                CURRENT_USER_ID,
                playlist_id,
                is_public,
            );
        });
        updated
    }

    /// Удаляет свой плейлист вместе с элементами и отслеживаниями.
    /// `true` — плейлист удалён.
    pub fn delete_playlist(&self, playlist_id: &str) -> bool {
        if !self.is_own_playlist(playlist_id) {
            return false;
        }
        self.update_data(|data| {
            data.playlists.retain(|playlist| playlist.id != playlist_id);
            data.playlist_items
                .retain(|item| item.playlist_id != playlist_id);
            data.playlist_follows
                .retain(|follow| follow.playlist_id != playlist_id);
        });
        true
    }

    /// Отслеживания текущего пользователя: плейлисты, подборки, клубы и ведущие.
    pub fn follows(&self) -> Follows {
        let state = self.state.get();
        let user_id = CURRENT_USER_ID;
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

    /// Добавлен ли показ к себе текущим пользователем.
    pub fn is_screening_watched(&self, screening_id: &str) -> bool {
        crate::screening::is_screening_watched(
            &self.state.get().data,
            CURRENT_USER_ID,
            screening_id,
        )
    }

    /// Добавляет активный показ к себе. Повторный вызов и архив ничего не меняют.
    pub fn add_screening_watch(&self, screening_id: &str) -> bool {
        let mut changed = false;
        self.state.update(|state| {
            changed = crate::screening::add_screening_watch(
                &mut state.data,
                CURRENT_USER_ID,
                screening_id,
            );
        });
        if changed {
            self.save();
        }
        changed
    }

    /// Новые фильмы отслеживаемой подборки или плейлиста: добавленные после `last_seen_at`.
    pub fn new_film_ids(&self, playlist_id: &str) -> Vec<String> {
        let state = self.state.get();
        let user_id = CURRENT_USER_ID;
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
        let user_id = CURRENT_USER_ID;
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
        let user_id = CURRENT_USER_ID;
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
        crate::film::find_note(&state.data, CURRENT_USER_ID, film_id).cloned()
    }

    /// Своя заметка по идентификатору (чужие и удалённые не находятся).
    pub fn own_note(&self, note_id: &str) -> Option<FilmNote> {
        self.state.get().data.film_notes.into_iter().find(|note| {
            note.id == note_id && note.user_id == CURRENT_USER_ID && note.deleted_at.is_none()
        })
    }

    /// Создаёт или обновляет заметку текущего пользователя к фильму.
    pub fn save_note(&self, film_id: &str, rating: Option<f32>, text: &str) -> String {
        let mut id = String::new();
        self.update_data(|data| {
            id = crate::note::save_note(data, CURRENT_USER_ID, film_id, rating, text);
        });
        id
    }

    /// Обновляет оценку и текст своей заметки.
    pub fn update_note(&self, note_id: &str, rating: Option<f32>, text: &str) -> bool {
        let mut updated = false;
        self.update_data(|data| {
            updated = crate::note::update_note(data, CURRENT_USER_ID, note_id, rating, text);
        });
        updated
    }

    /// Меняет публикацию своей заметки.
    pub fn set_note_published(&self, note_id: &str, is_published: bool) -> bool {
        let mut updated = false;
        self.update_data(|data| {
            updated = crate::note::set_note_published(data, CURRENT_USER_ID, note_id, is_published);
        });
        updated
    }

    /// Мягко удаляет свою заметку.
    pub fn delete_note(&self, note_id: &str) -> bool {
        let mut deleted = false;
        self.update_data(|data| {
            deleted = crate::note::delete_note(data, CURRENT_USER_ID, note_id);
        });
        deleted
    }

    /// Опубликованные отзывы фильма любых авторов в порядке данных.
    pub fn film_reviews(&self, film_id: &str) -> Vec<FilmNote> {
        crate::film::published_reviews(&self.state.get().data, film_id)
    }

    /// Ставит оценку фильму текущего пользователя.
    pub fn rate_film(&self, film_id: &str, rating: f32) {
        self.update_data(|data| {
            crate::film::set_rating(data, CURRENT_USER_ID, film_id, Some(rating));
        });
    }

    /// Снимает оценку фильма у текущего пользователя.
    pub fn clear_film_rating(&self, film_id: &str) {
        self.update_data(|data| {
            crate::film::set_rating(data, CURRENT_USER_ID, film_id, None);
        });
    }

    /// Отмечен ли фильм просмотренным текущим пользователем.
    pub fn is_watched(&self, film_id: &str) -> bool {
        let state = self.state.get();
        let user_id = CURRENT_USER_ID;
        crate::film::is_watched(&state.data, user_id, film_id)
    }

    /// Есть ли фильм в «Хочу посмотреть» текущего пользователя.
    pub fn is_in_watchlist(&self, film_id: &str) -> bool {
        let state = self.state.get();
        let user_id = CURRENT_USER_ID;
        crate::film::is_in_watchlist(&state.data, user_id, film_id)
    }

    /// Переключает отметку «Посмотрел» на карточке фильма.
    pub fn toggle_watched(&self, film_id: &str) {
        self.update_data(|data| {
            crate::film::toggle_watched(data, CURRENT_USER_ID, film_id);
        });
    }

    /// Убирает фильм из «Хочу посмотреть». `true` — запись была и удалена.
    pub fn remove_from_watchlist(&self, film_id: &str) -> bool {
        let mut removed = false;
        self.update_data(|data| {
            removed = crate::film::remove_from_watchlist(data, CURRENT_USER_ID, film_id);
        });
        removed
    }

    /// Переключает фильм в «Хочу посмотреть».
    pub fn toggle_watchlist(&self, film_id: &str) {
        self.update_data(|data| {
            crate::film::toggle_watchlist(data, CURRENT_USER_ID, film_id);
        });
    }

    /// Добавляет фильм в конец своего плейлиста. `true` — фильм добавлен.
    pub fn add_film_to_playlist(&self, playlist_id: &str, film_id: &str) -> bool {
        let mut added = false;
        self.update_data(|data| {
            added = crate::film::add_film_to_playlist(data, CURRENT_USER_ID, playlist_id, film_id)
                == crate::film::PlaylistAdd::Added;
        });
        added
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

    /// Ставит или снимает голос текущего пользователя за пост показа.
    pub fn toggle_post_vote(
        &self,
        screening_id: &str,
        post_id: &str,
    ) -> Result<bool, &'static str> {
        let mut result = Err(crate::screening_discussion::ACTION_FORBIDDEN_ERROR);
        self.update_data(|data| {
            result = crate::screening_discussion::toggle_post_vote(
                data,
                CURRENT_USER_ID,
                screening_id,
                post_id,
            );
        });
        result
    }

    /// Ставит или снимает голос текущего пользователя за вопрос показа.
    pub fn toggle_question_vote(
        &self,
        screening_id: &str,
        question_id: &str,
    ) -> Result<bool, &'static str> {
        let mut result = Err(crate::screening_discussion::ACTION_FORBIDDEN_ERROR);
        self.update_data(|data| {
            result = crate::screening_discussion::toggle_question_vote(
                data,
                CURRENT_USER_ID,
                screening_id,
                question_id,
            );
        });
        result
    }

    /// Создаёт пост текущего пользователя в показе.
    pub fn create_post(&self, screening_id: &str, body: &str) -> Result<String, &'static str> {
        let mut result = Err(crate::screening_discussion::ACTION_FORBIDDEN_ERROR);
        self.update_data(|data| {
            result =
                crate::screening_discussion::create_post(data, CURRENT_USER_ID, screening_id, body);
        });
        result
    }

    /// Создаёт ответ текущего пользователя на пост, ответ или корень.
    pub fn create_reply(
        &self,
        screening_id: &str,
        target_id: &str,
        body: &str,
    ) -> Result<String, &'static str> {
        let mut result = Err(crate::screening_discussion::ACTION_FORBIDDEN_ERROR);
        self.update_data(|data| {
            result = crate::screening_discussion::create_reply(
                data,
                CURRENT_USER_ID,
                screening_id,
                target_id,
                body,
            );
        });
        result
    }

    /// Создаёт вопрос текущего пользователя к показу.
    pub fn create_question(&self, screening_id: &str, body: &str) -> Result<String, &'static str> {
        let mut result = Err(crate::screening_discussion::ACTION_FORBIDDEN_ERROR);
        self.update_data(|data| {
            result = crate::screening_discussion::create_question(
                data,
                CURRENT_USER_ID,
                screening_id,
                body,
            );
        });
        result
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
            let curator = data.users.iter().find(|user| user.id == "curator").unwrap();
            assert_eq!(curator.role, UserRole::Host);
            let influencer = data
                .influencers
                .iter()
                .find(|influencer| influencer.user_id == "curator")
                .unwrap();
            assert_eq!(influencer.slug, "curator");
            assert_eq!(influencer.code, "CURATOR");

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
            assert_eq!(follows.club_ids, ["kino-club"]);
            assert_eq!(follows.influencer_ids, ["curator"]);
            assert_eq!(follows.playlists.len(), 3);
            assert_eq!(follows.clubs.len(), 1);
            assert_eq!(follows.influencers.len(), 1);
            assert_eq!(store.new_film_ids("night-city"), ["collateral", "zodiac"]);
            assert_eq!(store.new_film_ids("doroga-domoy"), ["drive"]);
            assert!(store.new_film_ids("quiet-endings").is_empty());

            // Клуб, показы, материалы.
            assert_eq!(data.clubs.len(), 1);
            let club = &data.clubs[0];
            assert_eq!(club.id, "kino-club");
            assert_eq!(club.title, "Киноклуб");
            assert_eq!(club.host_id, "curator");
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
            assert_eq!(deleted[0].deleted_by_id.as_deref(), Some("curator"));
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
            assert_eq!(store.current_user_id(), CURRENT_USER_ID);
            assert_eq!(store.current_user().unwrap().display_name, "Мария К.");

            store.update_data(|data| {
                data.users
                    .iter_mut()
                    .find(|user| user.id == "maria")
                    .unwrap()
                    .bio = "Новое описание".to_string();
            });
            let saved = storage.get(STORAGE_KEY).expect("состояние сохранено");
            assert!(saved.contains("\"maria\""));
            assert!(storage.get("anoir.theme").is_none());
            assert_eq!(STORAGE_KEY, "anoir.demo.v1");

            let reloaded = DemoStore::with_storage(storage.clone());
            assert_eq!(reloaded.current_user().unwrap().bio, "Новое описание");

            reloaded.reset();
            let after_reset = DemoStore::with_storage(storage);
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
                r#"{"version":1}"#.to_string(),
                r#"{"version":1,"data":{}}"#.to_string(),
                r#"{"version":1,"data":"oops"}"#.to_string(),
                r#"{"version":1,"data":{"users":"oops"}}"#.to_string(),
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
                assert_eq!(store.current_user_id(), CURRENT_USER_ID, "raw: {raw}");
                assert_eq!(store.films().len(), 9, "raw: {raw}");
                assert_eq!(store.notes().len(), 4, "raw: {raw}");
                assert_eq!(store.watched().len(), 5, "raw: {raw}");
            }
        });
    }

    #[test]
    fn watched_and_watchlist_list_rules() {
        untrack(|| {
            let store = store();
            // Фильм только с личной отметкой «Посмотрел» есть в watched(), но без заметки.
            store.toggle_watched("before-midnight");
            let ids: Vec<String> = store.watched().into_iter().map(|f| f.id).collect();
            assert!(ids.contains(&"before-midnight".to_string()));
            assert!(store.note_for_film("before-midnight").is_none());
            assert!(!store.is_in_watchlist("before-midnight"));
            assert!(!store
                .watchlist()
                .iter()
                .any(|film| film.id == "before-midnight"));

            // Снятие отметки убирает фильм, если других источников нет.
            store.toggle_watched("before-midnight");
            assert!(!store
                .watched()
                .iter()
                .any(|film| film.id == "before-midnight"));

            // Удаление заметки убирает семь из watched(), если нет других источников.
            assert!(store.delete_note("note-seven"));
            assert!(!store.watched().iter().any(|film| film.id == "seven"));
            assert!(store.note_for_film("seven").is_none());

            // После создания заметки фильм уходит из watchlist().
            store.rate_film("death", 5.0);
            assert!(!store.watchlist().iter().any(|film| film.id == "death"));
            assert!(store.watched().iter().any(|film| film.id == "death"));

            // Явное удаление из watchlist_items сохраняется в localStorage.
            let storage = Arc::new(MemoryStorage::default());
            let persisted = DemoStore::with_storage(storage.clone());
            assert!(persisted.remove_from_watchlist("before-midnight"));
            assert!(!persisted.is_in_watchlist("before-midnight"));
            assert!(!persisted.remove_from_watchlist("before-midnight"));
            let reloaded = DemoStore::with_storage(storage);
            assert!(!reloaded.is_in_watchlist("before-midnight"));
            assert_eq!(reloaded.watchlist().len(), 3);
        });
    }

    #[test]
    fn profile_update_persists_and_resets() {
        untrack(|| {
            let storage = Arc::new(MemoryStorage::default());
            let store = DemoStore::with_storage(storage.clone());
            let update = crate::profile::ProfileUpdate {
                display_name: "Мария Иванова".to_string(),
                bio: "Новое описание профиля.".to_string(),
                email: Some("maria.new@example.ru".to_string()),
                notification_settings: NotificationSettings {
                    new_film: false,
                    deadline: true,
                    material: true,
                    subscription_ending: false,
                },
                avatar_url: Some("data:image/png;base64,AAAA".to_string()),
            };
            assert!(store.update_profile(&update));

            let reloaded = DemoStore::with_storage(storage.clone());
            let user = reloaded.current_user().unwrap();
            assert_eq!(user.display_name, "Мария Иванова");
            assert_eq!(user.bio, "Новое описание профиля.");
            assert_eq!(user.email.as_deref(), Some("maria.new@example.ru"));
            assert_eq!(user.notification_settings, update.notification_settings);
            assert_eq!(
                user.avatar_url.as_deref(),
                Some("data:image/png;base64,AAAA")
            );

            reloaded.reset();
            let after_reset = DemoStore::with_storage(storage);
            let user = after_reset.current_user().unwrap();
            assert_eq!(user.display_name, "Мария К.");
            assert_eq!(user.email.as_deref(), Some("maria@example.ru"));
            assert_eq!(user.avatar_url.as_deref(), Some("М"));
            assert_eq!(user.notification_settings, notification_settings_default());
        });
    }

    fn notification_settings_default() -> NotificationSettings {
        NotificationSettings {
            new_film: true,
            deadline: true,
            material: false,
            subscription_ending: true,
        }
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

            saved.rate_film("zodiac", 5.0);
            saved.toggle_watchlist("zodiac");
            assert!(saved
                .snapshot()
                .data
                .film_notes
                .iter()
                .any(|note| note.user_id == "maria"
                    && note.film_id == "zodiac"
                    && note.rating == Some(5.0)));
        });
    }
}
