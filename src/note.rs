//! Заметки S-15, S-16, S-17: даты, лента, черновик и изменения в данных демо.

use crate::demo::{demo_date, DemoData, FilmNote, DEMO_NOW};
use crate::film::{find_note, unique_note_id};

/// Размер одной порции бесконечной ленты заметок.
pub const FEED_PAGE_SIZE: usize = 5;

/// Родительный падеж месяца (1..=12) для заголовка дня.
pub fn month_genitive(month: u32) -> Option<&'static str> {
    const MONTHS: [&str; 12] = [
        "января",
        "февраля",
        "марта",
        "апреля",
        "мая",
        "июня",
        "июля",
        "августа",
        "сентября",
        "октября",
        "ноября",
        "декабря",
    ];
    month
        .checked_sub(1)
        .and_then(|index| MONTHS.get(index as usize).copied())
}

/// Заголовок дня заметок: `12 декабря`, `8 декабря`, `28 ноября`.
pub fn note_day_label(watched_on: &str) -> String {
    let mut parts = watched_on.split('-');
    let (_year, month, day) = match (
        parts.next().and_then(|value| value.parse::<i32>().ok()),
        parts.next().and_then(|value| value.parse::<u32>().ok()),
        parts.next().and_then(|value| value.parse::<u32>().ok()),
    ) {
        (Some(year), Some(month), Some(day)) => (year, month, day),
        _ => return watched_on.to_string(),
    };
    match month_genitive(month) {
        Some(name) if day > 0 => format!("{day} {name}"),
        _ => watched_on.to_string(),
    }
}

/// Проверяет обязательный фильм формы заметки.
pub fn require_film(film_id: Option<&str>) -> Result<&str, &'static str> {
    match film_id {
        Some(id) if !id.trim().is_empty() => Ok(id),
        _ => Err("Выберите фильм."),
    }
}

/// Группа заметок за один день просмотра.
#[derive(Debug, Clone, PartialEq)]
pub struct NoteDayGroup {
    pub date: String,
    pub label: String,
    pub notes: Vec<FilmNote>,
}

/// Группирует заметки по `watched_on`, сохраняя порядок входа (новые сверху).
pub fn group_notes_by_day(notes: &[FilmNote]) -> Vec<NoteDayGroup> {
    let mut groups: Vec<NoteDayGroup> = Vec::new();
    for note in notes {
        if let Some(last) = groups.last_mut() {
            if last.date == note.watched_on {
                last.notes.push(note.clone());
                continue;
            }
        }
        groups.push(NoteDayGroup {
            date: note.watched_on.clone(),
            label: note_day_label(&note.watched_on),
            notes: vec![note.clone()],
        });
    }
    groups
}

/// Начальная порция ленты: не больше пяти записей.
pub fn initial_feed_limit(total: usize) -> usize {
    total.min(FEED_PAGE_SIZE)
}

/// Следующая порция ленты после прокрутки: ещё пять записей, не больше общего числа.
pub fn load_more_limit(current: usize, total: usize) -> usize {
    current.saturating_add(FEED_PAGE_SIZE).min(total)
}

/// Записи ленты, попавшие в видимую порцию.
pub fn feed_slice(notes: &[FilmNote], limit: usize) -> &[FilmNote] {
    let end = limit.min(notes.len());
    &notes[..end]
}

/// Черновик новой заметки, который переживает выбор фильма в картотеке.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NoteDraft {
    pub text: String,
    pub rating: Option<f32>,
}

