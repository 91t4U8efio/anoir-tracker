//! Правила экрана показа S-09: поиск, шапка, материалы, вкладки и добавление к себе.

use crate::catalogue::deadline_label;
use crate::demo::{
    Club, ClubMaterial, ClubScreening, ClubWatch, DemoData, MaterialKind, ScreeningStatus, DEMO_NOW,
};
use crate::film::review_date_label;
use crate::params::{percent_encode, query_param};

/// Ошибка поиска показа по клубу и идентификатору.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreeningError {
    ClubNotFound,
    ScreeningNotFound,
}

/// Находит клуб по slug и показ этого клуба по id.
pub fn find_screening<'a>(
    data: &'a DemoData,
    slug: &str,
    screening_id: &str,
) -> Result<(&'a Club, &'a ClubScreening), ScreeningError> {
    let club = data
        .clubs
        .iter()
        .find(|club| club.slug == slug)
        .ok_or(ScreeningError::ClubNotFound)?;
    let screening = data
        .club_screenings
        .iter()
        .find(|screening| screening.club_id == club.id && screening.id == screening_id)
        .ok_or(ScreeningError::ScreeningNotFound)?;
    Ok((club, screening))
}

/// Архивный ли показ.
pub fn is_archive(screening: &ClubScreening) -> bool {
    screening.status == ScreeningStatus::Archive
}

/// Подпись срока в шапке показа: «Осталось 14 дней» или «Завершён 23 ноя».
pub fn screening_deadline_text(screening: &ClubScreening) -> String {
    if is_archive(screening) {
        let date = screening
            .deadline_at
            .split('T')
            .next()
            .unwrap_or(&screening.deadline_at);
        format!("Завершён {}", review_date_label(date))
    } else {
        deadline_label(&screening.deadline_at, DEMO_NOW)
    }
}

/// Главный материал показа (единственный с `is_main == true`).
pub fn main_material<'a>(data: &'a DemoData, screening_id: &str) -> Option<&'a ClubMaterial> {
    data.club_materials
        .iter()
        .find(|material| material.screening_id == screening_id && material.is_main)
}

/// Лента «От ведущего»: все неглавные материалы, закреплённые первыми по `pin_order`,
/// затем остальные в порядке данных.
pub fn feed_materials<'a>(data: &'a DemoData, screening_id: &str) -> Vec<&'a ClubMaterial> {
    let mut materials: Vec<&ClubMaterial> = data
        .club_materials
        .iter()
        .filter(|material| material.screening_id == screening_id && !material.is_main)
        .collect();
    materials.sort_by_key(|material| {
        if material.is_pinned {
            material.pin_order.unwrap_or(u32::MAX)
        } else {
            u32::MAX
        }
    });
    materials
}

/// Есть ли у материала внешняя ссылка.
pub fn material_has_url(material: &ClubMaterial) -> bool {
    material
        .url
        .as_deref()
        .is_some_and(|url| !url.trim().is_empty())
}

/// Подпись ссылки главного материала.
pub fn main_material_link_label(kind: MaterialKind, url: Option<&str>) -> &'static str {
    match kind {
        MaterialKind::Stream => {
            if url.is_some_and(|value| value.to_lowercase().contains("twitch")) {
                "Смотреть на Twitch →"
            } else {
                "Смотреть стрим →"
            }
        }
        MaterialKind::Article => "Читать эссе на сайте →",
        MaterialKind::VideoEssay => "Смотреть видео на YouTube →",
        _ => "Открыть материал →",
    }
}

/// Подпись ссылки записи ленты «От ведущего».
pub fn feed_material_link_label(kind: MaterialKind) -> &'static str {
    match kind {
        MaterialKind::Post | MaterialKind::SocialPost => "Открыть ссылку →",
        MaterialKind::Article => "Читать эссе на сайте →",
        MaterialKind::VideoEssay => "Смотреть видео на YouTube →",
        MaterialKind::Stream => "Смотреть стрим →",
    }
}

