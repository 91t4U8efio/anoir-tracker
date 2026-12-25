//! Правила карточки фильма S-06: оценки, отметки, плейлисты и отзывы.

use crate::demo::{
    demo_date, DemoData, Film, FilmNote, FilmWatch, PlaylistItem, SessionRole, WatchlistItem,
    DEMO_NOW,
};

/// Результат добавления фильма в плейлист.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaylistAdd {
    Added,
    AlreadyPresent,
    NotFound,
}

/// Следующая оценка после клика по звезде `star` (1..=5).
///
/// Повторный клик по той же целой звезде ставит половину, клик по последней
/// полузаполненной звезде снимает оценку.
pub fn next_rating(current: Option<f32>, star: u8) -> Option<f32> {
    let star_value = f32::from(star);
    match current {
        Some(value) if (value - star_value).abs() < f32::EPSILON => Some(star_value - 0.5),
        Some(value) if (value - (star_value - 0.5)).abs() < f32::EPSILON => None,
        _ => Some(star_value),
    }
}

/// Форматирует оценку по-русски: `4,5`.
pub fn format_rating(rating: f32) -> String {
    format!("{rating:.1}").replace('.', ",")
}

/// Есть ли у фильма постер для показа.
pub fn poster_available(film: &Film) -> bool {
    !film.poster_url.trim().is_empty()
}

/// Короткая дата отзыва: `28 ноя`.
pub fn review_date_label(watched_on: &str) -> String {
    const MONTHS: [&str; 12] = [
        "янв", "фев", "мар", "апр", "май", "июн", "июл", "авг", "сен", "окт", "ноя", "дек",
    ];
    let mut parts = watched_on.split('-');
    let (_year, month, day) = match (
        parts.next().and_then(|v| v.parse::<i32>().ok()),
        parts.next().and_then(|v| v.parse::<usize>().ok()),
        parts.next().and_then(|v| v.parse::<u32>().ok()),
    ) {
        (Some(year), Some(month), Some(day)) if (1..=12).contains(&month) => (year, month, day),
        _ => return watched_on.to_string(),
    };
    format!("{day} {}", MONTHS[month - 1])
}

/// Текст отзыва в кавычках с точкой после закрывающей кавычки.
pub fn review_text(text: &str) -> String {
    let trimmed = text.trim().trim_end_matches('.').trim_end();
    format!("«{trimmed}».")
}

/// Заметка текущего пользователя к фильму без мягко удалённых.
pub fn find_note<'a>(data: &'a DemoData, user_id: &str, film_id: &str) -> Option<&'a FilmNote> {
    data.film_notes.iter().find(|note| {
        note.user_id == user_id && note.film_id == film_id && note.deleted_at.is_none()
    })
}

fn unique_note_id(data: &DemoData, user_id: &str, film_id: &str) -> String {
    let base = format!("note-{user_id}-{film_id}");
    if !data.film_notes.iter().any(|note| note.id == base) {
        return base;
    }
    let mut index = 2;
    loop {
        let candidate = format!("{base}-{index}");
        if !data.film_notes.iter().any(|note| note.id == candidate) {
            return candidate;
        }
        index += 1;
    }
}

/// Устанавливает оценку фильму (`Some`) или снимает её (`None`).
pub fn set_rating(data: &mut DemoData, user_id: &str, film_id: &str, rating: Option<f32>) {
    match rating {
        Some(value) => {
            if let Some(index) = data.film_notes.iter().position(|note| {
                note.user_id == user_id && note.film_id == film_id && note.deleted_at.is_none()
            }) {
                let note = &mut data.film_notes[index];
                note.rating = Some(value);
                note.updated_at = DEMO_NOW.to_string();
            } else {
                let id = unique_note_id(data, user_id, film_id);
                data.film_notes.push(FilmNote {
                    id,
                    user_id: user_id.to_string(),
                    film_id: film_id.to_string(),
                    watched_on: demo_date(0),
                    rating: Some(value),
                    is_rewatch: false,
                    is_liked: false,
                    text: String::new(),
                    is_published: false,
                    created_at: DEMO_NOW.to_string(),
                    updated_at: DEMO_NOW.to_string(),
                    deleted_at: None,
                });
            }
            data.watchlist_items
                .retain(|item| !(item.user_id == user_id && item.film_id == film_id));
        }
        None => {
            let Some(index) = data.film_notes.iter().position(|note| {
                note.user_id == user_id && note.film_id == film_id && note.deleted_at.is_none()
            }) else {
                return;
            };
            let note = &data.film_notes[index];
            let keep = !note.text.trim().is_empty() || note.is_published;
            if keep {
                let note = &mut data.film_notes[index];
                note.rating = None;
                note.updated_at = DEMO_NOW.to_string();
            } else {
                data.film_notes.remove(index);
            }
        }
    }
}