/// Создаёт заметку к фильму или обновляет уже существующую заметку пользователя.
///
/// При обновлении сохраняются `watched_on`, `created_at` и публикация;
/// при создании `watched_on = demo_date(0)`. Фильм убирается из «Хочу посмотреть».
pub fn save_note(
    data: &mut DemoData,
    user_id: &str,
    film_id: &str,
    rating: Option<f32>,
    text: &str,
) -> String {
    let existing = data.film_notes.iter().position(|note| {
        note.user_id == user_id && note.film_id == film_id && note.deleted_at.is_none()
    });
    let id = match existing {
        Some(index) => {
            let note = &mut data.film_notes[index];
            note.rating = rating;
            note.text = text.to_string();
            note.updated_at = DEMO_NOW.to_string();
            note.id.clone()
        }
        None => {
            let id = unique_note_id(data, user_id, film_id);
            data.film_notes.push(FilmNote {
                id: id.clone(),
                user_id: user_id.to_string(),
                film_id: film_id.to_string(),
                watched_on: demo_date(0),
                rating,
                is_rewatch: false,
                is_liked: false,
                text: text.to_string(),
                is_published: false,
                created_at: DEMO_NOW.to_string(),
                updated_at: DEMO_NOW.to_string(),
                deleted_at: None,
            });
            id
        }
    };
    data.watchlist_items
        .retain(|item| !(item.user_id == user_id && item.film_id == film_id));
    id
}

/// Обновляет оценку и текст существующей заметки пользователя.
pub fn update_note(
    data: &mut DemoData,
    user_id: &str,
    note_id: &str,
    rating: Option<f32>,
    text: &str,
) -> bool {
    let Some(note) = data
        .film_notes
        .iter_mut()
        .find(|note| note.id == note_id && note.user_id == user_id && note.deleted_at.is_none())
    else {
        return false;
    };
    note.rating = rating;
    note.text = text.to_string();
    note.updated_at = DEMO_NOW.to_string();
    true
}

/// Меняет публикацию своей заметки.
pub fn set_note_published(
    data: &mut DemoData,
    user_id: &str,
    note_id: &str,
    is_published: bool,
) -> bool {
    let Some(note) = data
        .film_notes
        .iter_mut()
        .find(|note| note.id == note_id && note.user_id == user_id && note.deleted_at.is_none())
    else {
        return false;
    };
    note.is_published = is_published;
    note.updated_at = DEMO_NOW.to_string();
    true
}

/// Мягко удаляет свою заметку: она пропадает из ленты, отзывов и «Просмотренных».
pub fn delete_note(data: &mut DemoData, user_id: &str, note_id: &str) -> bool {
    let Some(note) = data
        .film_notes
        .iter_mut()
        .find(|note| note.id == note_id && note.user_id == user_id && note.deleted_at.is_none())
    else {
        return false;
    };
    note.deleted_at = Some(DEMO_NOW.to_string());
    note.updated_at = DEMO_NOW.to_string();
    true
}

