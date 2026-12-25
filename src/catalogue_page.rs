//! Экраны картотеки S-05 (`/films`) и гостевой главной S-02 (`/`).

use leptos::prelude::*;
use leptos_router::hooks::{use_location, use_navigate};

use crate::catalogue::{
    active_clubs, films_href, Catalogue, CatalogueQuery, CatalogueResults, CatalogueType,
    ClubCardData, CollectionCardData, HostCardData, PlaylistCardData,
};
use crate::demo::Film;
use crate::store::DemoStore;

const SEARCH_PLACEHOLDER: &str = "Фильмы, ведущие, плейлисты, подборки, клубы";

#[component]
fn CardLink(
    #[prop(into)] href: String,
    #[prop(into)] class: String,
    #[prop(optional)] aria_label: Option<String>,
    children: Children,
) -> impl IntoView {
    let navigate = use_navigate();
    let target = href.clone();
    let onclick = move |ev: web_sys::MouseEvent| {
        if ev.button() != 0 || ev.meta_key() || ev.ctrl_key() || ev.shift_key() || ev.alt_key() {
            return;
        }
        ev.prevent_default();
        navigate(&target, Default::default());
    };
    view! {
        <a href=href class=class aria-label=aria_label on:click=onclick>
            {children()}
        </a>
    }
}

fn search_form(
    value: RwSignal<String>,
    submit: impl Fn(String) + Clone + Send + Sync + 'static,
    clear: impl Fn() + Clone + Send + Sync + 'static,
) -> impl IntoView {
    let on_submit = submit;
    let on_clear = clear;
    view! {
        <form
            class="search"
            role="search"
            action="/films"
            on:submit=move |ev: web_sys::SubmitEvent| {
                ev.prevent_default();
                on_submit(value.get_untracked().trim().to_string());
            }
        >
            <div class="search__row">
                <div class="search__field">
                    <input
                        class="input"
                        id="catalogue-search"
                        name="q"
                        type="search"
                        aria-label="Поиск по картотеке"
                        placeholder=SEARCH_PLACEHOLDER
                        autocomplete="off"
                        prop:value=move || value.get()
                        on:input=move |ev| value.set(event_target_value(&ev))
                    />
                    <button
                        class="search__clear"
                        type="button"
                        aria-label="Очистить запрос"
                        title="Очистить запрос"
                        on:click=move |_| on_clear()
                    >
                        "×"
                    </button>
                </div>
                <button class="btn btn--primary btn--search" type="submit">
                    "Найти"
                </button>
            </div>
        </form>
    }
}

fn format_rating(rating: f32) -> String {
    format!("{rating:.1}").replace('.', ",")
}

fn plural_films(count: usize) -> &'static str {
    let n = count % 100;
    let n1 = count % 10;
    if (11..=14).contains(&n) {
        "фильмов"
    } else if n1 == 1 {
        "фильм"
    } else if (2..=4).contains(&n1) {
        "фильма"
    } else {
        "фильмов"
    }
}

fn films_count_label(count: usize) -> String {
    format!("{count} {}", plural_films(count))
}

#[component]
fn FilmCard(film: Film) -> impl IntoView {
    let href = format!("/films/{}", film.id);
    let meta = format!(
        "{} · {} · ★ {}",
        film.year,
        film.genre.to_lowercase(),
        format_rating(film.rating)
    );
    let alt = format!("Постер фильма «{}»", film.title_ru);
    let poster = if film.poster_url.is_empty() {
        view! { <span class="film-list__poster" aria-hidden="true"></span> }.into_any()
    } else {
        view! {
            <img class="film-list__poster" src=film.poster_url.clone() alt=alt/>
        }
        .into_any()
    };
    view! {
        <CardLink href=href class="film-list__item">
            {poster}
            <span class="film-list__body">
                <span class="film-list__title">{film.title_ru}</span>
                <span class="film-list__meta">{meta}</span>
            </span>
            <span class="film-list__go" aria-hidden="true">"→"</span>
        </CardLink>
    }
}