fn watched_by_other_sources(data: &DemoData, user_id: &str, film_id: &str) -> bool {
    let has_note = data.film_notes.iter().any(|note| {
        note.user_id == user_id && note.film_id == film_id && note.deleted_at.is_none()
    });
    let has_club_watch = data.club_watches.iter().any(|watch| {
        watch.user_id == user_id
            && data
                .club_screenings
                .iter()
                .any(|screening| screening.id == watch.screening_id && screening.film_id == film_id)
    });
    has_note || has_club_watch
}

/// Отмечен ли фильм как просмотренный (заметка, `film_watches` или `club_watches`).
pub fn is_watched(data: &DemoData, user_id: &str, film_id: &str) -> bool {
    data.film_watches
        .iter()
        .any(|watch| watch.user_id == user_id && watch.film_id == film_id)
        || watched_by_other_sources(data, user_id, film_id)
}

/// Есть ли фильм в «Хочу посмотреть» пользователя.
pub fn is_in_watchlist(data: &DemoData, user_id: &str, film_id: &str) -> bool {
    data.watchlist_items
        .iter()
        .any(|item| item.user_id == user_id && item.film_id == film_id)
}

/// Переключает отметку «Посмотрел» на карточке фильма.
pub fn toggle_watched(data: &mut DemoData, user_id: &str, film_id: &str) {
    if let Some(index) = data
        .film_watches
        .iter()
        .position(|watch| watch.user_id == user_id && watch.film_id == film_id)
    {
        data.film_watches.remove(index);
        return;
    }
    if watched_by_other_sources(data, user_id, film_id) {
        return;
    }
    data.film_watches.push(FilmWatch {
        user_id: user_id.to_string(),
        film_id: film_id.to_string(),
        watched_at: DEMO_NOW.to_string(),
    });
    data.watchlist_items
        .retain(|item| !(item.user_id == user_id && item.film_id == film_id));
}

/// Переключает фильм в «Хочу посмотреть».
pub fn toggle_watchlist(data: &mut DemoData, user_id: &str, film_id: &str) {
    if let Some(index) = data
        .watchlist_items
        .iter()
        .position(|item| item.user_id == user_id && item.film_id == film_id)
    {
        data.watchlist_items.remove(index);
        return;
    }
    data.watchlist_items.push(WatchlistItem {
        user_id: user_id.to_string(),
        film_id: film_id.to_string(),
        created_at: DEMO_NOW.to_string(),
    });
}

fn unique_playlist_item_id(data: &DemoData, playlist_id: &str, position: u32) -> String {
    let base = format!("{playlist_id}-{position}");
    if !data.playlist_items.iter().any(|item| item.id == base) {
        return base;
    }
    let mut index = 2;
    loop {
        let candidate = format!("{base}-{index}");
        if !data.playlist_items.iter().any(|item| item.id == candidate) {
            return candidate;
        }
        index += 1;
    }
}

