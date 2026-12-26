//! Оболочка приложения: верхняя панель, экраны входа и демо, заглушки и нижняя панель.

use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::hooks::{use_location, use_navigate};
use leptos_router::path;

use crate::catalogue_page::CataloguePage;
use crate::club_page::ClubPage;
use crate::demo::PlaylistKind;
use crate::feed_page::FeedPage;
use crate::film_page::FilmPage;
use crate::host_page::HostPage;
use crate::list_page::{WatchedPage, WatchlistPage};
use crate::note::NoteDraft;
use crate::notes_page::{NoteEditPage, NoteNewPage, NotesPage};
use crate::playlist_editor::PlaylistDraft;
use crate::playlist_editor_page::PlaylistEditorPage;
use crate::playlists_page::{PlaylistPage, PlaylistsPage};
use crate::profile_page::{ProfilePage, SettingsPage};
use crate::routes::{Page, Tab};
use crate::screening_page::ScreeningPage;
use crate::shelf_page::ShelfPage;
use crate::store::DemoStore;
use crate::theme::{apply_theme, resolve_theme, store_theme, stored_theme, Theme};

/// Монтирует приложение в `<body>`.
#[cfg(target_arch = "wasm32")]
pub fn mount() {
    leptos::mount::mount_to_body(App);
    crate::pwa::register_service_worker();
}

/// Корневой компонент.
#[component]
pub fn App() -> impl IntoView {
    #[cfg(target_arch = "wasm32")]
    crate::base::init_from_document();
    let router_base: std::borrow::Cow<'static, str> = crate::base::router_base()
        .map(std::borrow::Cow::Owned)
        .unwrap_or(std::borrow::Cow::Borrowed(""));
    provide_context(DemoStore::new());
    provide_context(RwSignal::new(None::<NoteDraft>));
    provide_context(RwSignal::new(None::<PlaylistDraft>));
    provide_context(RwSignal::new(None::<(String, String)>));
    view! {
        <Router base=router_base>
            <Shell/>
        </Router>
    }
}

