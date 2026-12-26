//! Модель ленты S-04 `/feed`: карточки, режимы «Моё» и «Платформа», фильтры и порции.

use crate::demo::{
    demo_datetime, DemoData, Film, MaterialKind, PlaylistKind, UserRole, Visibility, DEMO_NOW,
};
use crate::film::review_date_label;
use crate::shelf_page::plural_new_films;
use crate::store::{DemoStore, CURRENT_USER_ID};

/// Размер одной порции бесконечной ленты.
pub const FEED_PAGE_SIZE: usize = 20;
/// Глубина окна для режима «Платформа» и обновлений ведущего.
pub const RECENT_DAYS: i32 = 30;
/// Предел длины фрагмента отзыва.
pub const REVIEW_EXCERPT_LIMIT: usize = 140;

/// Режим ленты.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeedMode {
    Mine,
    Platform,
}

/// Фильтр типов карточек.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeedFilter {
    All,
    Clubs,
    Collections,
    Reviews,
}

/// Вид события внутри блока клуба.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClubEventKind {
    HostPost,
    Message,
    Question,
    Announcement,
    Material,
}

/// Событие блока клуба.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClubEvent {
    pub kind: ClubEventKind,
    pub date: String,
    pub meta: String,
    pub text: String,
    pub href: String,
}

/// Блок показа клуба.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClubBlock {
    pub club_id: String,
    pub club_slug: String,
    pub club_title: String,
    pub bg_preset: String,
    pub screening_id: String,
    pub film_title: String,
    pub host_initial: String,
    pub events: Vec<ClubEvent>,
}

impl ClubBlock {
    /// Ссылка «Открыть →» на показ.
    pub fn href(&self) -> String {
        format!("/club/{}/screenings/{}", self.club_slug, self.screening_id)
    }
}

/// Событие блока ведущего.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostEvent {
    pub date: String,
    pub text: String,
    pub href: String,
}

/// Блок общих обновлений ведущего.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostBlock {
    pub influencer_id: String,
    pub slug: String,
    pub name: String,
    pub avatar_url: Option<String>,
    pub events: Vec<HostEvent>,
}

/// Карточка обновления подборки или плейлиста.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaylistUpdate {
    pub playlist_id: String,
    pub kind: PlaylistKind,
    pub title: String,
    pub eyebrow: String,
    pub new_count: usize,
    pub films: Vec<Film>,
}

/// Карточка отзыва.
#[derive(Debug, Clone, PartialEq)]
pub struct ReviewCard {
    pub note_id: String,
    pub author: String,
    pub film_id: String,
    pub film_title: String,
    pub rating: Option<f32>,
    pub text: String,
    pub date: String,
}

/// Карточка ленты в порядке показа.
#[derive(Debug, Clone, PartialEq)]
pub enum FeedCard {
    Club(ClubBlock),
    Host(HostBlock),
    Playlist(PlaylistUpdate),
    Review(ReviewCard),
}

/// Метка новых фильмов для карточки подборки или плейлиста.
pub fn playlist_update_eyebrow(kind: PlaylistKind, count: usize) -> String {
    let prefix = match kind {
        PlaylistKind::Curated => "Подборка",
        PlaylistKind::User => "Плейлист",
    };
    if count == 1 {
        format!("{prefix} · новый фильм")
    } else {
        format!("{prefix} · {count} {}", plural_new_films(count))
    }
}

/// Фрагмент текста отзыва: обрезка до 140 символов с многоточием.
pub fn review_excerpt(text: &str) -> String {
    let trimmed = text.trim();
    if trimmed.chars().count() > REVIEW_EXCERPT_LIMIT {
        let mut excerpt: String = trimmed.chars().take(REVIEW_EXCERPT_LIMIT).collect();
        excerpt.push('…');
        excerpt
    } else {
        trimmed.to_string()
    }
}

/// Начальная порция бесконечной ленты: не больше 20 карточек.
pub fn initial_limit(total: usize) -> usize {
    total.min(FEED_PAGE_SIZE)
}