/// Ссылка «Обсудить» на запись ленты: открывает вкладку «Обсуждение» с корнем `post`.
pub fn discuss_href(slug: &str, screening_id: &str, material_id: &str) -> String {
    format!(
        "/club/{slug}/screenings/{screening_id}?tab=posts&post={}",
        percent_encode(material_id)
    )
}

/// Добавлен ли показ к себе текущим пользователем.
pub fn is_screening_watched(data: &DemoData, user_id: &str, screening_id: &str) -> bool {
    data.club_watches
        .iter()
        .any(|watch| watch.user_id == user_id && watch.screening_id == screening_id)
}

/// Добавляет активный показ к себе: отметка, `watchers_count + 1`, удаление фильма из
/// «Хочу посмотреть». Повторный вызов и архивный показ ничего не меняют.
pub fn add_screening_watch(data: &mut DemoData, user_id: &str, screening_id: &str) -> bool {
    let Some(screening) = data
        .club_screenings
        .iter_mut()
        .find(|screening| screening.id == screening_id)
    else {
        return false;
    };
    if screening.status != ScreeningStatus::Active {
        return false;
    }
    if data
        .club_watches
        .iter()
        .any(|watch| watch.user_id == user_id && watch.screening_id == screening_id)
    {
        return false;
    }
    let film_id = screening.film_id.clone();
    screening.watchers_count = screening.watchers_count.saturating_add(1);
    data.club_watches.push(ClubWatch {
        screening_id: screening_id.to_string(),
        user_id: user_id.to_string(),
        watched_at: DEMO_NOW.to_string(),
    });
    data.watchlist_items
        .retain(|item| !(item.user_id == user_id && item.film_id == film_id));
    true
}

/// Вкладка показа.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreeningTab {
    Host,
    Discussion,
    Questions,
}

impl ScreeningTab {
    /// Вкладка по параметру `?tab=`: `posts` — обсуждение, `questions` — вопросы,
    /// остальное (включая `feed` и отсутствие параметра) — «От ведущего».
    pub fn from_query(search: &str) -> Self {
        match query_param(search, "tab").as_deref() {
            Some("posts") => ScreeningTab::Discussion,
            Some("questions") => ScreeningTab::Questions,
            _ => ScreeningTab::Host,
        }
    }