#[component]
fn Shell() -> impl IntoView {
    let location = use_location();
    let pathname = location.pathname;
    let search = location.search;
    let page = Memo::new(move |_| Page::from_path(&pathname.get()));

    let theme = RwSignal::new(Theme::Light);
    provide_context(theme);
    Effect::new(move |_| {
        let resolved = resolve_theme(&search.get(), stored_theme().map(Theme::as_str));
        theme.set(resolved);
        apply_theme(resolved);
    });

    Effect::new(move |_| {
        if let Some(document) = web_sys::window().and_then(|w| w.document()) {
            let title = page.get().title();
            document.set_title(&format!("{title} · Киноклуб"));
        }
    });

    let store_nav = expect_context::<DemoStore>();
    let active = move || {
        let current = page.get();
        if let Page::PlaylistPublic(id) = &current {
            let store = expect_context::<DemoStore>();
            if store.is_own_playlist(id) {
                return Some(Tab::Shelf);
            }
        }
        current.tab()
    };

    Effect::new(move |_| {
        let Some(body) = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.body())
        else {
            return;
        };
        let classes = body.class_list();
        let _ = classes.remove_1("notes-page");
        let _ = classes.remove_1("note-edit-page");
        let _ = classes.remove_1("list-page");
        let _ = classes.remove_1("editor-page");
        let _ = classes.remove_1("feed-page");
        let _ = classes.remove_1("influencer-page");
        let _ = classes.remove_1("club-page");
        let _ = classes.remove_1("screening-page");
        match page.get() {
            Page::Feed => {
                let _ = classes.add_1("feed-page");
            }
            Page::Notes => {
                let _ = classes.add_1("notes-page");
            }
            Page::NoteEdit(_) => {
                let _ = classes.add_1("note-edit-page");
            }
            Page::PlaylistPublic(_) => {
                let _ = classes.add_1("list-page");
            }
            Page::PlaylistNew | Page::PlaylistEdit(_) => {
                let _ = classes.add_1("editor-page");
            }
            Page::Host(_) => {
                let _ = classes.add_1("influencer-page");
            }
            Page::Club(_) => {
                let _ = classes.add_1("club-page");
            }
            Page::Screening { .. } => {
                let _ = classes.add_1("screening-page");
            }
            _ => {}
        }
    });

    let history = RwSignal::new(Vec::<String>::new());
    provide_context(history);
    Effect::new(move |_| {
        let path = crate::base::route_path(&pathname.get());
        history.update(|stack| {
            if stack.last().map(String::as_str) != Some(path.as_str()) {
                stack.push(path);
            }
        });
    });

    view! {
        <div class="phone">
            {move || match page.get() {
                Page::Film(_) => view! {
                    <Actionbar title="Фильм" fallback="/films"/>
                }
                .into_any(),
                Page::Notes => view! {
                    <Actionbar title="Заметки" fallback="/"/>
                }
                .into_any(),
                Page::NoteNew => view! {
                    <Actionbar title="Новая заметка" fallback="/"/>
                }
                .into_any(),
                Page::NoteEdit(_) => view! {
                    <Actionbar title="Заметка" fallback="/notes"/>
                }
                .into_any(),
                Page::Watched => view! {
                    <Actionbar title="Просмотренные" fallback="/"/>
                }
                .into_any(),
                Page::Watchlist => view! {
                    <Actionbar title="Хочу посмотреть" fallback="/"/>
                }
                .into_any(),
                Page::Playlists => view! {
                    <Actionbar title="Мои плейлисты" fallback="/"/>
                }
                .into_any(),
                Page::PlaylistPublic(id) => {
                    let is_curated = store_nav
                        .playlist(&id)
                        .is_some_and(|playlist| playlist.kind == PlaylistKind::Curated);
                    let fallback = if store_nav.is_own_playlist(&id) {
                        "/playlists"
                    } else {
                        "/films"
                    };
                    let title = if is_curated { "Подборка" } else { "Плейлист" };
                    view! { <Actionbar title=title fallback=fallback/> }.into_any()
                }
                Page::PlaylistNew => view! {
                    <Actionbar title="Новый плейлист" fallback="/playlists"/>
                }
                .into_any(),
                Page::PlaylistEdit(_) => view! {
                    <Actionbar title="Редактирование плейлиста" fallback="/playlists" long=true/>
                }
                .into_any(),
                Page::Club(slug) => {
                    let title = store_nav
                        .data()
                        .clubs
                        .iter()
                        .find(|club| club.slug == slug)
                        .map(|club| club.title.clone())
                        .unwrap_or_else(|| "Клуб".to_string());
                    view! { <Actionbar title=title fallback="/films"/> }.into_any()
                }
                Page::Screening { slug, .. } => {
                    let fallback = format!("/club/{slug}");
                    view! { <Actionbar title="Показ" fallback=fallback/> }.into_any()
                }
                Page::Settings => view! {
                    <Actionbar title="Настройки" fallback="/profile"/>
                }
                .into_any(),
                _ => view! { <Topbar/> }.into_any(),
            }}

            <Routes fallback=|| view! { <StubPage/> }>
                <Route path=path!("/") view=ShelfPage/>
                <Route path=path!("/demo") view=DemoPage/>
                <Route path=path!("/films") view=CataloguePage/>
                <Route path=path!("/films/:id") view=FilmPage/>
                <Route path=path!("/notes") view=NotesPage/>
                <Route path=path!("/notes/new") view=NoteNewPage/>
                <Route path=path!("/notes/:id/edit") view=NoteEditPage/>
                <Route path=path!("/watched") view=WatchedPage/>
                <Route path=path!("/watchlist") view=WatchlistPage/>
                <Route path=path!("/playlists") view=PlaylistsPage/>
                <Route path=path!("/playlists/new") view=PlaylistEditorPage/>
                <Route path=path!("/playlists/:id/edit") view=PlaylistEditorPage/>
                <Route path=path!("/p/:id") view=PlaylistPage/>
                <Route path=path!("/feed") view=FeedPage/>
                <Route path=path!("/u/:slug") view=HostPage/>
                <Route path=path!("/club/:slug") view=ClubPage/>
                <Route path=path!("/club/:slug/screenings/:id") view=ScreeningPage/>
                <Route path=path!("/profile") view=ProfilePage/>
                <Route path=path!("/settings") view=SettingsPage/>
            </Routes>

            <nav class="tabbar" aria-label="Основная навигация">
                <TabLink href="/feed" label="Лента" tab=Tab::Feed active=active/>
                <TabLink href="/films" label="Картотека" tab=Tab::Catalogue active=active/>
                <TabLink href="/" label="Моя полка" tab=Tab::Shelf active=active/>
            </nav>
        </div>
    }
}

fn is_playlist_picker(pathname: &str, search: &str) -> bool {
    pathname == "/films"
        && crate::params::query_param(search, "pick").as_deref() == Some("playlist")
}

/// Снимает текущий и предыдущий шаг истории приложения и возвращает адрес возврата.
pub(crate) fn take_back_target(
    history: RwSignal<Vec<String>>,
    current: &str,
    fallback: &str,
) -> String {
    let mut stack = history.get_untracked();
    if stack.last().map(String::as_str) == Some(current) {
        stack.pop();
    }
    let previous = stack.pop();
    history.set(stack);
    previous.unwrap_or_else(|| fallback.to_string())
}