/// Следующая порция после прокрутки: ещё 20 карточек, не больше общего числа.
pub fn load_more_limit(current: usize, total: usize) -> usize {
    current.saturating_add(FEED_PAGE_SIZE).min(total)
}

/// Видимая порция карточек.
pub fn feed_slice(cards: &[FeedCard], limit: usize) -> &[FeedCard] {
    let end = limit.min(cards.len());
    &cards[..end]
}

/// Применяет фильтр типов к уже собранным карточкам.
pub fn filter_cards(cards: &[FeedCard], filter: FeedFilter) -> Vec<FeedCard> {
    cards
        .iter()
        .filter(|card| match filter {
            FeedFilter::All => true,
            FeedFilter::Clubs => matches!(card, FeedCard::Club(_) | FeedCard::Host(_)),
            FeedFilter::Collections => matches!(card, FeedCard::Playlist(_)),
            FeedFilter::Reviews => matches!(card, FeedCard::Review(_)),
        })
        .cloned()
        .collect()
}

fn recent_cutoff() -> String {
    demo_datetime(-RECENT_DAYS, "09:00:00")
}

fn is_recent(timestamp: &str, cutoff: &str) -> bool {
    timestamp >= cutoff && timestamp <= DEMO_NOW
}

fn short_date(timestamp: &str) -> String {
    let date = timestamp.split('T').next().unwrap_or(timestamp);
    review_date_label(date)
}

fn author_name(data: &DemoData, user_id: &str) -> String {
    data.users
        .iter()
        .find(|user| user.id == user_id)
        .map(|user| user.display_name.clone())
        .unwrap_or_else(|| user_id.to_string())
}

fn is_host(data: &DemoData, user_id: &str) -> bool {
    data.users
        .iter()
        .find(|user| user.id == user_id)
        .is_some_and(|user| user.role == UserRole::Host)
}

fn film_title(data: &DemoData, film_id: &str) -> String {
    data.films
        .iter()
        .find(|film| film.id == film_id)
        .map(|film| film.title_ru.clone())
        .unwrap_or_else(|| film_id.to_string())
}

fn host_initial(name: &str) -> String {
    name.chars()
        .next()
        .map(|ch| ch.to_uppercase().collect())
        .unwrap_or_default()
}

