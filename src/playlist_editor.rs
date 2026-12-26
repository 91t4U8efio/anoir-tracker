//! Правила редактора плейлиста S-14: черновик, создание, обновление,
//! порядок фильмов, публичность и уникальные идентификаторы.

use crate::demo::{DemoData, Playlist, PlaylistItem, PlaylistKind, Visibility, DEMO_NOW};

/// Ошибка пустого названия плейлиста.
pub const TITLE_ERROR: &str = "Введите название плейлиста.";

/// Черновик плейлиста, который переживает выбор фильма в картотеке.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlaylistDraft {
    /// `Some(id)` для существующего плейлиста, `None` для нового.
    pub editing_id: Option<String>,
    pub title: String,
    pub description: String,
    pub cover_film_id: Option<String>,
    pub film_ids: Vec<String>,
    /// Фильм, из листа которого открыт новый плейлист (`/playlists/new?film=`).
    pub from_film_id: Option<String>,
}

impl PlaylistDraft {
    /// Добавляет фильм в конец списка, если его там ещё нет.
    pub fn add_film(&mut self, film_id: &str) {
        if self.film_ids.iter().any(|id| id == film_id) {
            return;
        }
        self.film_ids.push(film_id.to_string());
    }

    /// Действующая обложка: выбранная, если она есть в списке, иначе первый фильм.
    pub fn effective_cover(&self) -> Option<String> {
        effective_cover(self.cover_film_id.clone(), &self.film_ids)
    }
}

/// Выбирает обложку из черновика: выбранный фильм, если он есть в списке, иначе первый.
pub fn effective_cover(cover: Option<String>, film_ids: &[String]) -> Option<String> {
    cover
        .filter(|id| film_ids.iter().any(|film_id| film_id == id))
        .or_else(|| film_ids.first().cloned())
}

/// Проверяет и обрезает название плейлиста.
pub fn validate_title(raw: &str) -> Result<String, &'static str> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        Err(TITLE_ERROR)
    } else {
        Ok(trimmed.to_string())
    }
}

/// Уникальный идентификатор нового плейлиста: `pl-1`, `pl-2`, ...
pub fn unique_playlist_id(data: &DemoData) -> String {
    let mut index = 1;
    loop {
        let candidate = format!("pl-{index}");
        if !data
            .playlists
            .iter()
            .any(|playlist| playlist.id == candidate)
        {
            return candidate;
        }
        index += 1;
    }
}

fn unique_item_id(data: &DemoData, playlist_id: &str, position: u32) -> String {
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

fn dedup_films(film_ids: &[String]) -> Vec<String> {
    let mut result: Vec<String> = Vec::new();
    for film_id in film_ids {
        if !result.iter().any(|existing| existing == film_id) {
            result.push(film_id.clone());
        }
    }
    result
}

fn new_item(data: &DemoData, playlist_id: &str, film_id: &str, position: u32) -> PlaylistItem {
    PlaylistItem {
        id: unique_item_id(data, playlist_id, position),
        playlist_id: playlist_id.to_string(),
        film_id: film_id.to_string(),
        position,
        note: String::new(),
        recommendation: String::new(),
        added_at: DEMO_NOW.to_string(),
    }
}

/// Создаёт новый приватный плейлист пользователя и его элементы.
/// Возвращает идентификатор созданного плейлиста.
pub fn create_playlist(
    data: &mut DemoData,
    owner_id: &str,
    draft: &PlaylistDraft,
) -> Result<String, &'static str> {
    let title = validate_title(&draft.title)?;
    let id = unique_playlist_id(data);
    let film_ids = dedup_films(&draft.film_ids);
    let cover = effective_cover(draft.cover_film_id.clone(), &film_ids);
    data.playlists.push(Playlist {
        id: id.clone(),
        owner_id: owner_id.to_string(),
        kind: PlaylistKind::User,
        title,
        description: draft.description.clone(),
        canvas: None,
        visibility: Visibility::Private,
        cover_film_id: cover,
        created_at: DEMO_NOW.to_string(),
        updated_at: DEMO_NOW.to_string(),
        followers_count: 0,
    });
    for (index, film_id) in film_ids.iter().enumerate() {
        let position = index as u32 + 1;
        let item = new_item(data, &id, film_id, position);
        data.playlist_items.push(item);
    }
    Ok(id)
}