/// Добавляет фильм в конец своего плейлиста, если его там ещё нет.
pub fn add_film_to_playlist(
    data: &mut DemoData,
    owner_id: &str,
    playlist_id: &str,
    film_id: &str,
) -> PlaylistAdd {
    let Some(_playlist) = data.playlists.iter().find(|playlist| {
        playlist.id == playlist_id
            && playlist.owner_id == owner_id
            && playlist.kind == crate::demo::PlaylistKind::User
    }) else {
        return PlaylistAdd::NotFound;
    };
    if data
        .playlist_items
        .iter()
        .any(|item| item.playlist_id == playlist_id && item.film_id == film_id)
    {
        return PlaylistAdd::AlreadyPresent;
    }
    let position = data
        .playlist_items
        .iter()
        .filter(|item| item.playlist_id == playlist_id)
        .map(|item| item.position)
        .max()
        .unwrap_or(0)
        + 1;
    let id = unique_playlist_item_id(data, playlist_id, position);
    data.playlist_items.push(PlaylistItem {
        id,
        playlist_id: playlist_id.to_string(),
        film_id: film_id.to_string(),
        position,
        note: String::new(),
        recommendation: String::new(),
        added_at: DEMO_NOW.to_string(),
    });
    if let Some(playlist) = data
        .playlists
        .iter_mut()
        .find(|playlist| playlist.id == playlist_id)
    {
        playlist.updated_at = DEMO_NOW.to_string();
    }
    PlaylistAdd::Added
}

/// Достигнут ли лимит бесплатного: 3 своих плейлиста.
pub fn playlist_limit_reached(role: SessionRole, own_playlists: usize) -> bool {
    role == SessionRole::Free && own_playlists >= 3
}

