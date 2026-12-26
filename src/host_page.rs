//! Экран S-07 «Страница ведущего» `/u/<slug>` и общие элементы клуба и показа.

use leptos::ev;
use leptos::prelude::*;
use leptos_router::hooks::{use_location, use_navigate};

use crate::catalogue::{deadline_label, Catalogue, CollectionCardData};
use crate::demo::{Club, ClubScreening, DemoData, Influencer, ScreeningStatus, User, DEMO_NOW};
use crate::routes::Page;
use crate::shelf_page::films_count_label;
use crate::store::DemoStore;

/// Внутренняя ссылка без перезагрузки страницы.
#[component]
pub(crate) fn NavLink(
    #[prop(into)] href: String,
    #[prop(into)] class: String,
    children: Children,
) -> impl IntoView {
    let navigate = use_navigate();
    let target = href.clone();
    let href_attr = crate::base::app_href(&href);
    let onclick = move |ev: web_sys::MouseEvent| {
        if ev.button() != 0 || ev.meta_key() || ev.ctrl_key() || ev.shift_key() || ev.alt_key() {
            return;
        }
        ev.prevent_default();
        navigate(&target, Default::default());
    };
    view! {
        <a href=href_attr class=class on:click=onclick>
            {children()}
        </a>
    }
}

/// Инициалы ведущего для заглушки фото: «Ануар Тлегенов» → «АТ».
pub fn avatar_initials(name: &str) -> String {
    let mut words = name.split_whitespace();
    let mut initials = String::new();
    for word in words.by_ref().take(2) {
        if let Some(ch) = word.chars().next() {
            initials.extend(ch.to_uppercase());
        }
    }
    if initials.is_empty() {
        "?".to_string()
    } else {
        initials
    }
}

/// Подпись фото ведущего в альтернативном тексте.
pub fn host_photo_alt(name: &str) -> String {
    if name == "Ануар Тлегенов" {
        "Фото ведущего Ануара Тлегенова".to_string()
    } else {
        format!("Фото ведущего {name}")
    }
}

/// Фото ведущего с заглушкой-инициалами при пустом или битом адресе.
#[component]
pub(crate) fn AvatarPhoto(
    #[prop(into)] class: String,
    url: Option<String>,
    name: String,
) -> impl IntoView {
    let failed = RwSignal::new(false);
    let initials = avatar_initials(&name);
    let alt = host_photo_alt(&name);
    move || {
        let url = url.clone();
        let show_fallback =
            failed.get() || url.as_deref().is_none_or(|value| value.trim().is_empty());
        if show_fallback {
            let fallback_class = format!("{class} avatar-fallback");
            view! {
                <span class=fallback_class aria-hidden="true">{initials.clone()}</span>
            }
            .into_any()
        } else {
            let src = url.unwrap_or_default();
            let alt = alt.clone();
            view! {
                <img
                    class=class.clone()
                    src=src
                    alt=alt
                    on:error=move |_| failed.set(true)
                />
            }
            .into_any()
        }
    }
}

/// Находит активного ведущего по slug.
pub fn find_active_influencer<'a>(data: &'a DemoData, slug: &str) -> Option<&'a Influencer> {
    data.influencers
        .iter()
        .find(|influencer| influencer.slug == slug && influencer.is_active)
}

/// Пользователь — владелец публичной страницы ведущего.
pub fn influencer_user<'a>(data: &'a DemoData, influencer: &Influencer) -> Option<&'a User> {
    data.users.iter().find(|user| user.id == influencer.user_id)
}

/// Клуб ведущего (первый по данным).
pub fn host_club<'a>(data: &'a DemoData, influencer: &Influencer) -> Option<&'a Club> {
    data.clubs
        .iter()
        .find(|club| club.host_id == influencer.user_id)
}