fn mine_club_blocks(store: &DemoStore) -> Vec<FeedCard> {
    let data = store.data();
    let follows = store.follows();
    let mut cards = Vec::new();

    for club in &follows.clubs {
        let screening_ids: Vec<&str> = data
            .club_screenings
            .iter()
            .filter(|screening| screening.club_id == club.id)
            .map(|screening| screening.id.as_str())
            .collect();

        let host_name = author_name(&data, &club.host_id);
        let mark = host_initial(&host_name);

        for screening_id in screening_ids {
            let posts: Vec<_> = data
                .posts
                .iter()
                .filter(|post| {
                    post.screening_id == screening_id
                        && post.deleted_at.is_none()
                        && post.user_id != CURRENT_USER_ID
                })
                .collect();
            let questions: Vec<_> = data
                .questions
                .iter()
                .filter(|question| {
                    question.screening_id == screening_id
                        && question.deleted_at.is_none()
                        && question.user_id != CURRENT_USER_ID
                })
                .collect();
            if posts.is_empty() && questions.is_empty() {
                continue;
            }

            let Some(screening) = data
                .club_screenings
                .iter()
                .find(|screening| screening.id == screening_id)
            else {
                continue;
            };
            let href = format!("/club/{}/screenings/{}", club.slug, screening.id);

            let host_post = posts
                .iter()
                .copied()
                .filter(|post| is_host(&data, &post.user_id))
                .max_by(|a, b| a.created_at.cmp(&b.created_at));
            let mut selected_posts = Vec::new();
            if let Some(post) = host_post {
                selected_posts.push(post);
            }
            let mut rest: Vec<_> = posts
                .iter()
                .copied()
                .filter(|post| host_post.is_none_or(|host| host.id != post.id))
                .collect();
            rest.sort_by(|a, b| b.created_at.cmp(&a.created_at));
            for post in rest {
                if selected_posts.len() >= 3 {
                    break;
                }
                selected_posts.push(post);
            }

            let mut events = Vec::new();
            for post in selected_posts {
                let (kind, meta) = if is_host(&data, &post.user_id) {
                    (
                        ClubEventKind::HostPost,
                        format!("{} · ведущий", author_name(&data, &post.user_id)),
                    )
                } else {
                    (
                        ClubEventKind::Message,
                        format!(
                            "{} · {}",
                            author_name(&data, &post.user_id),
                            short_date(&post.created_at)
                        ),
                    )
                };
                events.push(ClubEvent {
                    kind,
                    date: post.created_at.clone(),
                    meta,
                    text: post.body.clone(),
                    href: href.clone(),
                });
            }

            if let Some(question) = questions
                .iter()
                .copied()
                .max_by(|a, b| a.created_at.cmp(&b.created_at))
            {
                events.push(ClubEvent {
                    kind: ClubEventKind::Question,
                    date: question.created_at.clone(),
                    meta: "Вопрос".to_string(),
                    text: question.body.clone(),
                    href: href.clone(),
                });
            }

            cards.push(FeedCard::Club(ClubBlock {
                club_id: club.id.clone(),
                club_slug: club.slug.clone(),
                club_title: club.title.clone(),
                bg_preset: club.bg_preset.clone(),
                screening_id: screening.id.clone(),
                film_title: film_title(&data, &screening.film_id),
                host_initial: mark.clone(),
                events,
            }));
        }
    }

    cards
}

fn mine_host_blocks(store: &DemoStore) -> Vec<FeedCard> {
    let data = store.data();
    let follows = store.follows();
    let cutoff = recent_cutoff();
    let mut cards = Vec::new();

    for influencer in &follows.influencers {
        let avatar_url = data
            .users
            .iter()
            .find(|user| user.id == influencer.user_id)
            .and_then(|user| user.avatar_url.clone());

        let host_clubs: Vec<_> = data
            .clubs
            .iter()
            .filter(|club| club.host_id == influencer.user_id)
            .collect();

        let mut events: Vec<HostEvent> = Vec::new();

        for playlist in data.playlists.iter().filter(|playlist| {
            playlist.kind == PlaylistKind::Curated
                && playlist.owner_id == influencer.user_id
                && playlist.owner_id != CURRENT_USER_ID
        }) {
            let items: Vec<_> = data
                .playlist_items
                .iter()
                .filter(|item| item.playlist_id == playlist.id)
                .collect();
            let latest_added = items.iter().map(|item| item.added_at.clone()).max();
            let has_recent_item = items.iter().any(|item| is_recent(&item.added_at, &cutoff));
            let created_recent = is_recent(&playlist.created_at, &cutoff);
            if !has_recent_item && !created_recent {
                continue;
            }
            let mut date = playlist.created_at.clone();
            if let Some(added) = latest_added {
                if added > date {
                    date = added;
                }
            }
            events.push(HostEvent {
                date,
                text: format!("Сделал подборку «{}»", playlist.title),
                href: format!("/p/{}", playlist.id),
            });
        }

        for club in &host_clubs {
            for screening in data
                .club_screenings
                .iter()
                .filter(|screening| screening.club_id == club.id)
            {
                let href = format!("/club/{}/screenings/{}", club.slug, screening.id);
                if is_recent(&screening.announced_at, &cutoff) {
                    events.push(HostEvent {
                        date: screening.announced_at.clone(),
                        text: format!(
                            "Стартовал показ «{}»",
                            film_title(&data, &screening.film_id)
                        ),
                        href: href.clone(),
                    });
                }
                for material in data.club_materials.iter().filter(|material| {
                    material.screening_id == screening.id
                        && material.is_main
                        && is_recent(&material.published_at, &cutoff)
                }) {
                    let text = match material.kind {
                        MaterialKind::Stream => {
                            format!("Анонсировал стрим «{}»", material.title)
                        }
                        _ => format!("Выложил главный материал «{}»", material.title),
                    };
                    events.push(HostEvent {
                        date: material.published_at.clone(),
                        text,
                        href: href.clone(),
                    });
                }
            }
        }

        events.sort_by(|a, b| b.date.cmp(&a.date));
        events.truncate(3);
        if events.is_empty() {
            continue;
        }

        cards.push(FeedCard::Host(HostBlock {
            influencer_id: influencer.id.clone(),
            slug: influencer.slug.clone(),
            name: influencer.display_name.clone(),
            avatar_url,
            events,
        }));
    }

    cards
}

