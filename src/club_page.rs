//! Экран S-08 «Клуб» `/club/<slug>`.

use leptos::prelude::*;
use leptos_router::hooks::use_location;

use crate::demo::{Club, ClubScreening, DemoData, Influencer, ScreeningStatus};
use crate::film::review_date_label;
use crate::host_page::{
    influencer_user, screening_hero, AvatarPhoto, FollowButton, FollowKind, HeroCard, NavLink,
    ScreeningHero,
};
use crate::routes::Page;
use crate::store::DemoStore;

/// Находит клуб по slug.
pub fn find_club<'a>(data: &'a DemoData, slug: &str) -> Option<&'a Club> {
    data.clubs.iter().find(|club| club.slug == slug)
}

/// Ведущий клуба (активная публичная страница по `host_id`).
pub fn club_host<'a>(data: &'a DemoData, club: &Club) -> Option<&'a Influencer> {
    data.influencers
        .iter()
        .find(|influencer| influencer.user_id == club.host_id && influencer.is_active)
        .or_else(|| {
            data.influencers
                .iter()
                .find(|influencer| influencer.user_id == club.host_id)
        })
}

/// Активный показ клуба.
pub fn active_screening<'a>(data: &'a DemoData, club_id: &str) -> Option<&'a ClubScreening> {
    data.club_screenings.iter().find(|screening| {
        screening.club_id == club_id && screening.status == ScreeningStatus::Active
    })
}

/// Архивные показы клуба в порядке данных.
pub fn archive_screenings<'a>(data: &'a DemoData, club_id: &str) -> Vec<&'a ClubScreening> {
    data.club_screenings
        .iter()
        .filter(|screening| {
            screening.club_id == club_id && screening.status == ScreeningStatus::Archive
        })
        .collect()
}

/// Склонение слова «показ» после числа.
pub fn plural_screenings(count: usize) -> &'static str {
    let n = count % 100;
    let n1 = count % 10;
    if (11..=14).contains(&n) {
        "показов"
    } else if n1 == 1 {
        "показ"
    } else if (2..=4).contains(&n1) {
        "показа"
    } else {
        "показов"
    }
}

/// Подпись числа показов: «3 показа», «1 показ», «5 показов».
pub fn screenings_count_label(count: usize) -> String {
    format!("{count} {}", plural_screenings(count))
}

fn short_date(value: &str) -> String {
    let date = value.split('T').next().unwrap_or(value);
    review_date_label(date)
}

/// Диапазон дат показа: «10 ноя — 23 ноя».
pub fn format_screening_dates(announced_at: &str, deadline_at: &str) -> String {
    format!("{} — {}", short_date(announced_at), short_date(deadline_at))
}

/// Строка архивного показа: «Семь», «1995 · 10 ноя — 23 ноя», ссылка.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveItem {
    pub screening_id: String,
    pub title: String,
    pub poster_url: String,
    pub meta: String,
    pub href: String,
}

/// Собирает архивные показы клуба для списка.
pub fn archive_items(data: &DemoData, club: &Club) -> Vec<ArchiveItem> {
    archive_screenings(data, &club.id)
        .into_iter()
        .filter_map(|screening| {
            let film = data
                .films
                .iter()
                .find(|film| film.id == screening.film_id)?;
            Some(ArchiveItem {
                screening_id: screening.id.clone(),
                title: film.title_ru.clone(),
                poster_url: film.poster_url.clone(),
                meta: format!(
                    "{} · {}",
                    film.year,
                    format_screening_dates(&screening.announced_at, &screening.deadline_at)
                ),
                href: format!("/club/{}/screenings/{}", club.slug, screening.id),
            })
        })
        .collect()
}

fn club_not_found() -> AnyView {
    view! {
        <div class="empty-state">
            <p class="empty-state__title">"Клуб не найден"</p>
            <p class="empty-state__text">
                "Возможно, ссылка устарела или клуб удалён из картотеки."
            </p>
            <NavLink href="/films" class="btn btn--line">"В картотеку"</NavLink>
        </div>
    }
    .into_any()
}

fn archive_item_view(item: ArchiveItem) -> impl IntoView {
    let failed = RwSignal::new(false);
    let poster_url = item.poster_url.clone();
    let title = item.title.clone();
    let alt = format!("Постер фильма «{title}»");
    let poster = move || {
        if failed.get() || poster_url.trim().is_empty() {
            view! {
                <span class="film-list__poster poster-fallback" aria-hidden="true"></span>
            }
            .into_any()
        } else {
            let src = poster_url.clone();
            let alt = alt.clone();
            view! {
                <img
                    class="film-list__poster"
                    src=src
                    alt=alt
                    on:error=move |_| failed.set(true)
                />
            }
            .into_any()
        }
    };
    view! {
        <NavLink href=item.href class="film-list__item">
            {poster}
            <span class="film-list__body">
                <span class="film-list__title">{item.title}</span>
                <span class="film-list__meta">{item.meta}</span>
            </span>
            <span class="status-chip">"Архив"</span>
        </NavLink>
    }
}