#[component]
fn HostCard(host: HostCardData) -> impl IntoView {
    let href = format!("/u/{}", host.slug);
    let alt = format!("Фото ведущего {}", host.name);
    let photo = match host.photo_url.clone() {
        Some(url) if !url.is_empty() => view! {
            <img class="leader-card__photo" src=url alt=alt/>
        }
        .into_any(),
        _ => view! { <span class="leader-card__photo" aria-hidden="true"></span> }.into_any(),
    };
    view! {
        <CardLink href=href class="leader-card">
            {photo}
            <span class="leader-card__body">
                <span class="leader-card__role">"Ведущий клуба"</span>
                <span class="leader-card__name">{host.name}</span>
            </span>
            <span class="leader-card__go" aria-hidden="true">"→"</span>
        </CardLink>
    }
}

#[component]
fn ClubCard(club: ClubCardData) -> impl IntoView {
    let href = format!("/club/{}", club.slug);
    let class = format!("club-card club-preset-{}", club.bg_preset);
    let meta = match &club.film_title {
        Some(film) => format!("Ведущий: {} · фильм «{}»", club.host_name, film),
        None => format!("Ведущий: {}", club.host_name),
    };
    let deadline = club
        .deadline_label
        .clone()
        .map(|label| view! { <span class="deadline">{label}</span> }.into_any());
    let marked_label = format!("Добавили: {}", club.watchers_count);
    let watchers = club.watchers_count;
    view! {
        <CardLink href=href class=class>
            <span class="club-card__head">
                <span class="club-card__eyebrow">{club.status_label}</span>
                {deadline}
            </span>
            <h3 class="club-card__title">{club.title}</h3>
            <p class="club-card__meta">{meta}</p>
            <span class="club-card__foot">
                <span class="club-card__marked" aria-label=marked_label><b>{watchers}</b></span>
                <span class="club-card__go">"Открыть клуб →"</span>
            </span>
        </CardLink>
    }
}

#[component]
fn CollectionCard(collection: CollectionCardData) -> impl IntoView {
    let href = format!("/p/{}", collection.id);
    let number = format!("{:02}", collection.number);
    let count = films_count_label(collection.count);
    let posters: Vec<String> = collection.posters.clone();
    view! {
        <CardLink href=href class="mini">
            <span class="mini__card">
                <span class="mini__collage" aria-hidden="true">
                    {posters
                        .into_iter()
                        .map(|poster| view! { <img src=poster alt=""/> })
                        .collect_view()}
                </span>
                <span class="mini__veil" aria-hidden="true"></span>
                <span class="mini__count">{count}</span>
                <span class="mini__title"><b>{number}</b>{collection.title}</span>
                <span class="mini__meta">{collection.author_meta}</span>
            </span>
        </CardLink>
    }
}

#[component]
fn PlaylistCard(playlist: PlaylistCardData) -> impl IntoView {
    let href = format!("/p/{}", playlist.id);
    let count = films_count_label(playlist.count);
    let alt = format!("Обложка плейлиста «{}»", playlist.title);
    let cover = match playlist.cover_url.clone() {
        Some(url) if !url.is_empty() => view! { <img src=url alt=alt/> }.into_any(),
        _ => view! { <span class="playlist-tile__cover" aria-hidden="true"></span> }.into_any(),
    };
    view! {
        <CardLink href=href class="playlist-tile">
            {cover}
            <span>
                <span class="playlist-tile__title">{playlist.title}</span>
                <span class="playlist-tile__author">{playlist.author}</span>
                <span class="playlist-tile__meta">{count}</span>
            </span>
        </CardLink>
    }
}

fn film_list(films: Vec<Film>) -> impl IntoView {
    view! {
        <div class="film-list">
            {films.into_iter().map(|film| view! { <FilmCard film=film/> }).collect_view()}
        </div>
    }
}

fn host_list(hosts: Vec<HostCardData>) -> impl IntoView {
    view! {
        <div class="film-list">
            {hosts.into_iter().map(|host| view! { <HostCard host=host/> }).collect_view()}
        </div>
    }
}