fn playlist_update(
    playlist_id: &str,
    kind: PlaylistKind,
    title: &str,
    films: Vec<Film>,
) -> FeedCard {
    let new_count = films.len();
    FeedCard::Playlist(PlaylistUpdate {
        playlist_id: playlist_id.to_string(),
        kind,
        title: title.to_string(),
        eyebrow: playlist_update_eyebrow(kind, new_count),
        new_count,
        films,
    })
}

fn mine_playlist_updates(store: &DemoStore) -> Vec<FeedCard> {
    let data = store.data();
    let follows = store.follows();
    let mut cards = Vec::new();

    for kind in [PlaylistKind::Curated, PlaylistKind::User] {
        for playlist in &follows.playlists {
            if playlist.kind != kind || playlist.owner_id == CURRENT_USER_ID {
                continue;
            }
            if kind == PlaylistKind::User && playlist.visibility != Visibility::Public {
                continue;
            }
            let new_ids = store.new_film_ids(&playlist.id);
            if new_ids.is_empty() {
                continue;
            }
            let films: Vec<Film> = new_ids
                .into_iter()
                .filter_map(|film_id| data.films.iter().find(|film| film.id == film_id).cloned())
                .collect();
            if films.is_empty() {
                continue;
            }
            cards.push(playlist_update(
                &playlist.id,
                playlist.kind,
                &playlist.title,
                films,
            ));
        }
    }

    cards
}

fn platform_club_blocks(store: &DemoStore) -> Vec<FeedCard> {
    let data = store.data();
    let cutoff = recent_cutoff();
    let mut cards = Vec::new();

    for screening in &data.club_screenings {
        let Some(club) = data.clubs.iter().find(|club| club.id == screening.club_id) else {
            continue;
        };
        let host_name = author_name(&data, &club.host_id);
        let href = format!("/club/{}/screenings/{}", club.slug, screening.id);
        let mut events: Vec<ClubEvent> = Vec::new();

        if is_recent(&screening.announced_at, &cutoff) {
            events.push(ClubEvent {
                kind: ClubEventKind::Announcement,
                date: screening.announced_at.clone(),
                meta: format!("{} · {}", club.title, short_date(&screening.announced_at)),
                text: format!(
                    "Стартовал показ «{}»",
                    film_title(&data, &screening.film_id)
                ),
                href: href.clone(),
            });
        }

        for material in data.club_materials.iter().filter(|material| {
            material.screening_id == screening.id
                && material.is_main
                && is_recent(&material.published_at, &cutoff)
        }) {
            let text = match material.kind {
                MaterialKind::Stream => format!("Анонсировал стрим «{}»", material.title),
                _ => format!("Выложил главный материал «{}»", material.title),
            };
            events.push(ClubEvent {
                kind: ClubEventKind::Material,
                date: material.published_at.clone(),
                meta: format!("{host_name} · ведущий"),
                text,
                href: href.clone(),
            });
        }

        if events.is_empty() {
            continue;
        }
        events.sort_by(|a, b| b.date.cmp(&a.date));
        events.truncate(3);

        cards.push(FeedCard::Club(ClubBlock {
            club_id: club.id.clone(),
            club_slug: club.slug.clone(),
            club_title: club.title.clone(),
            bg_preset: club.bg_preset.clone(),
            screening_id: screening.id.clone(),
            film_title: film_title(&data, &screening.film_id),
            host_initial: host_initial(&host_name),
            events,
        }));
    }

    cards
}