/// Клуб S-08 `/club/<slug>`.
#[component]
pub fn ClubPage() -> impl IntoView {
    let store = expect_context::<DemoStore>();
    let location = use_location();
    let pathname = location.pathname;
    let slug = Memo::new(move |_| match Page::from_path(&pathname.get()) {
        Page::Club(value) => value,
        _ => String::new(),
    });

    view! {
        <main class="wrap main">
            {move || {
                let slug_value = slug.get();
                let data = store.data();
                let Some(club) = find_club(&data, &slug_value) else {
                    return club_not_found();
                };
                let host = club_host(&data, club);
                let host_name = host
                    .and_then(|influencer| influencer_user(&data, influencer))
                    .map(|user| user.display_name.clone())
                    .filter(|value| !value.is_empty())
                    .or_else(|| host.map(|influencer| influencer.display_name.clone()))
                    .unwrap_or_else(|| club.host_id.clone());
                let host_avatar = host
                    .and_then(|influencer| influencer_user(&data, influencer))
                    .and_then(|user| user.avatar_url.clone());
                let host_slug = host
                    .map(|influencer| influencer.slug.clone())
                    .unwrap_or_else(|| club.host_id.clone());
                let host_href = format!("/u/{host_slug}");

                let active = active_screening(&data, &club.id);
                let has_active = active.is_some();
                let hero: Option<ScreeningHero> = active.map(|screening| {
                    screening_hero(&data, club, screening)
                });
                let items = archive_items(&data, club);
                let archive_count = screenings_count_label(items.len());
                let club_id = club.id.clone();
                let archive_title_id = "archive-title";

                view! {
                    <NavLink href=host_href class="leader-card club-host">
                        <AvatarPhoto
                            class="leader-card__photo"
                            url=host_avatar
                            name=host_name.clone()
                        />
                        <span class="leader-card__body">
                            <span class="leader-card__role">"Ведущий клуба"</span>
                            <span class="leader-card__name">{host_name}</span>
                        </span>
                        <span class="leader-card__go" aria-hidden="true">"→"</span>
                    </NavLink>

                    {hero.map(|hero| {
                        view! {
                            <div class="block">
                                <HeroCard hero=hero/>
                            </div>
                        }
                    })}

                    <FollowButton
                        kind=FollowKind::Club(club_id)
                        class="btn btn--line btn--block"
                        block=true
                    />

                    {(!has_active).then(|| {
                        view! {
                            <div class="block">
                                <div class="waiting club-waiting" role="status">
                                    <span class="waiting__dot" aria-hidden="true"></span>
                                    <span class="waiting__body">
                                        <span class="waiting__title">"Сейчас показа нет"</span>
                                        <span class="waiting__text">
                                            "Следующий показ появится здесь. Архив показов остаётся открытым."
                                        </span>
                                    </span>
                                </div>
                            </div>
                        }
                    })}

                    <section class="block" aria-labelledby=archive_title_id>
                        <div class="section-head">
                            <h2 class="section-title" id=archive_title_id>"Архив показов"</h2>
                            {(!items.is_empty()).then(|| {
                                view! {
                                    <span class="meta" style="margin:0">{archive_count}</span>
                                }
                            })}
                        </div>
                        {if items.is_empty() {
                            view! {
                                <div class="empty-state">
                                    <p class="empty-state__title">"Архив показов пока пуст"</p>
                                    <p class="empty-state__text">
                                        "Здесь появятся прошедшие показы клуба."
                                    </p>
                                </div>
                            }
                            .into_any()
                        } else {
                            view! {
                                <div class="film-list">
                                    {items
                                        .into_iter()
                                        .map(archive_item_view)
                                        .collect_view()}
                                </div>
                            }
                            .into_any()
                        }}
                    </section>
                }
                .into_any()
            }}
        </main>
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use leptos::prelude::untrack;

    use super::*;
    use crate::demo::ScreeningStatus;
    use crate::demo_data::initial_data;
    use crate::feed::{feed_cards, FeedMode};
    use crate::host_page::find_active_influencer;
    use crate::store::tests::MemoryStorage;
    use crate::store::DemoStore;

    fn memory_store() -> (DemoStore, Arc<MemoryStorage>) {
        let storage = Arc::new(MemoryStorage::default());
        (DemoStore::with_storage(storage.clone()), storage)
    }

    #[test]
    fn finds_club_and_splits_active_and_archive() {
        let mut data = initial_data();
        let club = find_club(&data, "kino-club").unwrap().clone();
        assert_eq!(club.title, "Киноклуб");
        assert!(find_club(&data, "nope").is_none());
        assert_eq!(
            active_screening(&data, "kino-club").map(|item| item.id.as_str()),
            Some("active")
        );
        let archive_ids: Vec<&str> = archive_screenings(&data, "kino-club")
            .into_iter()
            .map(|item| item.id.as_str())
            .collect();
        assert_eq!(archive_ids, ["seven", "drive", "zodiac"]);

        for screening in &mut data.club_screenings {
            if screening.id == "active" {
                screening.status = ScreeningStatus::Archive;
            }
        }
        assert!(active_screening(&data, "kino-club").is_none());
        assert_eq!(archive_screenings(&data, "kino-club").len(), 4);
    }

    #[test]
    fn archive_items_have_dates_and_links() {
        let data = initial_data();
        let club = find_club(&data, "kino-club").unwrap();
        assert_eq!(
            format_screening_dates("2026-11-10T09:00:00Z", "2026-11-23T09:00:00Z"),
            "10 ноя — 23 ноя"
        );
        assert_eq!(screenings_count_label(3), "3 показа");
        assert_eq!(screenings_count_label(1), "1 показ");
        assert_eq!(screenings_count_label(2), "2 показа");
        assert_eq!(screenings_count_label(5), "5 показов");
        assert_eq!(screenings_count_label(11), "11 показов");
        assert_eq!(screenings_count_label(21), "21 показ");

        let items = archive_items(&data, club);
        let rows: Vec<(&str, &str, &str)> = items
            .iter()
            .map(|item| (item.title.as_str(), item.meta.as_str(), item.href.as_str()))
            .collect();
        assert_eq!(
            rows,
            [
                (
                    "Семь",
                    "1995 · 10 ноя — 23 ноя",
                    "/club/kino-club/screenings/seven"
                ),
                (
                    "Драйв",
                    "2011 · 27 окт — 9 ноя",
                    "/club/kino-club/screenings/drive"
                ),
                (
                    "Зодиак",
                    "2007 · 13 окт — 26 окт",
                    "/club/kino-club/screenings/zodiac"
                )
            ]
        );
    }

    #[test]
    fn club_and_influencer_follows_persist_and_are_idempotent() {
        untrack(|| {
            let (store, storage) = memory_store();
            assert!(store.is_club_followed("kino-club"));
            assert!(store.is_influencer_followed("curator"));
            assert_eq!(feed_cards(&store, FeedMode::Mine).len(), 4);

            assert!(store.unfollow_club("kino-club"));
            assert!(!store.unfollow_club("kino-club"));
            assert!(!store.is_club_followed("kino-club"));
            assert!(!store.follow_club("missing"));
            assert_eq!(feed_cards(&store, FeedMode::Mine).len(), 3);
            let reloaded = DemoStore::with_storage(storage.clone());
            assert!(!reloaded.is_club_followed("kino-club"));
            assert_eq!(feed_cards(&reloaded, FeedMode::Mine).len(), 3);

            assert!(reloaded.follow_club("kino-club"));
            assert!(!reloaded.follow_club("kino-club"));
            let club_follow = reloaded
                .snapshot()
                .data
                .club_follows
                .into_iter()
                .find(|follow| follow.club_id == "kino-club")
                .unwrap();
            assert_eq!(club_follow.created_at, "2026-12-25T09:00:00Z");
            assert_eq!(feed_cards(&reloaded, FeedMode::Mine).len(), 4);

            assert!(reloaded.unfollow_influencer("curator"));
            assert!(!reloaded.unfollow_influencer("curator"));
            assert!(!reloaded.is_influencer_followed("curator"));
            assert_eq!(feed_cards(&reloaded, FeedMode::Mine).len(), 3);
            let reloaded = DemoStore::with_storage(storage.clone());
            assert!(!reloaded.is_influencer_followed("curator"));
            assert_eq!(feed_cards(&reloaded, FeedMode::Mine).len(), 3);

            assert!(reloaded.follow_influencer("curator"));
            assert!(!reloaded.follow_influencer("curator"));
            assert!(!reloaded.follow_influencer("missing"));
            let influencer_follow = reloaded
                .snapshot()
                .data
                .influencer_follows
                .into_iter()
                .find(|follow| follow.influencer_id == "curator")
                .unwrap();
            assert_eq!(influencer_follow.created_at, "2026-12-25T09:00:00Z");
            assert_eq!(feed_cards(&reloaded, FeedMode::Mine).len(), 4);
            let reloaded = DemoStore::with_storage(storage);
            assert!(reloaded.is_influencer_followed("curator"));
            assert!(reloaded.is_club_followed("kino-club"));
        });
    }

    #[test]
    fn inactive_influencer_cannot_be_followed() {
        untrack(|| {
            let (store, _) = memory_store();
            store.update_data(|data| {
                data.influencer_follows.clear();
                data.influencers[0].is_active = false;
            });
            assert!(!store.follow_influencer("curator"));
            assert!(!store.is_influencer_followed("curator"));
        });
    }

    #[test]
    fn club_host_links_active_or_fallback_influencer() {
        let mut data = initial_data();
        let club = find_club(&data, "kino-club").unwrap().clone();
        assert_eq!(club_host(&data, &club).unwrap().slug, "curator");
        data.influencers[0].is_active = false;
        assert_eq!(club_host(&data, &club).unwrap().slug, "curator");
        assert!(find_active_influencer(&data, "curator").is_none());
    }
}