fn club_list(clubs: Vec<ClubCardData>) -> impl IntoView {
    view! {
        <div class="film-list">
            {clubs.into_iter().map(|club| view! { <ClubCard club=club/> }).collect_view()}
        </div>
    }
}

fn collection_list(collections: Vec<CollectionCardData>) -> impl IntoView {
    view! {
        <div class="mini-grid">
            {collections
                .into_iter()
                .map(|collection| view! { <CollectionCard collection=collection/> })
                .collect_view()}
        </div>
    }
}

fn playlist_list(playlists: Vec<PlaylistCardData>) -> impl IntoView {
    view! {
        <div class="playlist-row">
            {playlists
                .into_iter()
                .map(|playlist| view! { <PlaylistCard playlist=playlist/> })
                .collect_view()}
        </div>
    }
}

/// Витрина картотеки: ленты в порядке «Фильмы», «Ведущие», «Клубы», «Подборки», «Плейлисты».
#[component]
fn ShowcaseSections(results: CatalogueResults) -> impl IntoView {
    let has_films = !results.films.is_empty();
    let has_hosts = !results.hosts.is_empty();
    let has_clubs = !results.clubs.is_empty();
    let has_collections = !results.collections.is_empty();
    let has_playlists = !results.playlists.is_empty();

    view! {
        {has_films
            .then(|| {
                view! {
                    <section class="shelf" aria-labelledby="films-title">
                        <div class="section-head">
                            <h2 class="section-title" id="films-title">"Фильмы"</h2>
                            <CardLink href="/films?type=films" class="link-more">"Все →"</CardLink>
                        </div>
                        {film_list(results.films.clone())}
                    </section>
                }
                .into_any()
            })}
        {has_hosts
            .then(|| {
                view! {
                    <section class="shelf" aria-labelledby="leaders-title">
                        <div class="section-head">
                            <h2 class="section-title" id="leaders-title">"Ведущие"</h2>
                            <CardLink href="/films?type=hosts" class="link-more">"Все →"</CardLink>
                        </div>
                        {host_list(results.hosts.clone())}
                    </section>
                }
                .into_any()
            })}
        {has_clubs
            .then(|| {
                view! {
                    <section class="shelf" aria-labelledby="clubs-title">
                        <div class="section-head">
                            <h2 class="section-title" id="clubs-title">"Клубы"</h2>
                            <CardLink href="/films?type=clubs" class="link-more">"Все →"</CardLink>
                        </div>
                        {club_list(results.clubs.clone())}
                    </section>
                }
                .into_any()
            })}
        {has_collections
            .then(|| {
                view! {
                    <section class="shelf" aria-labelledby="collections-title">
                        <div class="section-head">
                            <h2 class="section-title" id="collections-title">"Подборки"</h2>
                            <CardLink href="/films?type=collections" class="link-more">"Все →"</CardLink>
                        </div>
                        {collection_list(results.collections.clone())}
                    </section>
                }
                .into_any()
            })}
        {has_playlists
            .then(|| {
                view! {
                    <section class="shelf" aria-labelledby="playlists-title">
                        <div class="section-head">
                            <h2 class="section-title" id="playlists-title">"Плейлисты"</h2>
                            <CardLink href="/films?type=playlists" class="link-more">"Все →"</CardLink>
                        </div>
                        {playlist_list(results.playlists.clone())}
                    </section>
                }
                .into_any()
            })}
    }
}