/// Обновляет свой плейлист: поля, обложку, состав и порядок фильмов.
///
/// Существующие элементы сохраняют `id` и `added_at`, удалённые удаляются,
/// новые получают `added_at = DEMO_NOW`. Позиции всегда идут 1..N.
pub fn update_playlist(
    data: &mut DemoData,
    owner_id: &str,
    playlist_id: &str,
    draft: &PlaylistDraft,
) -> Result<(), &'static str> {
    let title = validate_title(&draft.title)?;
    let is_own = data.playlists.iter().any(|playlist| {
        playlist.id == playlist_id
            && playlist.owner_id == owner_id
            && playlist.kind == PlaylistKind::User
    });
    if !is_own {
        return Err("Плейлист не найден.");
    }
    let film_ids = dedup_films(&draft.film_ids);
    let cover = effective_cover(draft.cover_film_id.clone(), &film_ids);
    let existing: Vec<PlaylistItem> = data
        .playlist_items
        .iter()
        .filter(|item| item.playlist_id == playlist_id)
        .cloned()
        .collect();
    data.playlist_items
        .retain(|item| item.playlist_id != playlist_id);

    if let Some(playlist) = data
        .playlists
        .iter_mut()
        .find(|playlist| playlist.id == playlist_id)
    {
        playlist.title = title;
        playlist.description = draft.description.clone();
        playlist.cover_film_id = cover;
        playlist.updated_at = DEMO_NOW.to_string();
    }

    for (index, film_id) in film_ids.iter().enumerate() {
        let position = index as u32 + 1;
        let mut item = existing
            .iter()
            .find(|item| item.film_id == *film_id)
            .cloned()
            .unwrap_or_else(|| new_item(data, playlist_id, film_id, position));
        item.position = position;
        data.playlist_items.push(item);
    }
    Ok(())
}

/// Меняет видимость своего плейлиста и сохраняет время обновления.
pub fn set_playlist_visibility(
    data: &mut DemoData,
    owner_id: &str,
    playlist_id: &str,
    is_public: bool,
) -> bool {
    let Some(playlist) = data.playlists.iter_mut().find(|playlist| {
        playlist.id == playlist_id
            && playlist.owner_id == owner_id
            && playlist.kind == PlaylistKind::User
    }) else {
        return false;
    };
    playlist.visibility = if is_public {
        Visibility::Public
    } else {
        Visibility::Private
    };
    playlist.updated_at = DEMO_NOW.to_string();
    true
}

/// Переставляет фильм с позиции `from` на позицию `to`.
/// Возвращает `false`, если индексы вне списка или совпадают.
pub fn move_film(film_ids: &mut Vec<String>, from: usize, to: usize) -> bool {
    let len = film_ids.len();
    if from >= len || to >= len || from == to {
        return false;
    }
    let film = film_ids.remove(from);
    film_ids.insert(to, film);
    true
}

/// Похож ли путь на редактор плейлиста (`/playlists/new` или `/playlists/<id>/edit`).
pub fn is_editor_path(path: &str) -> bool {
    let path = path.split(['?', '#']).next().unwrap_or("");
    path == "/playlists/new" || (path.starts_with("/playlists/") && path.ends_with("/edit"))
}