fn platform_playlist_updates(store: &DemoStore) -> Vec<FeedCard> {
    let data = store.data();
    let cutoff = recent_cutoff();
    let mut cards = Vec::new();

    for playlist in data.playlists.iter().filter(|playlist| {
        playlist.kind == PlaylistKind::Curated && playlist.owner_id != CURRENT_USER_ID
    }) {
        let mut items: Vec<_> = data
            .playlist_items
            .iter()
            .filter(|item| item.playlist_id == playlist.id && is_recent(&item.added_at, &cutoff))
            .collect();
        items.sort_by_key(|item| item.position);
        let films: Vec<Film> = items
            .into_iter()
            .filter_map(|item| {
                data.films
                    .iter()
                    .find(|film| film.id == item.film_id)
                    .cloned()
            })
            .collect();
        if films.is_empty() {
            continue;
        }
        cards.push(playlist_update(
            &playlist.id,
            playlist.kind,
            &playlist.title,
            films,
        ));
    }

    cards
}

fn platform_reviews(store: &DemoStore) -> Vec<FeedCard> {
    let data = store.data();
    let cutoff = recent_cutoff();
    let mut notes: Vec<_> = data
        .film_notes
        .iter()
        .filter(|note| {
            note.is_published
                && note.deleted_at.is_none()
                && note.user_id != CURRENT_USER_ID
                && is_recent(&note.created_at, &cutoff)
        })
        .collect();
    notes.sort_by(|a, b| b.created_at.cmp(&a.created_at));

    notes
        .into_iter()
        .map(|note| {
            FeedCard::Review(ReviewCard {
                note_id: note.id.clone(),
                author: author_name(&data, &note.user_id),
                film_id: note.film_id.clone(),
                film_title: film_title(&data, &note.film_id),
                rating: note.rating,
                text: review_excerpt(&note.text),
                date: note.created_at.clone(),
            })
        })
        .collect()
}