/// Опубликованные отзывы фильма: только `is_published`, без удалённых, в порядке данных.
pub fn published_reviews(data: &DemoData, film_id: &str) -> Vec<FilmNote> {
    data.film_notes
        .iter()
        .filter(|note| note.film_id == film_id && note.is_published && note.deleted_at.is_none())
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo::PlaylistKind;
    use crate::demo_data::initial_data;

    #[test]
    fn rating_clicks_follow_star_rules() {
        assert_eq!(next_rating(None, 4), Some(4.0));
        assert_eq!(next_rating(Some(4.0), 4), Some(3.5));
        assert_eq!(next_rating(Some(3.5), 4), None);
        assert_eq!(next_rating(Some(4.5), 5), None);
        assert_eq!(next_rating(Some(3.5), 5), Some(5.0));
    }

    #[test]
    fn formats_rating_dates_and_review_text() {
        assert_eq!(format_rating(4.5), "4,5");
        assert_eq!(format_rating(4.0), "4,0");
        assert_eq!(review_date_label("2026-11-28"), "28 ноя");
        assert_eq!(review_date_label("2026-12-10"), "10 дек");
        assert_eq!(review_date_label("2026-12-08"), "8 дек");
        assert_eq!(
            review_text("Финальный поворот меняет отношение ко всему расследованию"),
            "«Финальный поворот меняет отношение ко всему расследованию»."
        );
        assert_eq!(review_text("Тишина."), "«Тишина».");
    }

    #[test]
    fn empty_poster_means_fallback() {
        let mut data = initial_data();
        assert!(poster_available(
            data.films.iter().find(|film| film.id == "seven").unwrap()
        ));
        data.films[0].poster_url = String::new();
        assert!(!poster_available(&data.films[0]));
        data.films[0].poster_url = "   ".to_string();
        assert!(!poster_available(&data.films[0]));
    }

    #[test]
    fn first_rating_creates_note_and_removes_from_watchlist() {
        let mut data = initial_data();
        assert!(is_in_watchlist(&data, "maria", "before-midnight"));
        set_rating(&mut data, "maria", "before-midnight", Some(4.0));
        let note = find_note(&data, "maria", "before-midnight").unwrap();
        assert_eq!(note.watched_on, demo_date(0));
        assert_eq!(note.rating, Some(4.0));
        assert_eq!(note.text, "");
        assert!(!note.is_published);
        assert_eq!(note.created_at, DEMO_NOW);
        assert_eq!(note.updated_at, DEMO_NOW);
        assert!(!is_in_watchlist(&data, "maria", "before-midnight"));
        assert_eq!(
            data.film_notes
                .iter()
                .filter(|note| note.user_id == "maria" && note.film_id == "before-midnight")
                .count(),
            1
        );
    }

    #[test]
    fn repeated_rating_updates_same_note() {
        let mut data = initial_data();
        let before_count = data.film_notes.len();
        set_rating(&mut data, "maria", "before-midnight", Some(3.0));
        let id = find_note(&data, "maria", "before-midnight")
            .unwrap()
            .id
            .clone();
        data.film_notes
            .iter_mut()
            .find(|note| note.id == id)
            .unwrap()
            .updated_at = "2026-01-01T00:00:00Z".to_string();
        set_rating(&mut data, "maria", "before-midnight", Some(5.0));
        assert_eq!(data.film_notes.len(), before_count + 1);
        let note = find_note(&data, "maria", "before-midnight").unwrap();
        assert_eq!(note.id, id);
        assert_eq!(note.rating, Some(5.0));
        assert_eq!(note.updated_at, DEMO_NOW);
    }

    #[test]
    fn clearing_rating_deletes_empty_note_but_keeps_written_or_published() {
        let mut data = initial_data();
        set_rating(&mut data, "maria", "before-midnight", Some(4.0));
        set_rating(&mut data, "maria", "before-midnight", None);
        assert!(find_note(&data, "maria", "before-midnight").is_none());
        assert!(!is_watched(&data, "maria", "before-midnight"));

        // У заметки с текстом оценка снимается, сама заметка остаётся.
        set_rating(&mut data, "maria", "seven", None);
        let seven = find_note(&data, "maria", "seven").unwrap();
        assert_eq!(seven.rating, None);
        assert!(!seven.text.is_empty());
        assert!(is_watched(&data, "maria", "seven"));

        // Опубликованная заметка остаётся даже после снятия оценки.
        set_rating(&mut data, "maria", "sunrise", None);
        let sunrise = find_note(&data, "maria", "sunrise").unwrap();
        assert_eq!(sunrise.rating, None);
        assert!(sunrise.is_published);
    }

    #[test]
    fn watched_adds_film_watch_without_note_and_removes_watchlist() {
        let mut data = initial_data();
        let notes_before = data.film_notes.len();
        toggle_watched(&mut data, "maria", "before-midnight");
        assert!(data
            .film_watches
            .iter()
            .any(|watch| watch.user_id == "maria" && watch.film_id == "before-midnight"));
        assert!(!is_in_watchlist(&data, "maria", "before-midnight"));
        assert_eq!(data.film_notes.len(), notes_before);
        assert!(!data
            .film_notes
            .iter()
            .any(|note| note.user_id == "maria" && note.film_id == "before-midnight"));
        assert!(is_watched(&data, "maria", "before-midnight"));

        toggle_watched(&mut data, "maria", "before-midnight");
        assert!(!data
            .film_watches
            .iter()
            .any(|watch| watch.user_id == "maria" && watch.film_id == "before-midnight"));
        assert!(!is_watched(&data, "maria", "before-midnight"));
    }

    #[test]
    fn watched_keeps_note_and_club_sources() {
        let mut data = initial_data();
        // Фильм из заметки: клик не снимает «Просмотрено» и не создаёт film_watches.
        toggle_watched(&mut data, "maria", "seven");
        assert!(is_watched(&data, "maria", "seven"));
        assert!(!data
            .film_watches
            .iter()
            .any(|watch| watch.user_id == "maria" && watch.film_id == "seven"));

        // Фильм из отметки показа остаётся просмотренным.
        toggle_watched(&mut data, "maria", "after-midnight");
        assert!(is_watched(&data, "maria", "after-midnight"));
    }

    #[test]
    fn watchlist_toggles() {
        let mut data = initial_data();
        toggle_watchlist(&mut data, "maria", "before-midnight");
        assert!(!is_in_watchlist(&data, "maria", "before-midnight"));
        toggle_watchlist(&mut data, "maria", "before-midnight");
        assert!(is_in_watchlist(&data, "maria", "before-midnight"));
        assert_eq!(
            data.watchlist_items
                .iter()
                .filter(|item| item.user_id == "maria" && item.film_id == "before-midnight")
                .count(),
            1
        );
    }

    #[test]
    fn playlist_add_appends_without_duplicates() {
        let mut data = initial_data();
        let before = data
            .playlist_items
            .iter()
            .filter(|item| item.playlist_id == "vechernee-kino")
            .count();
        assert_eq!(before, 3);
        assert_eq!(
            add_film_to_playlist(&mut data, "maria", "vechernee-kino", "drive"),
            PlaylistAdd::Added
        );
        let items: Vec<_> = data
            .playlist_items
            .iter()
            .filter(|item| item.playlist_id == "vechernee-kino")
            .collect();
        assert_eq!(items.len(), 4);
        let last = items.iter().max_by_key(|item| item.position).unwrap();
        assert_eq!(last.position, 4);
        assert_eq!(last.film_id, "drive");
        assert_eq!(last.added_at, DEMO_NOW);
        assert_eq!(
            add_film_to_playlist(&mut data, "maria", "vechernee-kino", "drive"),
            PlaylistAdd::AlreadyPresent
        );
        assert_eq!(
            data.playlist_items
                .iter()
                .filter(|item| item.playlist_id == "vechernee-kino")
                .count(),
            4
        );
        assert_eq!(
            add_film_to_playlist(&mut data, "maria", "doroga-domoy", "drive"),
            PlaylistAdd::NotFound
        );
        assert!(data
            .playlists
            .iter()
            .filter(|playlist| playlist.owner_id == "maria")
            .all(|playlist| playlist.kind == PlaylistKind::User));
    }

    #[test]
    fn free_playlist_limit_is_three() {
        assert!(playlist_limit_reached(SessionRole::Free, 3));
        assert!(playlist_limit_reached(SessionRole::Free, 4));
        assert!(!playlist_limit_reached(SessionRole::Free, 2));
        assert!(!playlist_limit_reached(SessionRole::Paid, 3));
        assert!(!playlist_limit_reached(SessionRole::Host, 3));
        assert!(!playlist_limit_reached(SessionRole::Guest, 3));
    }

    #[test]
    fn published_reviews_include_own_and_others_only_published() {
        let mut data = initial_data();
        let sunrise = published_reviews(&data, "sunrise");
        assert_eq!(sunrise.len(), 2);
        assert_eq!(sunrise[0].user_id, "maria");
        assert_eq!(sunrise[1].user_id, "pavel");

        let seven = published_reviews(&data, "seven");
        assert_eq!(seven.len(), 2);
        assert_eq!(
            seven
                .iter()
                .map(|note| note.user_id.as_str())
                .collect::<Vec<_>>(),
            ["anya", "pavel"]
        );
        assert!(seven.iter().all(|note| note.is_published));

        let sunset = published_reviews(&data, "sunset");
        assert_eq!(
            sunset
                .iter()
                .map(|note| note.user_id.as_str())
                .collect::<Vec<_>>(),
            ["pavel", "anya"]
        );

        // Черновик и мягко удалённый отзыв не показываются.
        data.film_notes.push(FilmNote {
            id: "draft".to_string(),
            user_id: "anya".to_string(),
            film_id: "seven".to_string(),
            watched_on: demo_date(0),
            rating: Some(5.0),
            is_rewatch: false,
            is_liked: false,
            text: "Черновик".to_string(),
            is_published: false,
            created_at: DEMO_NOW.to_string(),
            updated_at: DEMO_NOW.to_string(),
            deleted_at: None,
        });
        data.film_notes
            .iter_mut()
            .find(|note| note.id == "note-seven-pavel")
            .unwrap()
            .deleted_at = Some(DEMO_NOW.to_string());
        let seven = published_reviews(&data, "seven");
        assert_eq!(seven.len(), 1);
        assert_eq!(seven[0].user_id, "anya");
    }

    #[test]
    fn film_without_published_reviews_returns_empty_list() {
        let mut data = initial_data();
        for note in &mut data.film_notes {
            if note.film_id == "before-midnight" {
                note.is_published = false;
            }
        }
        assert!(published_reviews(&data, "before-midnight").is_empty());
        assert!(published_reviews(&data, "unknown").is_empty());
    }
}
