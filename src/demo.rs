//! Типы демо-данных и фиксированное время показа `DEMO_NOW`.

use serde::{Deserialize, Serialize};

/// Фиксированное время показа: 25.12.2026, 12:00 по Москве (09:00 UTC).
pub const DEMO_NOW: &str = "2026-12-25T09:00:00Z";

/// Базовая дата `DEMO_NOW` в виде (год, месяц, день).
const DEMO_DATE: (i32, u32, u32) = (2026, 12, 25);

/// Количество дней в месяце с учётом високосного года.
fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// Дата со сдвигом в днях от `DEMO_NOW` в формате `YYYY-MM-DD`.
pub fn demo_date(offset_days: i32) -> String {
    let (mut year, mut month, mut day) = DEMO_DATE;
    let total = offset_days;
    if total >= 0 {
        for _ in 0..total {
            day += 1;
            if day > days_in_month(year, month) {
                day = 1;
                month += 1;
                if month > 12 {
                    month = 1;
                    year += 1;
                }
            }
        }
    } else {
        for _ in 0..(-total) {
            day -= 1;
            if day == 0 {
                if month == 1 {
                    month = 12;
                    year -= 1;
                } else {
                    month -= 1;
                }
                day = days_in_month(year, month);
            }
        }
    }
    format!("{year:04}-{month:02}-{day:02}")
}

/// Дата и время со сдвигом в днях от `DEMO_NOW` в UTC.
pub fn demo_datetime(offset_days: i32, time: &str) -> String {
    format!("{}T{time}Z", demo_date(offset_days))
}

/// Роль сессии в демо.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionRole {
    Guest,
    Free,
    Paid,
    Host,
}

impl SessionRole {
    /// Идентификатор текущего пользователя для роли.
    pub fn user_id(self) -> Option<&'static str> {
        match self {
            SessionRole::Guest => None,
            SessionRole::Free | SessionRole::Paid => Some("maria"),
            SessionRole::Host => Some("anuar"),
        }
    }

    /// Есть ли у роли платные права (платный или ведущий).
    pub fn is_paid(self) -> bool {
        matches!(self, SessionRole::Paid | SessionRole::Host)
    }
}

/// Роль аккаунта пользователя в модели данных.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UserRole {
    User,
    Host,
    Moderator,
    Admin,
}

/// Настройки уведомлений пользователя.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotificationSettings {
    pub new_film: bool,
    pub deadline: bool,
    pub material: bool,
    pub subscription_ending: bool,
}

/// Подписка на клуб, привязанная к пользователю в демо.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserSubscription {
    pub active: bool,
    pub until: String,
}

/// Пользователь.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub telegram_id: Option<i64>,
    pub username: String,
    pub display_name: String,
    pub avatar_url: Option<String>,
    pub email: Option<String>,
    pub bio: String,
    pub role: UserRole,
    pub is_banned: bool,
    pub notification_settings: NotificationSettings,
    pub pending_influencer_id: Option<String>,
    pub pending_ref_at: Option<String>,
    pub acquisition_influencer_id: Option<String>,
    pub acquisition_bound_at: Option<String>,
    pub created_at: String,
    pub subscription: Option<UserSubscription>,
}

/// Публичная страница ведущего и его код для `?ref=`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Influencer {
    pub id: String,
    pub user_id: String,
    pub slug: String,
    pub code: String,
    pub display_name: String,
    pub is_active: bool,
    pub created_at: String,
}

/// Фильм.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Film {
    pub id: String,
    pub tmdb_id: Option<u64>,
    pub title_ru: String,
    pub original_title: String,
    pub year: u16,
    pub director: String,
    pub synopsis: String,
    pub poster_url: String,
    pub updated_at: String,
    pub genre: String,
    pub screenwriters: Vec<String>,
    pub cast: Vec<String>,
    pub rating: f32,
    pub ratings_count: u32,
}

/// Заметка к фильму.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilmNote {
    pub id: String,
    pub user_id: String,
    pub film_id: String,
    pub watched_on: String,
    pub rating: Option<f32>,
    pub is_rewatch: bool,
    pub is_liked: bool,
    pub text: String,
    pub is_published: bool,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

/// Личная отметка «Посмотрел» на карточке фильма.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FilmWatch {
    pub user_id: String,
    pub film_id: String,
    pub watched_at: String,
}

/// Элемент особого плейлиста «Хочу посмотреть».
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatchlistItem {
    pub user_id: String,
    pub film_id: String,
    pub created_at: String,
}

/// Вид плейлиста: пользовательский или подборка ведущего.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaylistKind {
    User,
    Curated,
}

/// Видимость плейлиста.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    Private,
    Public,
}

/// Плейлист или подборка.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Playlist {
    pub id: String,
    pub owner_id: String,
    pub kind: PlaylistKind,
    pub title: String,
    pub description: String,
    pub canvas: Option<String>,
    pub visibility: Visibility,
    pub cover_film_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub followers_count: u32,
}