#[component]
fn Actionbar(
    #[prop(into)] title: String,
    #[prop(into)] fallback: String,
    #[prop(optional)] long: bool,
) -> impl IntoView {
    let navigate = use_navigate();
    let location = use_location();
    let pathname = location.pathname;
    let history = expect_context::<RwSignal<Vec<String>>>();
    let draft_ctx = expect_context::<RwSignal<Option<PlaylistDraft>>>();
    let onclick = move |_| {
        let current = crate::base::route_path(&pathname.get_untracked());
        if crate::playlist_editor::is_editor_path(&current) {
            draft_ctx.set(None);
        }
        let target = take_back_target(history, &current, &fallback);
        navigate(&target, Default::default());
    };
    let title_class = if long {
        "actionbar__title actionbar__title--long"
    } else {
        "actionbar__title"
    };
    view! {
        <header class="actionbar">
            <div class="wrap actionbar__inner">
                <button class="back" type="button" on:click=onclick>
                    <svg viewBox="0 0 20 20" aria-hidden="true">
                        <path
                            d="M11.8 3.4 5.2 10l6.6 6.6 1.3-1.3L7.8 10l5.3-5.3-1.3-1.3Z"
                            fill="currentColor"
                        />
                    </svg>
                    "Назад"
                </button>
                <h1 class=title_class>{title}</h1>
            </div>
        </header>
    }
}

#[component]
fn Topbar() -> impl IntoView {
    view! {
        <header class="topbar">
            <div class="wrap topbar__inner">
                <AppLink href="/" class="brand"><i></i>"Киноклуб"</AppLink>
                <UserButton/>
            </div>
        </header>
    }
}

#[component]
fn AppLink(
    href: &'static str,
    class: &'static str,
    #[prop(optional)] aria_label: Option<&'static str>,
    #[prop(optional)] title: Option<&'static str>,
    #[prop(optional)] current_path: Option<&'static str>,
    children: Children,
) -> impl IntoView {
    let navigate = use_navigate();
    let location = use_location();
    let pathname = location.pathname;
    let search = location.search;
    let href_attr = crate::base::app_href(href);
    let draft_ctx = expect_context::<RwSignal<Option<PlaylistDraft>>>();
    let onclick = move |ev: web_sys::MouseEvent| {
        if ev.button() != 0 || ev.meta_key() || ev.ctrl_key() || ev.shift_key() || ev.alt_key() {
            return;
        }
        ev.prevent_default();
        let current = crate::base::route_path(&pathname.get_untracked());
        if crate::playlist_editor::is_editor_path(&current)
            || is_playlist_picker(&current, &search.get_untracked())
        {
            draft_ctx.set(None);
        }
        navigate(href, Default::default());
    };
    let is_current = move || {
        current_path.is_some_and(|path| {
            crate::base::route_path(&pathname.get()).trim_end_matches('/') == path
        })
    };
    view! {
        <a
            href=href_attr
            class=class
            aria-label=aria_label
            title=title
            aria-current=move || is_current().then_some("page")
            on:click=onclick
        >
            {children()}
        </a>
    }
}

#[component]
fn UserButton() -> impl IntoView {
    view! {
        <AppLink
            href="/profile"
            class="iconbtn"
            aria_label="Профиль"
            title="Профиль"
            current_path="/profile"
        >
            <svg viewBox="0 0 20 20" aria-hidden="true">
                <circle cx="10" cy="6.7" r="3.2" fill="currentColor"/>
                <path d="M3.8 18c0-3.7 2.6-5.9 6.2-5.9s6.2 2.2 6.2 5.9H3.8Z" fill="currentColor"/>
            </svg>
        </AppLink>
    }
}

#[component]
fn DemoPage() -> impl IntoView {
    let store = expect_context::<DemoStore>();
    let theme = expect_context::<RwSignal<Theme>>();

    let set_theme = move |next: Theme| {
        store_theme(next);
        apply_theme(next);
        theme.set(next);
    };

    view! {
        <main class="wrap main">
            <div class="page-head">
                <h1>"Демо"</h1>
            </div>

            <section class="block" aria-labelledby="demo-theme-title">
                <div class="section-head">
                    <h2 class="section-title" id="demo-theme-title">"Тема"</h2>
                </div>
                <div class="seg" role="group" aria-label="Тема">
                    <button
                        type="button"
                        class="seg__btn"
                        class:is-active=move || theme.get() == Theme::Light
                        aria-pressed=move || if theme.get() == Theme::Light { "true" } else { "false" }
                        on:click=move |_| set_theme(Theme::Light)
                    >
                        "Светлая"
                    </button>
                    <button
                        type="button"
                        class="seg__btn"
                        class:is-active=move || theme.get() == Theme::Dark
                        aria-pressed=move || if theme.get() == Theme::Dark { "true" } else { "false" }
                        on:click=move |_| set_theme(Theme::Dark)
                    >
                        "Тёмная"
                    </button>
                </div>
            </section>

            <section class="block" aria-labelledby="demo-data-title">
                <div class="section-head">
                    <h2 class="section-title" id="demo-data-title">"Данные"</h2>
                </div>
                <button
                    type="button"
                    class="btn btn--line btn--block"
                    on:click={
                        let store = store.clone();
                        move |_| store.reset()
                    }
                >
                    "Сбросить демо-данные"
                </button>
            </section>
        </main>
    }
}