/// Собирает карточки ленты в выбранном режиме.
pub fn feed_cards(store: &DemoStore, mode: FeedMode) -> Vec<FeedCard> {
    match mode {
        FeedMode::Mine => {
            let mut cards = mine_club_blocks(store);
            cards.extend(mine_host_blocks(store));
            cards.extend(mine_playlist_updates(store));
            cards
        }
        FeedMode::Platform => {
            let mut cards = platform_club_blocks(store);
            cards.extend(platform_playlist_updates(store));
            cards.extend(platform_reviews(store));
            cards
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use leptos::prelude::untrack;

    use super::*;
    use crate::demo::FilmNote;
    use crate::store::tests::MemoryStorage;

    fn store() -> DemoStore {
        DemoStore::with_storage(Arc::new(MemoryStorage::default()))
    }

    #[test]
    fn mine_initial_cards_order_and_content() {
        untrack(|| {
            let store = store();
            let cards = feed_cards(&store, FeedMode::Mine);
            assert_eq!(cards.len(), 4);

            let FeedCard::Club(club) = &cards[0] else {
                panic!("первая карточка не клуб");
            };
            assert_eq!(club.club_title, "Киноклуб");
            assert_eq!(club.film_title, "После полуночи");
            assert_eq!(club.host_initial, "А");
            assert_eq!(club.href(), "/club/kino-club/screenings/active");
            let posts: Vec<_> = club
                .events
                .iter()
                .filter(|event| event.kind != ClubEventKind::Question)
                .collect();
            let questions: Vec<_> = club
                .events
                .iter()
                .filter(|event| event.kind == ClubEventKind::Question)
                .collect();
            assert_eq!(posts.len(), 3);
            assert_eq!(questions.len(), 1);
            assert_eq!(club.events[0].kind, ClubEventKind::HostPost);
            assert_eq!(club.events[0].meta, "Ануар Тлегенов · ведущий");
            assert_eq!(questions[0].meta, "Вопрос");
            assert_eq!(
                questions[0].text,
                "Почему в финале герой возвращается именно на мост? Это кольцо с первой сценой?"
            );
            assert!(posts.iter().all(|event| !event.text.contains("Мария")));
            assert!(club
                .events
                .iter()
                .all(|event| event.text != "Удалённый комментарий"));
            assert!(club.events.iter().all(|event| {
                event.text != "Финал сработал только на втором просмотре: город так и не отпускает героя. Кто ещё заметил, что часы в кадре идут назад?"
            }));

            let FeedCard::Host(host) = &cards[1] else {
                panic!("вторая карточка не ведущий");
            };
            assert_eq!(host.name, "Ануар Тлегенов");
            assert_eq!(host.slug, "curator");
            assert_eq!(host.avatar_url.as_deref(), Some("demo-photos/curator.jpg"));
            assert_eq!(host.events.len(), 3);
            assert_eq!(
                host.events[0].text,
                "Анонсировал стрим «Финальное обсуждение на Twitch»"
            );
            assert_eq!(host.events[1].text, "Стартовал показ «После полуночи»");
            assert_eq!(host.events[2].text, "Сделал подборку «Ночь города»");
            assert_eq!(host.events[0].href, "/club/kino-club/screenings/active");
            assert_eq!(host.events[2].href, "/p/night-city");
            let texts: Vec<_> = host
                .events
                .iter()
                .map(|event| event.text.as_str())
                .collect();
            let mut unique = texts.clone();
            unique.sort();
            unique.dedup();
            assert_eq!(unique.len(), 3);

            let FeedCard::Playlist(curated) = &cards[2] else {
                panic!("третья карточка не подборка");
            };
            assert_eq!(curated.kind, PlaylistKind::Curated);
            assert_eq!(curated.title, "Ночь города");
            assert_eq!(curated.eyebrow, "Подборка · 2 новых фильма");
            let titles: Vec<_> = curated
                .films
                .iter()
                .map(|film| film.title_ru.as_str())
                .collect();
            assert_eq!(titles, ["Соучастник", "Зодиак"]);

            let FeedCard::Playlist(playlist) = &cards[3] else {
                panic!("четвёртая карточка не плейлист");
            };
            assert_eq!(playlist.kind, PlaylistKind::User);
            assert_eq!(playlist.title, "Дорога домой");
            assert_eq!(playlist.eyebrow, "Плейлист · новый фильм");
            let titles: Vec<_> = playlist
                .films
                .iter()
                .map(|film| film.title_ru.as_str())
                .collect();
            assert_eq!(titles, ["Драйв"]);
        });
    }

    #[test]
    fn filters_slice_mine_cards() {
        untrack(|| {
            let store = store();
            let cards = feed_cards(&store, FeedMode::Mine);
            assert_eq!(filter_cards(&cards, FeedFilter::All).len(), 4);
            let clubs = filter_cards(&cards, FeedFilter::Clubs);
            assert_eq!(clubs.len(), 2);
            assert!(matches!(clubs[0], FeedCard::Club(_)));
            assert!(matches!(clubs[1], FeedCard::Host(_)));
            let collections = filter_cards(&cards, FeedFilter::Collections);
            assert_eq!(collections.len(), 2);
            assert!(collections
                .iter()
                .all(|card| matches!(card, FeedCard::Playlist(_))));
            assert!(filter_cards(&cards, FeedFilter::Reviews).is_empty());
        });
    }

    #[test]
    fn platform_initial_cards_include_reviews_and_exclude_own() {
        untrack(|| {
            let store = store();
            let cards = feed_cards(&store, FeedMode::Platform);
            assert_eq!(cards.len(), 19);

            let FeedCard::Club(club) = &cards[0] else {
                panic!("первая карточка платформы не клуб");
            };
            assert_eq!(club.club_title, "Киноклуб");
            assert_eq!(club.film_title, "После полуночи");
            assert!(club
                .events
                .iter()
                .any(|event| event.kind == ClubEventKind::Announcement
                    && event.text == "Стартовал показ «После полуночи»"));
            assert!(club
                .events
                .iter()
                .any(|event| event.kind == ClubEventKind::Material
                    && event.text == "Анонсировал стрим «Финальное обсуждение на Twitch»"
                    && event.meta == "Ануар Тлегенов · ведущий"));
            assert!(club.events.iter().all(|event| {
                event.kind == ClubEventKind::Announcement || event.kind == ClubEventKind::Material
            }));

            let FeedCard::Playlist(curated) = &cards[1] else {
                panic!("вторая карточка платформы не подборка");
            };
            assert_eq!(curated.kind, PlaylistKind::Curated);
            assert_eq!(curated.title, "Ночь города");
            assert_eq!(curated.eyebrow, "Подборка · 2 новых фильма");
            let titles: Vec<_> = curated
                .films
                .iter()
                .map(|film| film.title_ru.as_str())
                .collect();
            assert_eq!(titles, ["Соучастник", "Зодиак"]);

            let reviews: Vec<_> = cards
                .iter()
                .filter_map(|card| match card {
                    FeedCard::Review(review) => Some(review),
                    _ => None,
                })
                .collect();
            assert_eq!(reviews.len(), 17);
            assert!(reviews
                .iter()
                .all(|review| review.author == "Аня" || review.author == "Павел"));
            assert!(reviews.iter().all(|review| !review
                .text
                .contains("Тихий разговор о том, что не сказано вслух")));
            assert!(cards.iter().all(|card| !matches!(card, FeedCard::Host(_))));
            assert!(!cards.iter().any(|card| match card {
                FeedCard::Playlist(update) => {
                    update.title == "Дорога домой" || update.title == "Ночные города"
                }
                _ => false,
            }));
            assert!(reviews
                .iter()
                .all(|review| review.note_id != "note-sunrise"));
        });
    }

    #[test]
    fn platform_excludes_old_and_own_events() {
        untrack(|| {
            let store = store();
            store.update_data(|data| {
                data.film_notes.push(FilmNote {
                    id: "note-old".to_string(),
                    user_id: "pavel".to_string(),
                    film_id: "seven".to_string(),
                    watched_on: demo_datetime(-45, "12:00:00").chars().take(10).collect(),
                    rating: Some(4.0),
                    is_rewatch: false,
                    is_liked: false,
                    text: "Старый отзыв".to_string(),
                    is_published: true,
                    created_at: demo_datetime(-45, "12:00:00"),
                    updated_at: demo_datetime(-45, "12:00:00"),
                    deleted_at: None,
                });
                data.film_notes.push(FilmNote {
                    id: "note-maria-new".to_string(),
                    user_id: "maria".to_string(),
                    film_id: "seven".to_string(),
                    watched_on: "2026-12-25".to_string(),
                    rating: Some(5.0),
                    is_rewatch: false,
                    is_liked: false,
                    text: "Свой новый отзыв".to_string(),
                    is_published: true,
                    created_at: DEMO_NOW.to_string(),
                    updated_at: DEMO_NOW.to_string(),
                    deleted_at: None,
                });
            });
            let cards = feed_cards(&store, FeedMode::Platform);
            let reviews: Vec<_> = cards
                .iter()
                .filter_map(|card| match card {
                    FeedCard::Review(review) => Some(review),
                    _ => None,
                })
                .collect();
            assert_eq!(reviews.len(), 17);
            assert!(reviews.iter().all(|review| review.note_id != "note-old"));
            assert!(reviews
                .iter()
                .all(|review| review.note_id != "note-maria-new"));
        });
    }

    #[test]
    fn review_excerpt_truncates_long_text() {
        let short = "Короткий отзыв";
        assert_eq!(review_excerpt(short), short);
        let long = "а".repeat(150);
        let excerpt = review_excerpt(&long);
        assert_eq!(excerpt.chars().count(), REVIEW_EXCERPT_LIMIT + 1);
        assert!(excerpt.ends_with('…'));
        assert_eq!(review_excerpt("   "), "");
    }

    #[test]
    fn playlist_eyebrow_declension() {
        assert_eq!(
            playlist_update_eyebrow(PlaylistKind::User, 1),
            "Плейлист · новый фильм"
        );
        assert_eq!(
            playlist_update_eyebrow(PlaylistKind::Curated, 1),
            "Подборка · новый фильм"
        );
        assert_eq!(
            playlist_update_eyebrow(PlaylistKind::Curated, 2),
            "Подборка · 2 новых фильма"
        );
        assert_eq!(
            playlist_update_eyebrow(PlaylistKind::User, 5),
            "Плейлист · 5 новых фильмов"
        );
        assert_eq!(
            playlist_update_eyebrow(PlaylistKind::User, 11),
            "Плейлист · 11 новых фильмов"
        );
        assert_eq!(
            playlist_update_eyebrow(PlaylistKind::Curated, 21),
            "Подборка · 21 новый фильм"
        );
    }

    #[test]
    fn pagination_portions_of_twenty() {
        assert_eq!(initial_limit(19), 19);
        assert_eq!(initial_limit(20), 20);
        assert_eq!(initial_limit(25), 20);
        assert_eq!(load_more_limit(20, 25), 25);
        assert_eq!(load_more_limit(20, 45), 40);
        let cards = vec![FeedCard::Review(ReviewCard {
            note_id: "n".to_string(),
            author: "П".to_string(),
            film_id: "seven".to_string(),
            film_title: "Семь".to_string(),
            rating: Some(4.0),
            text: String::new(),
            date: DEMO_NOW.to_string(),
        })];
        assert_eq!(feed_slice(&cards, 20).len(), 1);
    }

    #[test]
    fn empty_follows_give_empty_mine_feed() {
        untrack(|| {
            let store = store();
            store.update_data(|data| {
                data.playlist_follows.clear();
                data.club_follows.clear();
                data.influencer_follows.clear();
            });
            assert!(feed_cards(&store, FeedMode::Mine).is_empty());
            assert_eq!(feed_cards(&store, FeedMode::Platform).len(), 19);
        });
    }

    #[test]
    fn club_block_ignores_deleted_questions_and_limits_posts() {
        untrack(|| {
            let store = store();
            store.update_data(|data| {
                let mut deleted = data
                    .questions
                    .iter()
                    .find(|question| question.id == "question-bridge")
                    .cloned()
                    .unwrap();
                deleted.id = "question-deleted-new".to_string();
                deleted.created_at = demo_datetime(0, "08:00:00");
                deleted.deleted_at = Some(demo_datetime(0, "08:30:00"));
                data.questions.push(deleted);
                data.questions.push(crate::demo::Question {
                    id: "question-maria-new".to_string(),
                    screening_id: "active".to_string(),
                    user_id: "maria".to_string(),
                    body: "Вопрос Марии".to_string(),
                    created_at: demo_datetime(0, "08:10:00"),
                    deleted_at: None,
                    votes_count: 1,
                });
            });
            let cards = feed_cards(&store, FeedMode::Mine);
            let FeedCard::Club(club) = &cards[0] else {
                panic!("нет блока клуба");
            };
            let question = club
                .events
                .iter()
                .find(|event| event.kind == ClubEventKind::Question)
                .unwrap();
            assert_eq!(
                question.text,
                "Почему в финале герой возвращается именно на мост? Это кольцо с первой сценой?"
            );
            assert_eq!(
                club.events
                    .iter()
                    .filter(|event| event.kind != ClubEventKind::Question)
                    .count(),
                3
            );
            assert!(club.events.iter().all(|event| event.text != "Вопрос Марии"));
        });
    }
}