/// Заметка пользователя к фильму с подставленной оценкой, если она есть.
pub fn existing_rating(data: &DemoData, user_id: &str, film_id: &str) -> Option<f32> {
    find_note(data, user_id, film_id).and_then(|note| note.rating)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo_data::initial_data;
    use crate::film::{is_watched, published_reviews, set_rating};
    use crate::store::{DemoStore, StorageBackend, STORAGE_KEY};
    use std::sync::Arc;

    #[test]
    fn all_months_have_genitive_names() {
        let expected = [
            "января",
            "февраля",
            "марта",
            "апреля",
            "мая",
            "июня",
            "июля",
            "августа",
            "сентября",
            "октября",
            "ноября",
            "декабря",
        ];
        for (index, name) in expected.iter().enumerate() {
            assert_eq!(month_genitive(index as u32 + 1), Some(*name));
        }
        assert_eq!(month_genitive(0), None);
        assert_eq!(month_genitive(13), None);
    }

    #[test]
    fn formats_note_day_labels_like_mockups() {
        assert_eq!(note_day_label("2026-12-12"), "12 декабря");
        assert_eq!(note_day_label("2026-12-08"), "8 декабря");
        assert_eq!(note_day_label("2026-12-03"), "3 декабря");
        assert_eq!(note_day_label("2026-11-28"), "28 ноября");
        assert_eq!(note_day_label("2026-01-01"), "1 января");
        assert_eq!(note_day_label("2026-05-09"), "9 мая");
        assert_eq!(note_day_label("bad"), "bad");
    }

    #[test]
    fn groups_notes_by_day_in_order() {
        let mut data = initial_data();
        let mut note = data.film_notes[0].clone();
        note.id = "extra-same-day".to_string();
        note.watched_on = "2026-12-12".to_string();
        data.film_notes.push(note);

        let mut store_notes: Vec<_> = data
            .film_notes
            .into_iter()
            .filter(|note| note.user_id == "maria" && note.deleted_at.is_none())
            .collect();
        store_notes.sort_by(|a, b| {
            b.watched_on
                .cmp(&a.watched_on)
                .then_with(|| b.created_at.cmp(&a.created_at))
        });
        let groups = group_notes_by_day(&store_notes);
        let labels: Vec<_> = groups.iter().map(|group| group.label.as_str()).collect();
        assert_eq!(
            labels,
            ["12 декабря", "8 декабря", "3 декабря", "28 ноября"]
        );
        assert_eq!(groups[0].notes.len(), 2);
        assert!(groups[0]
            .notes
            .iter()
            .all(|note| note.watched_on == "2026-12-12"));
    }

    #[test]
    fn feed_portions_start_at_five_and_load_five_more() {
        assert_eq!(initial_feed_limit(0), 0);
        assert_eq!(initial_feed_limit(4), 4);
        assert_eq!(initial_feed_limit(5), 5);
        assert_eq!(initial_feed_limit(12), 5);
        assert_eq!(load_more_limit(5, 12), 10);
        assert_eq!(load_more_limit(10, 12), 12);
        assert_eq!(load_more_limit(10, 10), 10);
        let mut data = initial_data();
        while data
            .film_notes
            .iter()
            .filter(|note| note.user_id == "maria")
            .count()
            < 7
        {
            let index = data.film_notes.len();
            let mut note = data.film_notes[0].clone();
            note.id = format!("note-extra-{index}");
            data.film_notes.push(note);
        }
        let notes: Vec<_> = data
            .film_notes
            .into_iter()
            .filter(|note| note.user_id == "maria")
            .collect();
        assert_eq!(feed_slice(&notes, initial_feed_limit(notes.len())).len(), 5);
        assert_eq!(feed_slice(&notes, load_more_limit(5, notes.len())).len(), 7);
    }

    #[test]
    fn new_note_gets_demo_date_and_removes_watchlist() {
        let mut data = initial_data();
        assert_eq!(require_film(None), Err("Выберите фильм."));
        assert_eq!(require_film(Some("  ")), Err("Выберите фильм."));
        assert_eq!(require_film(Some("zodiac")), Ok("zodiac"));
        assert!(data
            .watchlist_items
            .iter()
            .any(|item| item.user_id == "maria" && item.film_id == "zodiac"));

        let id = save_note(&mut data, "maria", "zodiac", Some(4.5), "Текст");
        assert_eq!(id, "note-maria-zodiac");
        let note = find_note(&data, "maria", "zodiac").unwrap();
        assert_eq!(note.watched_on, demo_date(0));
        assert_eq!(note.rating, Some(4.5));
        assert_eq!(note.text, "Текст");
        assert!(!note.is_published);
        assert_eq!(note.created_at, DEMO_NOW);
        assert_eq!(note.updated_at, DEMO_NOW);
        assert!(!data
            .watchlist_items
            .iter()
            .any(|item| item.user_id == "maria" && item.film_id == "zodiac"));
        assert!(is_watched(&data, "maria", "zodiac"));
    }

    #[test]
    fn saving_existing_note_updates_without_duplicate() {
        let mut data = initial_data();
        let before = data
            .film_notes
            .iter()
            .filter(|note| note.user_id == "maria" && note.film_id == "sunrise")
            .count();
        data.film_notes
            .iter_mut()
            .find(|note| note.id == "note-sunrise")
            .unwrap()
            .watched_on = "2026-12-12".to_string();
        let created = data
            .film_notes
            .iter()
            .find(|note| note.id == "note-sunrise")
            .unwrap()
            .created_at
            .clone();

        let id = save_note(&mut data, "maria", "sunrise", Some(5.0), "Новый текст");
        assert_eq!(id, "note-sunrise");
        assert_eq!(
            data.film_notes
                .iter()
                .filter(|note| note.user_id == "maria" && note.film_id == "sunrise")
                .count(),
            before
        );
        let note = find_note(&data, "maria", "sunrise").unwrap();
        assert_eq!(note.watched_on, "2026-12-12");
        assert_eq!(note.created_at, created);
        assert_eq!(note.updated_at, DEMO_NOW);
        assert_eq!(note.rating, Some(5.0));
        assert_eq!(note.text, "Новый текст");
        assert!(
            note.is_published,
            "публикация существующей заметки сохраняется"
        );
    }

    #[test]
    fn update_note_allows_empty_text_and_keeps_watched_on() {
        let mut data = initial_data();
        assert!(update_note(&mut data, "maria", "note-sunrise", None, ""));
        let note = find_note(&data, "maria", "sunrise").unwrap();
        assert_eq!(note.rating, None);
        assert_eq!(note.text, "");
        assert_eq!(note.watched_on, demo_date(-13));
        assert_eq!(note.updated_at, DEMO_NOW);
        assert!(!update_note(
            &mut data,
            "maria",
            "note-seven-anya",
            None,
            ""
        ));
        assert!(!update_note(&mut data, "maria", "missing", None, ""));
    }

    #[test]
    fn publishing_changes_reviews_and_back() {
        let mut data = initial_data();
        assert_eq!(published_reviews(&data, "seven").len(), 2);
        assert!(set_note_published(&mut data, "maria", "note-seven", true));
        let reviews = published_reviews(&data, "seven");
        assert_eq!(reviews.len(), 3);
        assert!(reviews.iter().any(|note| note.id == "note-seven"));
        assert!(set_note_published(&mut data, "maria", "note-seven", false));
        assert_eq!(published_reviews(&data, "seven").len(), 2);
        assert!(!set_note_published(
            &mut data,
            "maria",
            "note-seven-anya",
            true
        ));
    }

    #[test]
    fn deleting_note_affects_watched_and_reviews() {
        let mut data = initial_data();
        assert!(is_watched(&data, "maria", "sunrise"));
        assert!(published_reviews(&data, "sunrise")
            .iter()
            .any(|note| note.id == "note-sunrise"));
        assert!(delete_note(&mut data, "maria", "note-sunrise"));
        assert!(find_note(&data, "maria", "sunrise").is_none());
        assert!(!is_watched(&data, "maria", "sunrise"));
        assert!(!published_reviews(&data, "sunrise")
            .iter()
            .any(|note| note.id == "note-sunrise"));

        // Фильм из заметки и отметки показа остаётся просмотренным.
        assert!(delete_note(&mut data, "maria", "note-after-midnight"));
        assert!(is_watched(&data, "maria", "after-midnight"));
        assert!(!delete_note(&mut data, "maria", "note-seven-anya"));
        assert!(!delete_note(&mut data, "maria", "note-sunrise"));
    }

    #[test]
    fn store_note_methods_persist_to_storage() {
        use crate::store::tests::MemoryStorage;
        leptos::prelude::untrack(|| {
            let storage = Arc::new(MemoryStorage::default());
            let store = DemoStore::with_storage(storage.clone());
            let id = store.save_note("zodiac", Some(4.5), "Заметка");
            assert_eq!(id, "note-maria-zodiac");
            assert!(store.own_note(&id).is_some());
            assert!(!store.is_in_watchlist("zodiac"));
            assert!(store.update_note(&id, Some(5.0), "Правка"));
            assert!(store.set_note_published(&id, true));
            assert_eq!(store.film_reviews("zodiac").len(), 3);
            assert!(storage.get(STORAGE_KEY).unwrap().contains("Правка"));
            assert!(store.delete_note(&id));
            assert!(store.own_note(&id).is_none());
            assert_eq!(store.film_reviews("zodiac").len(), 2);

            // Заметка из оценки на карточке фильма тоже сохраняется через S-16.
            let store2 = DemoStore::with_storage(storage.clone());
            let rating = store2
                .note_for_film("before-midnight")
                .and_then(|note| note.rating);
            assert_eq!(rating, None);
            let mut data = store2.data();
            set_rating(&mut data, "maria", "before-midnight", Some(4.0));
            let note = data
                .film_notes
                .iter()
                .find(|note| note.user_id == "maria" && note.film_id == "before-midnight")
                .unwrap();
            assert_eq!(note.watched_on, demo_date(0));
        });
    }
}