    /// Подпись вкладки.
    pub fn label(self) -> &'static str {
        match self {
            ScreeningTab::Host => "От ведущего",
            ScreeningTab::Discussion => "Обсуждение",
            ScreeningTab::Questions => "Вопросы",
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use leptos::prelude::untrack;

    use super::*;
    use crate::demo_data::initial_data;
    use crate::store::tests::MemoryStorage;
    use crate::store::DemoStore;
    use crate::store::StorageBackend;

    #[test]
    fn finds_screening_only_in_its_club() {
        let data = initial_data();
        let (club, screening) = find_screening(&data, "kino-club", "active").unwrap();
        assert_eq!(club.slug, "kino-club");
        assert_eq!(screening.film_id, "after-midnight");
        assert_eq!(
            find_screening(&data, "kino-club", "nope").unwrap_err(),
            ScreeningError::ScreeningNotFound
        );
        assert_eq!(
            find_screening(&data, "nope", "active").unwrap_err(),
            ScreeningError::ClubNotFound
        );

        // Чужой показ не находится по клубу.
        let mut data = initial_data();
        data.club_screenings[0].club_id = "other".to_string();
        assert_eq!(
            find_screening(&data, "kino-club", "active").unwrap_err(),
            ScreeningError::ScreeningNotFound
        );
    }

    #[test]
    fn screening_status_and_deadline_labels() {
        let data = initial_data();
        let active = &data.club_screenings[0];
        let archive = data
            .club_screenings
            .iter()
            .find(|screening| screening.id == "seven")
            .unwrap();
        assert!(!is_archive(active));
        assert_eq!(screening_deadline_text(active), "Осталось 14 дней");
        assert!(is_archive(archive));
        assert_eq!(screening_deadline_text(archive), "Завершён 23 ноя");
    }

    #[test]
    fn main_and_feed_materials_are_ordered_and_labelled() {
        let data = initial_data();
        let main = main_material(&data, "active").unwrap();
        assert_eq!(main.id, "material-main");
        assert_eq!(main.title, "Финальное обсуждение на Twitch");
        assert_eq!(
            main_material_link_label(main.kind, main.url.as_deref()),
            "Смотреть на Twitch →"
        );
        assert_eq!(
            main_material_link_label(MaterialKind::Stream, Some("https://youtube.com/x")),
            "Смотреть стрим →"
        );
        assert_eq!(
            main_material_link_label(MaterialKind::Article, None),
            "Читать эссе на сайте →"
        );
        assert_eq!(
            main_material_link_label(MaterialKind::VideoEssay, None),
            "Смотреть видео на YouTube →"
        );
        assert_eq!(
            main_material_link_label(MaterialKind::Post, None),
            "Открыть материал →"
        );

        let feed = feed_materials(&data, "active");
        let ids: Vec<&str> = feed.iter().map(|material| material.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "material-tips",
                "material-city",
                "material-pool",
                "material-light",
                "material-slow"
            ]
        );
        assert!(feed[0].is_pinned && feed[1].is_pinned && feed[2].is_pinned);
        assert!(!feed[3].is_pinned && !feed[4].is_pinned);
        assert_eq!(feed_material_link_label(feed[0].kind), "Открыть ссылку →");
        assert_eq!(
            feed_material_link_label(feed[1].kind),
            "Читать эссе на сайте →"
        );
        assert_eq!(
            feed_material_link_label(feed[2].kind),
            "Смотреть видео на YouTube →"
        );
        assert_eq!(
            feed_material_link_label(MaterialKind::Post),
            "Открыть ссылку →"
        );
        assert_eq!(
            feed_material_link_label(MaterialKind::SocialPost),
            "Открыть ссылку →"
        );
        assert_eq!(
            feed_material_link_label(MaterialKind::Stream),
            "Смотреть стрим →"
        );
        assert!(material_has_url(feed[1]));
        assert!(!material_has_url(feed[0]));
        assert_eq!(
            discuss_href("kino-club", "active", "material-tips"),
            "/club/kino-club/screenings/active?tab=posts&post=material-tips"
        );

        assert!(main_material(&data, "seven").is_none());
        assert!(feed_materials(&data, "seven").is_empty());
    }

    #[test]
    fn pinned_order_follows_pin_order_not_data_order() {
        let mut data = initial_data();
        // Переставим закреплённые в данных и изменим pin_order.
        let city = data
            .club_materials
            .iter_mut()
            .find(|material| material.id == "material-city")
            .unwrap();
        city.pin_order = Some(1);
        let tips = data
            .club_materials
            .iter_mut()
            .find(|material| material.id == "material-tips")
            .unwrap();
        tips.pin_order = Some(3);
        let pool = data
            .club_materials
            .iter_mut()
            .find(|material| material.id == "material-pool")
            .unwrap();
        pool.pin_order = Some(2);
        let ids: Vec<String> = feed_materials(&data, "active")
            .into_iter()
            .map(|material| material.id.clone())
            .collect();
        assert_eq!(
            ids,
            [
                "material-city",
                "material-pool",
                "material-tips",
                "material-light",
                "material-slow"
            ]
        );
    }

    #[test]
    fn tabs_parse_from_query() {
        assert_eq!(ScreeningTab::from_query(""), ScreeningTab::Host);
        assert_eq!(ScreeningTab::from_query("?tab=feed"), ScreeningTab::Host);
        assert_eq!(
            ScreeningTab::from_query("?tab=posts&post=material-tips"),
            ScreeningTab::Discussion
        );
        assert_eq!(
            ScreeningTab::from_query("?tab=questions"),
            ScreeningTab::Questions
        );
        assert_eq!(ScreeningTab::Host.label(), "От ведущего");
        assert_eq!(ScreeningTab::Discussion.label(), "Обсуждение");
        assert_eq!(ScreeningTab::Questions.label(), "Вопросы");
    }