/// Идентификатор редактируемого плейлиста из пути `/playlists/<id>/edit`.
pub fn edit_id_from_path(path: &str) -> Option<String> {
    let path = path.split(['?', '#']).next().unwrap_or("");
    let rest = path.strip_prefix("/playlists/")?.strip_suffix("/edit")?;
    if rest.is_empty() || rest.contains('/') {
        None
    } else {
        Some(rest.to_string())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};

    use leptos::prelude::untrack;

    use super::*;
    use crate::demo_data::initial_data;
    use crate::store::{DemoStore, StorageBackend};

    #[derive(Default)]
    struct MemoryStorage {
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

    fn draft(title: &str, films: &[&str], cover: Option<&str>) -> PlaylistDraft {
        PlaylistDraft {
            editing_id: None,
            title: title.to_string(),
            description: "Описание".to_string(),
            cover_film_id: cover.map(str::to_string),
            film_ids: films.iter().map(|id| id.to_string()).collect(),
            from_film_id: None,
        }
    }

    #[test]
    fn title_validation_trims_and_rejects_spaces() {
        assert_eq!(validate_title("  "), Err(TITLE_ERROR));
        assert_eq!(validate_title(""), Err(TITLE_ERROR));
        assert_eq!(validate_title("  Вечер  "), Ok("Вечер".to_string()));
    }

    #[test]
    fn draft_deduplicates_and_defaults_cover_to_first_film() {
        let mut draft = draft("", &[], None);
        draft.add_film("seven");
        draft.add_film("seven");
        draft.add_film("drive");
        assert_eq!(draft.film_ids, ["seven", "drive"]);
        assert_eq!(draft.effective_cover().as_deref(), Some("seven"));
        draft.cover_film_id = Some("drive".to_string());
        assert_eq!(draft.effective_cover().as_deref(), Some("drive"));
        draft.cover_film_id = Some("zodiac".to_string());
        assert_eq!(draft.effective_cover().as_deref(), Some("seven"));
    }

    #[test]
    fn creates_new_private_playlist_with_unique_id_and_items() {
        let mut data = initial_data();
        let id = create_playlist(
            &mut data,
            "maria",
            &draft("  Новый список  ", &["seven", "drive", "seven"], None),
        )
        .unwrap();
        assert_eq!(id, "pl-1");
        let playlist = data.playlists.iter().find(|p| p.id == id).unwrap();
        assert_eq!(playlist.owner_id, "maria");
        assert_eq!(playlist.kind, PlaylistKind::User);
        assert_eq!(playlist.visibility, Visibility::Private);
        assert_eq!(playlist.title, "Новый список");
        assert_eq!(playlist.description, "Описание");
        assert_eq!(playlist.cover_film_id.as_deref(), Some("seven"));
        assert_eq!(playlist.created_at, DEMO_NOW);
        assert_eq!(playlist.updated_at, DEMO_NOW);
        assert_eq!(playlist.followers_count, 0);
        let items: Vec<_> = data
            .playlist_items
            .iter()
            .filter(|item| item.playlist_id == id)
            .collect();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].film_id, "seven");
        assert_eq!(items[0].position, 1);
        assert_eq!(items[1].film_id, "drive");
        assert_eq!(items[1].position, 2);
        assert!(items.iter().all(|item| item.added_at == DEMO_NOW
            && item.note.is_empty()
            && item.recommendation.is_empty()));
        assert_ne!(items[0].id, items[1].id);

        let second = create_playlist(&mut data, "maria", &draft("Второй", &[], None)).unwrap();
        assert_eq!(second, "pl-2");
        let empty = data.playlists.iter().find(|p| p.id == second).unwrap();
        assert_eq!(empty.cover_film_id, None);
    }

    #[test]
    fn empty_title_does_not_create_playlist() {
        let mut data = initial_data();
        let before = data.playlists.len();
        assert_eq!(
            create_playlist(&mut data, "maria", &draft("   ", &["seven"], None)),
            Err(TITLE_ERROR)
        );
        assert_eq!(data.playlists.len(), before);
    }

    #[test]
    fn update_preserves_existing_items_and_saves_new_order() {
        let mut data = initial_data();
        let existing_created_at = data
            .playlists
            .iter()
            .find(|p| p.id == "vechernee-kino")
            .unwrap()
            .created_at
            .clone();
        let existing: Vec<PlaylistItem> = data
            .playlist_items
            .iter()
            .filter(|item| item.playlist_id == "vechernee-kino")
            .cloned()
            .collect();
        let mut updated = draft(
            "  Новое имя ",
            &["sunset", "seven", "sunrise"],
            Some("seven"),
        );
        updated.description = "Новое описание".to_string();
        update_playlist(&mut data, "maria", "vechernee-kino", &updated).unwrap();
        let playlist = data
            .playlists
            .iter()
            .find(|p| p.id == "vechernee-kino")
            .unwrap();
        assert_eq!(playlist.title, "Новое имя");
        assert_eq!(playlist.description, "Новое описание");
        assert_eq!(playlist.cover_film_id.as_deref(), Some("seven"));
        assert_eq!(playlist.updated_at, DEMO_NOW);
        assert_eq!(playlist.created_at, existing_created_at);
        let items: Vec<_> = data
            .playlist_items
            .iter()
            .filter(|item| item.playlist_id == "vechernee-kino")
            .collect();
        assert_eq!(
            items.iter().map(|i| i.film_id.as_str()).collect::<Vec<_>>(),
            ["sunset", "seven", "sunrise"]
        );
        assert_eq!(
            items.iter().map(|i| i.position).collect::<Vec<_>>(),
            [1, 2, 3]
        );
        let sunset = items.iter().find(|i| i.film_id == "sunset").unwrap();
        let old_sunset = existing.iter().find(|i| i.film_id == "sunset").unwrap();
        assert_eq!(sunset.id, old_sunset.id);
        assert_eq!(sunset.added_at, old_sunset.added_at);
        let sunrise = items.iter().find(|i| i.film_id == "sunrise").unwrap();
        let old_sunrise = existing.iter().find(|i| i.film_id == "sunrise").unwrap();
        assert_eq!(sunrise.id, old_sunrise.id);
        assert_eq!(sunrise.added_at, old_sunrise.added_at);
        let seven = items.iter().find(|i| i.film_id == "seven").unwrap();
        assert_eq!(seven.added_at, DEMO_NOW);
        assert!(!existing.iter().any(|i| i.film_id == "seven"));
        assert!(!items.iter().any(|i| i.film_id == "before-midnight"));
        assert_eq!(
            data.playlist_items
                .iter()
                .filter(|i| i.id == seven.id)
                .count(),
            1
        );
    }

    #[test]
    fn update_rejects_foreign_or_missing_playlist() {
        let mut data = initial_data();
        let before = data.clone();
        assert_eq!(
            update_playlist(
                &mut data,
                "maria",
                "doroga-domoy",
                &draft("Чужой", &[], None)
            ),
            Err("Плейлист не найден.")
        );
        assert_eq!(
            update_playlist(&mut data, "maria", "missing", &draft("Нет", &[], None)),
            Err("Плейлист не найден.")
        );
        assert_eq!(data.playlists, before.playlists);
        assert_eq!(data.playlist_items, before.playlist_items);
    }

    #[test]
    fn move_film_reorders_and_ignores_bad_indices() {
        let mut ids = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        assert!(move_film(&mut ids, 2, 0));
        assert_eq!(ids, ["c", "a", "b"]);
        assert!(move_film(&mut ids, 0, 2));
        assert_eq!(ids, ["a", "b", "c"]);
        assert!(!move_film(&mut ids, 1, 1));
        assert!(!move_film(&mut ids, 3, 0));
        assert!(!move_film(&mut ids, 0, 3));
        assert_eq!(ids, ["a", "b", "c"]);
    }

    #[test]
    fn store_playlist_methods_persist_to_storage() {
        untrack(|| {
            let storage = Arc::new(MemoryStorage::default());
            let store = DemoStore::with_storage(storage.clone());
            let draft = draft("Поездка", &["drive", "seven"], Some("seven"));
            let id = store.create_playlist(&draft).unwrap();
            assert_eq!(id, "pl-1");
            assert!(store.is_own_playlist(&id));
            assert_eq!(store.playlist_items(&id).len(), 2);

            assert!(store.set_playlist_visibility(&id, true));
            assert_eq!(store.playlist(&id).unwrap().visibility, Visibility::Public);
            assert!(!store.set_playlist_visibility("doroga-domoy", true));
            assert_eq!(
                store.playlist("doroga-domoy").unwrap().visibility,
                Visibility::Public
            );
            assert!(!store.set_playlist_visibility("missing", true));

            let mut edit = draft;
            edit.editing_id = Some(id.clone());
            edit.title = "Поездка 2".to_string();
            edit.film_ids = vec!["seven".to_string(), "zodiac".to_string()];
            store.update_playlist(&id, &edit).unwrap();

            let reloaded = DemoStore::with_storage(storage.clone());
            let playlist = reloaded.playlist(&id).unwrap();
            assert_eq!(playlist.title, "Поездка 2");
            assert_eq!(playlist.visibility, Visibility::Public);
            assert_eq!(playlist.cover_film_id.as_deref(), Some("seven"));
            assert_eq!(
                reloaded
                    .playlist_items(&id)
                    .iter()
                    .map(|item| item.film_id.as_str())
                    .collect::<Vec<_>>(),
                ["seven", "zodiac"]
            );

            assert!(reloaded.delete_playlist(&id));
            assert!(reloaded.playlist(&id).is_none());
            assert!(reloaded.playlist_items(&id).is_empty());
            let after_delete = DemoStore::with_storage(storage);
            assert!(after_delete.playlist(&id).is_none());
            assert!(after_delete.playlist_items(&id).is_empty());
        });
    }

    #[test]
    fn editor_paths_are_recognized() {
        assert!(is_editor_path("/playlists/new"));
        assert!(is_editor_path("/playlists/vechernee-kino/edit"));
        assert!(!is_editor_path("/playlists"));
        assert!(!is_editor_path("/playlists/vechernee-kino"));
        assert_eq!(
            edit_id_from_path("/playlists/vechernee-kino/edit"),
            Some("vechernee-kino".to_string())
        );
        assert_eq!(edit_id_from_path("/playlists/new"), None);
        assert_eq!(edit_id_from_path("/playlists/a/b/edit"), None);
    }
}