/// Элемент плейлиста или подборки.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaylistItem {
    pub id: String,
    pub playlist_id: String,
    pub film_id: String,
    pub position: u32,
    pub note: String,
    pub recommendation: String,
    pub added_at: String,
}

/// Отслеживание публичного плейлиста или подборки.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaylistFollow {
    pub user_id: String,
    pub playlist_id: String,
    pub created_at: String,
    pub last_seen_at: String,
}

/// Клуб.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Club {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub host_id: String,
    pub bg_preset: String,
    pub bg_seed: u32,
    pub bg_version: u32,
    pub created_at: String,
}

/// Статус показа.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScreeningStatus {
    Active,
    Archive,
}

/// Показ клуба.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClubScreening {
    pub id: String,
    pub club_id: String,
    pub film_id: String,
    pub host_note: String,
    pub announced_at: String,
    pub deadline_at: String,
    pub status: ScreeningStatus,
    pub created_at: String,
    pub watchers_count: u32,
}

/// Отметка «Добавить к себе» на показе.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClubWatch {
    pub screening_id: String,
    pub user_id: String,
    pub watched_at: String,
}

/// Отслеживание клуба.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClubFollow {
    pub club_id: String,
    pub user_id: String,
    pub created_at: String,
}

/// Отслеживание ведущего.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InfluencerFollow {
    pub user_id: String,
    pub influencer_id: String,
    pub created_at: String,
}

/// Вид материала показа.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaterialKind {
    Stream,
    Article,
    VideoEssay,
    SocialPost,
    Post,
}

/// Материал показа: главный материал или запись ленты «От ведущего».
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClubMaterial {
    pub id: String,
    pub screening_id: String,
    pub kind: MaterialKind,
    pub title: String,
    pub body: String,
    pub url: Option<String>,
    pub is_main: bool,
    pub is_pinned: bool,
    pub pin_order: Option<u32>,
    pub published_at: String,
}

/// Пост в ветке обсуждения показа.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Post {
    pub id: String,
    pub screening_id: String,
    pub user_id: String,
    pub parent_id: Option<String>,
    pub depth: u8,
    pub body: String,
    pub created_at: String,
    pub deleted_at: Option<String>,
    pub deleted_by_id: Option<String>,
    pub votes_count: u32,
}

/// Голос за пост.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostVote {
    pub post_id: String,
    pub user_id: String,
    pub created_at: String,
}

/// Вопрос к показу.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    pub id: String,
    pub screening_id: String,
    pub user_id: String,
    pub body: String,
    pub created_at: String,
    pub deleted_at: Option<String>,
    pub votes_count: u32,
}

/// Голос за вопрос.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionVote {
    pub question_id: String,
    pub user_id: String,
    pub created_at: String,
}

/// Все демо-данные приложения.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DemoData {
    pub users: Vec<User>,
    pub influencers: Vec<Influencer>,
    pub films: Vec<Film>,
    pub film_notes: Vec<FilmNote>,
    pub film_watches: Vec<FilmWatch>,
    pub watchlist_items: Vec<WatchlistItem>,
    pub playlists: Vec<Playlist>,
    pub playlist_items: Vec<PlaylistItem>,
    pub playlist_follows: Vec<PlaylistFollow>,
    pub club_follows: Vec<ClubFollow>,
    pub influencer_follows: Vec<InfluencerFollow>,
    pub clubs: Vec<Club>,
    pub club_screenings: Vec<ClubScreening>,
    pub club_watches: Vec<ClubWatch>,
    pub club_materials: Vec<ClubMaterial>,
    pub posts: Vec<Post>,
    pub post_votes: Vec<PostVote>,
    pub questions: Vec<Question>,
    pub question_votes: Vec<QuestionVote>,
}

/// Состояние демо, сохраняемое в `localStorage`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PersistedState {
    pub version: u32,
    pub role: SessionRole,
    pub data: DemoData,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_now_is_fixed_moscow_noon() {
        assert_eq!(DEMO_NOW, "2026-12-25T09:00:00Z");
        assert_eq!(demo_datetime(0, "09:00:00"), DEMO_NOW);
    }

    #[test]
    fn dates_are_derived_from_demo_now() {
        assert_eq!(demo_date(0), "2026-12-25");
        assert_eq!(demo_date(14), "2027-01-08");
        assert_eq!(demo_date(20), "2027-01-14");
        assert_eq!(demo_date(-13), "2026-12-12");
        assert_eq!(demo_date(-27), "2026-11-28");
        assert_eq!(demo_date(-59), "2026-10-27");
        assert_eq!(demo_date(-73), "2026-10-13");
    }

    #[test]
    fn date_handles_leap_year() {
        // Проверяем саму арифметику на високосном феврале через сдвиг от известной даты.
        let (mut year, mut month, mut day) = (2028, 2, 28);
        day += 1;
        if day > days_in_month(year, month) {
            day = 1;
            month += 1;
            if month > 12 {
                month = 1;
                year += 1;
            }
        }
        assert_eq!((year, month, day), (2028, 2, 29));
        assert_eq!(days_in_month(2028, 2), 29);
        assert_eq!(days_in_month(2026, 2), 28);
    }
}