    #[test]
    fn adds_active_screening_once_and_persists() {
        untrack(|| {
            let storage = Arc::new(MemoryStorage::default());
            let store = DemoStore::with_storage(storage.clone());
            // Активный показ уже добавлен Марией.
            assert!(is_screening_watched(
                &store.snapshot().data,
                "maria",
                "active"
            ));
            assert!(!store.add_screening_watch("active"));
            assert_eq!(
                store
                    .snapshot()
                    .data
                    .club_screenings
                    .iter()
                    .find(|screening| screening.id == "active")
                    .unwrap()
                    .watchers_count,
                128
            );

            // Убираем отметку и добавляем снова: +1, watchlist очищается, других записей нет.
            store.update_data(|data| {
                data.club_watches
                    .retain(|watch| watch.screening_id != "active");
                data.club_screenings
                    .iter_mut()
                    .find(|screening| screening.id == "active")
                    .unwrap()
                    .watchers_count = 127;
                // Фильм активного показа был в watchlist_items.
                data.watchlist_items
                    .retain(|item| item.film_id != "after-midnight");
                data.film_watches
                    .retain(|watch| watch.film_id != "after-midnight");
            });
            // Имитируем «Хочу посмотреть» с фильмом показа.
            store.update_data(|data| {
                data.watchlist_items.push(crate::demo::WatchlistItem {
                    user_id: "maria".to_string(),
                    film_id: "after-midnight".to_string(),
                    created_at: DEMO_NOW.to_string(),
                });
            });
            let notes_before = store.snapshot().data.film_notes.len();
            let film_watches_before = store.snapshot().data.film_watches.len();

            assert!(store.add_screening_watch("active"));
            assert!(!store.add_screening_watch("active"));
            let data = store.snapshot().data;
            let screening = data
                .club_screenings
                .iter()
                .find(|screening| screening.id == "active")
                .unwrap();
            assert_eq!(screening.watchers_count, 128);
            let watch = data
                .club_watches
                .iter()
                .find(|watch| watch.screening_id == "active" && watch.user_id == "maria")
                .unwrap();
            assert_eq!(watch.watched_at, DEMO_NOW);
            assert!(!data
                .watchlist_items
                .iter()
                .any(|item| item.user_id == "maria" && item.film_id == "after-midnight"));
            assert_eq!(data.film_notes.len(), notes_before);
            assert_eq!(data.film_watches.len(), film_watches_before);
            assert!(store
                .watched()
                .iter()
                .any(|film| film.id == "after-midnight"));
            assert!(!store
                .watchlist()
                .iter()
                .any(|film| film.id == "after-midnight"));

            // Сохранение в localStorage.
            let reloaded = DemoStore::with_storage(storage.clone());
            let data = reloaded.snapshot().data;
            assert!(data
                .club_watches
                .iter()
                .any(|watch| watch.screening_id == "active" && watch.user_id == "maria"));
            assert_eq!(
                data.club_screenings
                    .iter()
                    .find(|screening| screening.id == "active")
                    .unwrap()
                    .watchers_count,
                128
            );
            assert!(storage.get(crate::store::STORAGE_KEY).is_some());

            // Архив не добавляется.
            assert!(!is_screening_watched(
                &store.snapshot().data,
                "maria",
                "seven"
            ));
            assert!(!store.add_screening_watch("seven"));
            let data = store.snapshot().data;
            assert!(!is_screening_watched(&data, "maria", "seven"));
            assert_eq!(
                data.club_screenings
                    .iter()
                    .find(|screening| screening.id == "seven")
                    .unwrap()
                    .watchers_count,
                164
            );
            assert!(!store.add_screening_watch("nope"));
        });
    }
}