/// Результаты поиска, сгруппированные по типам с непустыми счётчиками.
#[component]
fn SearchSections(results: CatalogueResults) -> impl IntoView {
    let groups = results.groups();
    view! {
        {groups
            .into_iter()
            .map(|group| match group.kind {
                CatalogueType::Films => {
                    let items = results.films.clone();
                    view! {
                        <section class="shelf" aria-labelledby="search-films-title">
                            <div class="section-head">
                                <h2 class="section-title" id="search-films-title">
                                    {format!("Фильмы · {}", group.count)}
                                </h2>
                            </div>
                            {film_list(items)}
                        </section>
                    }
                    .into_any()
                }
                CatalogueType::Hosts => {
                    let items = results.hosts.clone();
                    view! {
                        <section class="shelf" aria-labelledby="search-hosts-title">
                            <div class="section-head">
                                <h2 class="section-title" id="search-hosts-title">
                                    {format!("Ведущие · {}", group.count)}
                                </h2>
                            </div>
                            {host_list(items)}
                        </section>
                    }
                    .into_any()
                }
                CatalogueType::Clubs => {
                    let items = results.clubs.clone();
                    view! {
                        <section class="shelf" aria-labelledby="search-clubs-title">
                            <div class="section-head">
                                <h2 class="section-title" id="search-clubs-title">
                                    {format!("Клубы · {}", group.count)}
                                </h2>
                            </div>
                            {club_list(items)}
                        </section>
                    }
                    .into_any()
                }
                CatalogueType::Collections => {
                    let items = results.collections.clone();
                    view! {
                        <section class="shelf" aria-labelledby="search-collections-title">
                            <div class="section-head">
                                <h2 class="section-title" id="search-collections-title">
                                    {format!("Подборки · {}", group.count)}
                                </h2>
                            </div>
                            {collection_list(items)}
                        </section>
                    }
                    .into_any()
                }
                CatalogueType::Playlists => {
                    let items = results.playlists.clone();
                    view! {
                        <section class="shelf" aria-labelledby="search-playlists-title">
                            <div class="section-head">
                                <h2 class="section-title" id="search-playlists-title">
                                    {format!("Плейлисты · {}", group.count)}
                                </h2>
                            </div>
                            {playlist_list(items)}
                        </section>
                    }
                    .into_any()
                }
            })
            .collect_view()}
    }
}

/// Полный список одного типа.
fn full_list(kind: CatalogueType, results: CatalogueResults) -> impl IntoView {
    match kind {
        CatalogueType::Films => film_list(results.films).into_any(),
        CatalogueType::Hosts => host_list(results.hosts).into_any(),
        CatalogueType::Clubs => club_list(results.clubs).into_any(),
        CatalogueType::Collections => collection_list(results.collections).into_any(),
        CatalogueType::Playlists => playlist_list(results.playlists).into_any(),
    }
}