/// Активный показ клуба ведущего, если он есть.
pub fn host_active_screening<'a>(
    data: &'a DemoData,
    influencer: &Influencer,
) -> Option<&'a ClubScreening> {
    let club = host_club(data, influencer)?;
    data.club_screenings.iter().find(|screening| {
        screening.club_id == club.id && screening.status == ScreeningStatus::Active
    })
}

/// Подборки ведущего в порядке картотеки с сохранением номеров.
pub fn host_collections(data: &DemoData, influencer_id: &str) -> Vec<CollectionCardData> {
    let ids: Vec<&str> = data
        .playlists
        .iter()
        .filter(|playlist| playlist.owner_id == influencer_id)
        .map(|playlist| playlist.id.as_str())
        .collect();
    Catalogue::new(data)
        .collections
        .into_iter()
        .filter(|collection| ids.contains(&collection.id.as_str()))
        .collect()
}

/// Мета строки клуба на странице ведущего.
pub fn host_club_row_meta(has_active_screening: bool) -> &'static str {
    if has_active_screening {
        "Описание клуба и архив показов"
    } else {
        "Архив показов и правила клуба"
    }
}

/// Данные карточки активного показа `.hero-card`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScreeningHero {
    pub screening_id: String,
    pub club_slug: String,
    pub film_title: String,
    pub host_note: String,
    pub poster_url: String,
    pub deadline: String,
    pub watchers_count: u32,
    pub href: String,
}

/// Собирает данные карточки показа из хранилища.
pub fn screening_hero(data: &DemoData, club: &Club, screening: &ClubScreening) -> ScreeningHero {
    let film = data.films.iter().find(|film| film.id == screening.film_id);
    ScreeningHero {
        screening_id: screening.id.clone(),
        club_slug: club.slug.clone(),
        film_title: film.map(|film| film.title_ru.clone()).unwrap_or_default(),
        host_note: screening.host_note.clone(),
        poster_url: film.map(|film| film.poster_url.clone()).unwrap_or_default(),
        deadline: deadline_label(&screening.deadline_at, DEMO_NOW),
        watchers_count: screening.watchers_count,
        href: format!("/club/{}/screenings/{}", club.slug, screening.id),
    }
}

/// Карточка активного показа клуба.
#[component]
pub(crate) fn HeroCard(hero: ScreeningHero) -> impl IntoView {
    let failed = RwSignal::new(false);
    let title = hero.film_title.clone();
    let alt = format!("Постер фильма «{title}»");
    let poster_url = hero.poster_url.clone();
    let href = hero.href.clone();
    let lead = hero.host_note.clone();
    let deadline = hero.deadline.clone();
    let count = hero.watchers_count;
    let count_label = format!("Добавили: {count}");
    let poster = move || {
        if failed.get() || poster_url.trim().is_empty() {
            view! {
                <figure class="hero-card__poster poster-fallback" aria-hidden="true"></figure>
            }
            .into_any()
        } else {
            let src = poster_url.clone();
            let alt = alt.clone();
            view! {
                <figure class="hero-card__poster">
                    <img src=src alt=alt on:error=move |_| failed.set(true)/>
                </figure>
            }
            .into_any()
        }
    };
    view! {
        <section class="hero-card" aria-labelledby="screening-title">
            <span class="hero-card__band" aria-hidden="true"></span>
            <div class="hero-card__top">
                <span class="hero-card__eyebrow">"Сейчас в клубе"</span>
                <span class="deadline">{deadline}</span>
            </div>
            <div class="hero-card__layout">
                <div>
                    <h2 class="hero-card__title" id="screening-title">{title}</h2>
                    <p class="hero-card__lead">{lead}</p>
                </div>
                {poster}
            </div>
            <div class="hero-card__foot">
                <span class="hero-card__count" aria-label=count_label>{count}</span>
                <NavLink href=href class="btn btn--primary btn--sm">"Открыть показ →"</NavLink>
            </div>
        </section>
    }
}

/// Объект слежения: ведущий или клуб.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FollowKind {
    Influencer(String),
    Club(String),
}