#[component]
fn StubPage() -> impl IntoView {
    let location = use_location();
    let title = move || Page::from_path(&location.pathname.get()).title();
    view! {
        <main class="wrap main">
            <div class="page-head">
                <h1>{title}</h1>
            </div>
        </main>
    }
}

#[component]
fn TabLink(
    href: &'static str,
    label: &'static str,
    tab: Tab,
    active: impl Fn() -> Option<Tab> + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let is_active = move || active() == Some(tab);
    let navigate = use_navigate();
    let location = use_location();
    let pathname = location.pathname;
    let search = location.search;
    let href_attr = crate::base::app_href(href);
    let draft_ctx = expect_context::<RwSignal<Option<PlaylistDraft>>>();
    let onclick = move |ev: web_sys::MouseEvent| {
        if ev.button() != 0 || ev.meta_key() || ev.ctrl_key() || ev.shift_key() || ev.alt_key() {
            return;
        }
        ev.prevent_default();
        let current = crate::base::route_path(&pathname.get_untracked());
        if crate::playlist_editor::is_editor_path(&current)
            || is_playlist_picker(&current, &search.get_untracked())
        {
            draft_ctx.set(None);
        }
        navigate(href, Default::default());
    };
    view! {
        <a
            class="tab"
            class:is-active=is_active
            href=href_attr
            aria-current=move || is_active().then_some("page")
            on:click=onclick
        >
            {match tab {
                Tab::Feed => feed_icon().into_any(),
                Tab::Catalogue => catalogue_icon().into_any(),
                Tab::Shelf => shelf_icon().into_any(),
            }}
            <span>{label}</span>
        </a>
    }
}

fn feed_icon() -> impl IntoView {
    view! {
        <svg viewBox="0 0 20 20" aria-hidden="true">
            <rect x="5" y="1.8" width="10" height="16.4" fill="currentColor"/>
            <g class="cut">
                <rect x="7.4" y="4.1" width="5.2" height="3.1"/>
                <rect x="7.4" y="8.45" width="5.2" height="3.1"/>
                <rect x="7.4" y="12.8" width="5.2" height="3.1"/>
                <rect x="5.7" y="3.1" width="1.2" height="1.3"/>
                <rect x="13.1" y="3.1" width="1.2" height="1.3"/>
                <rect x="5.7" y="7.6" width="1.2" height="1.3"/>
                <rect x="13.1" y="7.6" width="1.2" height="1.3"/>
                <rect x="5.7" y="12.1" width="1.2" height="1.3"/>
                <rect x="13.1" y="12.1" width="1.2" height="1.3"/>
                <rect x="5.7" y="15.9" width="1.2" height="1.3"/>
                <rect x="13.1" y="15.9" width="1.2" height="1.3"/>
            </g>
        </svg>
    }
}

fn catalogue_icon() -> impl IntoView {
    view! {
        <svg viewBox="0 0 20 20" aria-hidden="true">
            <rect x="6.2" y="2.2" width="11.6" height="10.4" fill="currentColor" opacity=".4"/>
            <rect x="4.1" y="4.7" width="11.6" height="10.4" fill="currentColor" opacity=".68"/>
            <rect x="2" y="7.2" width="11.6" height="10.6" fill="currentColor"/>
            <rect x="4.6" y="9.8" width="6.4" height="1.3" class="cut"/>
            <rect x="4.6" y="12.1" width="4.4" height="1.3" class="cut"/>
        </svg>
    }
}

fn shelf_icon() -> impl IntoView {
    view! {
        <svg viewBox="0 0 20 20" aria-hidden="true">
            <rect x="1.5" y="15.2" width="17" height="1.8" fill="currentColor"/>
            <rect x="2.8" y="3.8" width="2.6" height="11.4" fill="currentColor"/>
            <rect x="6.1" y="5" width="2.4" height="10.2" fill="currentColor"/>
            <rect x="10" y="3" width="7" height="12.2" rx="1" fill="currentColor"/>
            <g class="cut">
                <circle cx="13.5" cy="8.8" r="2.3"/>
                <rect x="11.4" y="12.6" width="4.2" height="0.9"/>
                <rect x="3.6" y="6.2" width="1" height="3"/>
            </g>
        </svg>
    }
}