/// Экран картотеки S-05.
#[component]
pub fn CataloguePage() -> impl IntoView {
    let store = expect_context::<DemoStore>();
    let location = use_location();
    let search = location.search;
    let query = Memo::new(move |_| CatalogueQuery::parse(&search.get()));
    let initial = query.get_untracked();
    let input = RwSignal::new(initial.q.unwrap_or_default());
    let navigate = use_navigate();

    Effect::new(move |_| {
        let parsed = query.get();
        input.set(parsed.q.unwrap_or_default());
    });

    let submit_navigate = navigate.clone();
    let submit = move |text: String| {
        let kind = query.get_untracked().kind;
        let q = (!text.trim().is_empty()).then_some(text.as_str());
        let href = films_href(q, kind);
        submit_navigate(&href, Default::default());
    };

    let clear_navigate = navigate.clone();
    let clear = move || {
        input.set(String::new());
        let parsed = query.get_untracked();
        if parsed.kind.is_some() || parsed.q.is_some() {
            let href = films_href(None, parsed.kind);
            clear_navigate(&href, Default::default());
        }
    };

    let clear_click = clear.clone();

    view! {
        <main class="wrap main">
            {move || {
                let parsed = query.get();
                if let Some(kind) = parsed.kind {
                    view! {
                        <div class="page-head">
                            <h1>{kind.title()}</h1>
                        </div>
                        <div>
                            <CardLink href="/films" class="link-more">"← Картотека"</CardLink>
                        </div>
                    }
                    .into_any()
                } else {
                    view! {
                        <div class="page-head">
                            <h1>"Картотека"</h1>
                        </div>
                    }
                    .into_any()
                }
            }}

            {search_form(input, submit, clear)}

            {move || {
                let parsed = query.get();
                let catalogue = Catalogue::new(&store.data());
                if let Some(kind) = parsed.kind {
                    let results = catalogue.list(kind, &input.get());
                    if results.is_empty() {
                        let href = films_href(None, Some(kind));
                        view! {
                            <div class="empty-state">
                                <p class="empty-state__title">"Ничего не найдено"</p>
                                <p class="empty-state__text">
                                    "Попробуйте изменить запрос или вернуться к полному списку."
                                </p>
                                <CardLink href=href class="btn btn--line">"Очистить"</CardLink>
                            </div>
                        }
                        .into_any()
                    } else {
                        full_list(kind, results).into_any()
                    }
                } else if parsed.q.is_some() {
                    let text = parsed.q.clone().unwrap_or_default();
                    let trimmed = text.trim().to_string();
                    if trimmed.is_empty() {
                        view! {
                            <div class="empty-state">
                                <p class="empty-state__title">"Поиск по картотеке"</p>
                                <p class="empty-state__text">
                                    "Введите название фильма, ведущего, клуба, подборки или плейлиста"
                                </p>
                                <CardLink href="/films" class="btn btn--line">"К витринам"</CardLink>
                            </div>
                        }
                        .into_any()
                    } else {
                        let results = catalogue.search(&trimmed);
                        if results.is_empty() {
                            view! {
                                <div class="empty-state">
                                    <p class="empty-state__title">"Ничего не найдено"</p>
                                    <p class="empty-state__text">
                                        "Попробуйте изменить запрос."
                                    </p>
                                    <CardLink href="/films" class="btn btn--line">
                                        "Вернуться к витринам"
                                    </CardLink>
                                </div>
                            }
                            .into_any()
                        } else {
                            view! { <SearchSections results=results/> }.into_any()
                        }
                    }
                } else {
                    let text = input.get();
                    let results = catalogue.showcase_filtered(&text);
                    if results.is_empty() && !text.trim().is_empty() {
                        let clear_handler = clear_click.clone();
                        view! {
                            <div class="empty-state">
                                <p class="empty-state__title">"Ничего не найдено"</p>
                                <p class="empty-state__text">"Попробуйте изменить запрос."</p>
                                <button
                                    class="btn btn--line"
                                    type="button"
                                    on:click=move |_| clear_handler()
                                >
                                    "Очистить"
                                </button>
                            </div>
                        }
                        .into_any()
                    } else {
                        view! { <ShowcaseSections results=results/> }.into_any()
                    }
                }
            }}
        </main>
    }
}

/// Гостевая главная S-02.
#[component]
pub fn GuestHome() -> impl IntoView {
    let store = expect_context::<DemoStore>();
    let input = RwSignal::new(String::new());
    let navigate = use_navigate();
    let submit_navigate = navigate.clone();
    let submit = move |text: String| {
        let q = (!text.trim().is_empty()).then_some(text.as_str());
        let href = films_href(q, None);
        submit_navigate(&href, Default::default());
    };
    let clear = move || input.set(String::new());

    let clubs_store = store.clone();
    let collections_store = store.clone();
    view! {
        <main class="wrap main">
            {search_form(input, submit, clear)}

            {move || {
                let data = clubs_store.data();
                let clubs = active_clubs(&data);
                if clubs.is_empty() {
                    None
                } else {
                    Some(
                        view! {
                            <section class="shelf" aria-labelledby="active-clubs-title">
                                <div class="section-head">
                                    <h2 class="section-title" id="active-clubs-title">
                                        "Активные клубы"
                                    </h2>
                                </div>
                                {club_list(clubs)}
                            </section>
                        }
                        .into_any(),
                    )
                }
            }}

            {move || {
                let data = collections_store.data();
                let collections = Catalogue::new(&data).showcase().collections;
                if collections.is_empty() {
                    None
                } else {
                    Some(
                        view! {
                            <section class="shelf" aria-labelledby="host-collections-title">
                                <div class="section-head">
                                    <h2 class="section-title" id="host-collections-title">
                                        "Подборки ведущих"
                                    </h2>
                                    <CardLink href="/films?type=collections" class="link-more">
                                        "Все →"
                                    </CardLink>
                                </div>
                                {collection_list(collections)}
                            </section>
                        }
                        .into_any(),
                    )
                }
            }}
        </main>
    }
}