impl FollowKind {
    fn is_followed(&self, store: &DemoStore) -> bool {
        match self {
            FollowKind::Influencer(id) => store.is_influencer_followed(id),
            FollowKind::Club(id) => store.is_club_followed(id),
        }
    }

    fn follow(&self, store: &DemoStore) -> bool {
        match self {
            FollowKind::Influencer(id) => store.follow_influencer(id),
            FollowKind::Club(id) => store.follow_club(id),
        }
    }

    fn unfollow(&self, store: &DemoStore) -> bool {
        match self {
            FollowKind::Influencer(id) => store.unfollow_influencer(id),
            FollowKind::Club(id) => store.unfollow_club(id),
        }
    }

    fn sheet_text(&self) -> &'static str {
        match self {
            FollowKind::Influencer(_) => {
                "Ведущий исчезнет из ленты «Моё». Подписаться можно снова в любой момент."
            }
            FollowKind::Club(_) => {
                "Клуб исчезнет из ленты «Моё». Подписаться можно снова в любой момент."
            }
        }
    }
}

/// Кнопка «Добавить к себе» / «Добавлено» с листом подтверждения отписки.
#[component]
pub(crate) fn FollowButton(
    kind: FollowKind,
    #[prop(into)] class: String,
    #[prop(optional)] block: bool,
) -> impl IntoView {
    let store = expect_context::<DemoStore>();
    let sheet_open = RwSignal::new(false);
    let escape_handle = window_event_listener(ev::keydown, move |ev| {
        if ev.key() == "Escape" {
            sheet_open.set(false);
        }
    });
    on_cleanup(move || escape_handle.remove());

    let check_icon = || {
        view! {
            <svg viewBox="0 0 16 16" aria-hidden="true">
                <path
                    d="M6.2 11.4 3.4 8.6l-1.2 1.2 4 4 7.6-7.6-1.2-1.2-6.4 6.4Z"
                    fill="currentColor"
                />
            </svg>
        }
    };

    let kind_pressed = kind.clone();
    let store_pressed = store.clone();
    let base_class = class.clone();
    let button = view! {
        {move || {
            let followed = kind_pressed.is_followed(&store_pressed);
            let kind_click = kind_pressed.clone();
            let store_click = store_pressed.clone();
            let onclick = move |_| {
                if kind_click.is_followed(&store_click) {
                    sheet_open.set(true);
                } else {
                    kind_click.follow(&store_click);
                }
            };
            let class = base_class.clone();
            let check = followed.then(check_icon);
            let label = if followed { "Добавлено" } else { "Добавить к себе" };
            let pressed = if followed { "true" } else { "false" };
            view! {
                <button
                    class=class
                    class:is-on=followed
                    type="button"
                    aria-pressed=pressed
                    on:click=onclick
                >
                    {check}
                    {format!(" {label}")}
                </button>
            }
        }}
    };

    let kind_sheet = kind.clone();
    let store_sheet = store.clone();
    let sheet_text = kind.sheet_text();
    let sheet = view! {
        {move || {
            if !sheet_open.get() {
                return None;
            }
            let kind_confirm = kind_sheet.clone();
            let store_confirm = store_sheet.clone();
            let confirm_click = move |_| {
                kind_confirm.unfollow(&store_confirm);
                sheet_open.set(false);
            };
            Some(view! {
                <div class="sheet-scrim" on:click=move |_| sheet_open.set(false)>
                    <section
                        class="sheet"
                        role="dialog"
                        aria-modal="true"
                        aria-labelledby="unfollow-title"
                        on:click=|ev: web_sys::MouseEvent| ev.stop_propagation()
                    >
                        <div class="sheet__grip" aria-hidden="true"></div>
                        <div class="sheet__head">
                            <h2 class="sheet__title" id="unfollow-title">
                                "Перестать следить?"
                            </h2>
                            <button
                                class="sheet__close"
                                type="button"
                                aria-label="Закрыть"
                                on:click=move |_| sheet_open.set(false)
                            >
                                "×"
                            </button>
                        </div>
                        <p class="page-lead">{sheet_text}</p>
                        <div class="sheet__actions">
                            <button
                                class="btn btn--secondary btn--block"
                                type="button"
                                on:click=confirm_click
                            >
                                "Перестать следить"
                            </button>
                            <button
                                class="btn btn--line btn--block"
                                type="button"
                                on:click=move |_| sheet_open.set(false)
                            >
                                "Отмена"
                            </button>
                        </div>
                    </section>
                </div>
            })
        }}
    };

    if block {
        view! {
            <div class="block">
                {button}
                {sheet}
            </div>
        }
        .into_any()
    } else {
        view! {
            <>{button}{sheet}</>
        }
        .into_any()
    }
}

