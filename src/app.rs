//! Оболочка приложения: верхняя панель, заглушки маршрутов и нижняя панель.

use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::hooks::{use_location, use_navigate};
use leptos_router::path;

use crate::routes::{Page, Tab};
use crate::store::DemoStore;
use crate::theme::{apply_theme, resolve_theme, stored_theme, Theme};

/// Монтирует приложение в `<body>`.
#[cfg(target_arch = "wasm32")]
pub fn mount() {
    leptos::mount::mount_to_body(App);
}

/// Корневой компонент.
#[component]
pub fn App() -> impl IntoView {
    provide_context(DemoStore::new());
    view! {
        <Router>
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

    let active = move || page.get().tab();
    let signed_in = false;

    view! {
        <div class="phone">
            <header class="topbar">
                <div class="wrap topbar__inner">
                    <AppLink href="/" class="brand"><i></i>"Киноклуб"</AppLink>
                    {if signed_in {
                        view! { <UserButton/> }.into_any()
                    } else {
                        view! { <GuestButton/> }.into_any()
                    }}
                </div>
            </header>

            <Routes fallback=|| view! { <StubPage/> }>
                <Route path=path!("/") view=StubPage/>
                <Route path=path!("/login") view=StubPage/>
                <Route path=path!("/demo") view=StubPage/>
                <Route path=path!("/films") view=StubPage/>
                <Route path=path!("/films/:id") view=StubPage/>
                <Route path=path!("/notes") view=StubPage/>
                <Route path=path!("/notes/new") view=StubPage/>
                <Route path=path!("/notes/:id/edit") view=StubPage/>
                <Route path=path!("/watched") view=StubPage/>
                <Route path=path!("/watchlist") view=StubPage/>
                <Route path=path!("/playlists") view=StubPage/>
                <Route path=path!("/playlists/new") view=StubPage/>
                <Route path=path!("/playlists/:id/edit") view=StubPage/>
                <Route path=path!("/p/:id") view=StubPage/>
                <Route path=path!("/feed") view=StubPage/>
                <Route path=path!("/u/:slug") view=StubPage/>
                <Route path=path!("/club/:slug") view=StubPage/>
                <Route path=path!("/club/:slug/screenings/:id") view=StubPage/>
                <Route path=path!("/profile") view=StubPage/>
                <Route path=path!("/settings") view=StubPage/>
            </Routes>

            <nav class="tabbar" aria-label="Основная навигация">
                <TabLink href="/feed" label="Лента" tab=Tab::Feed active=active/>
                <TabLink href="/films" label="Картотека" tab=Tab::Catalogue active=active/>
                <TabLink href="/" label="Моя полка" tab=Tab::Shelf active=active/>
            </nav>
        </div>
    }
}

#[component]
fn AppLink(
    href: &'static str,
    class: &'static str,
    #[prop(optional)] aria_label: Option<&'static str>,
    #[prop(optional)] title: Option<&'static str>,
    children: Children,
) -> impl IntoView {
    let navigate = use_navigate();
    let onclick = move |ev: web_sys::MouseEvent| {
        if ev.button() != 0 || ev.meta_key() || ev.ctrl_key() || ev.shift_key() || ev.alt_key() {
            return;
        }
        ev.prevent_default();
        navigate(href, Default::default());
    };
    view! {
        <a href=href class=class aria-label=aria_label title=title on:click=onclick>
            {children()}
        </a>
    }
}

#[component]
fn GuestButton() -> impl IntoView {
    view! { <AppLink href="/login" class="login">"Войти"</AppLink> }
}

#[component]
fn UserButton() -> impl IntoView {
    view! {
        <AppLink href="/profile" class="iconbtn" aria_label="Профиль" title="Профиль">
            <svg viewBox="0 0 20 20" aria-hidden="true">
                <circle cx="10" cy="6.7" r="3.2" fill="currentColor"/>
                <path d="M3.8 18c0-3.7 2.6-5.9 6.2-5.9s6.2 2.2 6.2 5.9H3.8Z" fill="currentColor"/>
            </svg>
        </AppLink>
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
    let onclick = move |ev: web_sys::MouseEvent| {
        if ev.button() != 0 || ev.meta_key() || ev.ctrl_key() || ev.shift_key() || ev.alt_key() {
            return;
        }
        ev.prevent_default();
        navigate(href, Default::default());
    };
    view! {
        <a
            class="tab"
            class:is-active=is_active
            href=href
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