#[component]
fn CollectionMini(collection: CollectionCardData) -> impl IntoView {
    let href = format!("/p/{}", collection.id);
    let number = format!("{:02}", collection.number);
    let count = films_count_label(collection.count);
    let posters = collection.posters;
    view! {
        <NavLink href=href class="mini">
            <span class="mini__card">
                <span class="mini__collage" aria-hidden="true">
                    {posters
                        .into_iter()
                        .map(|poster| view! { <img src=poster alt=""/> })
                        .collect_view()}
                </span>
                <span class="mini__veil" aria-hidden="true"></span>
                <span class="mini__count">{count}</span>
                <span class="mini__title">
                    <b>{number}</b>
                    {collection.title}
                </span>
                <span class="mini__meta">{collection.author_meta}</span>
            </span>
        </NavLink>
    }
}

fn host_not_found() -> AnyView {
    view! {
        <div class="empty-state">
            <p class="empty-state__title">"Ведущий не найден"</p>
            <p class="empty-state__text">
                "Возможно, ссылка устарела или страница ведущего недоступна."
            </p>
            <NavLink href="/films" class="btn btn--line">"В картотеку"</NavLink>
        </div>
    }
    .into_any()
}

/// Страница ведущего S-07 `/u/<slug>`.
#[component]
pub fn HostPage() -> impl IntoView {
    let store = expect_context::<DemoStore>();
    let location = use_location();
    let pathname = location.pathname;
    let slug = Memo::new(move |_| match Page::from_path(&pathname.get()) {
        Page::Host(value) => value,
        _ => String::new(),
    });

    view! {
        <main class="wrap main">
            {move || {
                let slug_value = slug.get();
                let data = store.data();
                let Some(influencer) = find_active_influencer(&data, &slug_value) else {
                    return host_not_found();
                };
                let user = influencer_user(&data, influencer);
                let name = user
                    .map(|user| user.display_name.clone())
                    .filter(|value| !value.is_empty())
                    .unwrap_or_else(|| influencer.display_name.clone());
                let bio = user.map(|user| user.bio.clone()).unwrap_or_default();
                let avatar_url = user.and_then(|user| user.avatar_url.clone());

                let club = host_club(&data, influencer);
                let active = host_active_screening(&data, influencer);
                let has_active = active.is_some();
                let hero = match (club, active) {
                    (Some(club), Some(screening)) => Some(screening_hero(&data, club, screening)),
                    _ => None,
                };
                let club_info = club.map(|club| {
                    (
                        club.slug.clone(),
                        club.title.clone(),
                        host_club_row_meta(has_active).to_string(),
                    )
                });
                let collections = host_collections(&data, &influencer.id);
                let influencer_id = influencer.id.clone();

                view! {
                    <section class="profile-head" aria-labelledby="host-name">
                        <AvatarPhoto
                            class="profile-head__photo"
                            url=avatar_url
                            name=name.clone()
                        />
                        <div class="profile-head__body">
                            <span class="profile-head__role">"Ведущий клуба"</span>
                            <h1 class="profile-head__name" id="host-name">{name.clone()}</h1>
                        </div>
                    </section>
                    <p class="page-lead profile-head__bio">{bio}</p>
                    <FollowButton
                        kind=FollowKind::Influencer(influencer_id)
                        class="btn btn--line btn--block profile-follow"
                    />

                    {hero.map(|hero| {
                        view! {
                            <div class="block">
                                <HeroCard hero=hero/>
                            </div>
                        }
                    })}

                    {club_info.map(|(club_slug, club_title, meta)| {
                        let href = format!("/club/{club_slug}");
                        view! {
                            <section class="block" aria-label="Клуб">
                                <div class="list-card">
                                    <NavLink href=href class="list-row">
                                        <span class="list-row__body">
                                            <span class="list-row__title">{club_title}</span>
                                            <span class="list-row__meta">{meta}</span>
                                        </span>
                                        <span class="list-row__go" aria-hidden="true">"→"</span>
                                    </NavLink>
                                </div>
                            </section>
                        }
                    })}

                    <section class="block" aria-labelledby="collections-title">
                        <div class="section-head">
                            <h2 class="section-title" id="collections-title">"Подборки ведущего"</h2>
                        </div>
                        <div class="mini-grid">
                            {collections
                                .into_iter()
                                .map(|collection| view! { <CollectionMini collection=collection/> })
                                .collect_view()}
                        </div>
                    </section>
                }
                .into_any()
            }}
        </main>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo::ScreeningStatus;
    use crate::demo_data::initial_data;

    #[test]
    fn finds_only_active_influencer_by_slug() {
        let mut data = initial_data();
        assert_eq!(
            find_active_influencer(&data, "curator").map(|item| item.id.as_str()),
            Some("curator")
        );
        assert!(find_active_influencer(&data, "nope").is_none());
        data.influencers[0].is_active = false;
        assert!(find_active_influencer(&data, "curator").is_none());
    }

    #[test]
    fn host_collections_keep_catalogue_order_and_numbers() {
        let data = initial_data();
        let collections = host_collections(&data, "curator");
        let items: Vec<(&str, usize, &str)> = collections
            .iter()
            .map(|item| (item.id.as_str(), item.number, item.title.as_str()))
            .collect();
        assert_eq!(
            items,
            [
                ("night-city", 1, "Ночь города"),
                ("quiet-endings", 2, "Тихие финалы")
            ]
        );
        assert!(host_collections(&data, "pavel").is_empty());
    }

    #[test]
    fn host_profile_lookup_and_screening_hero() {
        let mut data = initial_data();
        let influencer = find_active_influencer(&data, "curator").unwrap().clone();
        let user = influencer_user(&data, &influencer).unwrap();
        assert_eq!(user.bio, "Ведущий киноклуба. Подборки и показы.");
        assert_eq!(avatar_initials("Ануар Тлегенов"), "АТ");
        let club = host_club(&data, &influencer).unwrap().clone();
        let screening = host_active_screening(&data, &influencer).unwrap().clone();
        let hero = screening_hero(&data, &club, &screening);
        assert_eq!(hero.film_title, "После полуночи");
        assert_eq!(hero.deadline, "Осталось 14 дней");
        assert_eq!(hero.watchers_count, 128);
        assert_eq!(hero.href, "/club/kino-club/screenings/active");
        assert_eq!(
            hero.host_note,
            "Медленное кино о ночном городе и разговор о финале."
        );
        assert_eq!(
            hero.poster_url,
            data.films
                .iter()
                .find(|film| film.id == "after-midnight")
                .unwrap()
                .poster_url
        );
        assert_eq!(host_club_row_meta(true), "Описание клуба и архив показов");
        assert_eq!(host_club_row_meta(false), "Архив показов и правила клуба");

        for screening in &mut data.club_screenings {
            screening.status = ScreeningStatus::Archive;
        }
        let influencer = find_active_influencer(&data, "curator").unwrap();
        assert!(host_active_screening(&data, influencer).is_none());
    }
}
