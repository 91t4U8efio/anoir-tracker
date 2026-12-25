//! Оболочка приложения: верхняя панель, экраны входа и демо, заглушки и нижняя панель.

use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::hooks::{use_location, use_navigate};
use leptos_router::path;

use crate::auth::{login_href, parse_login, LoginState};
use crate::catalogue_page::{CataloguePage, GuestHome};
use crate::demo::SessionRole;
use crate::film_page::FilmPage;
use crate::routes::{Page, Tab};
use crate::store::DemoStore;
use crate::theme::{apply_theme, resolve_theme, store_theme, stored_theme, Theme};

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

    let active = move || page.get().tab();
    let is_login = move || page.get() == Page::Login;
    let is_film = move || matches!(page.get(), Page::Film(_));

    let history = RwSignal::new(Vec::<String>::new());
    provide_context(history);
    Effect::new(move |_| {
        let path = pathname.get();
        history.update(|stack| {
            if stack.last().map(String::as_str) != Some(path.as_str()) {
                stack.push(path);
            }
        });
    });

    view! {
        <div class="phone">
            {move || {
                if is_login() {
                    view! {
                        <header class="actionbar">
                            <div class="wrap actionbar__inner">
                                <h1 class="actionbar__title">"Вход"</h1>
                            </div>
                        </header>
                    }
                    .into_any()
                } else if is_film() {
                    view! { <FilmActionbar/> }.into_any()
                } else {
                    view! { <Topbar/> }.into_any()
                }
            }}

            <Routes fallback=|| view! { <StubPage/> }>
                <Route path=path!("/") view=RootPage/>
                <Route path=path!("/login") view=LoginPage/>
                <Route path=path!("/demo") view=DemoPage/>
                <Route path=path!("/subscribe") view=SubscribePage/>
                <Route path=path!("/films") view=CataloguePage/>
                <Route path=path!("/films/:id") view=FilmPage/>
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
fn FilmActionbar() -> impl IntoView {
    let navigate = use_navigate();
    let location = use_location();
    let pathname = location.pathname;
    let history = expect_context::<RwSignal<Vec<String>>>();
    let onclick = move |_| {
        let current = pathname.get_untracked();
        let target = {
            let mut stack = history.get_untracked();
            if stack.last().map(String::as_str) == Some(current.as_str()) {
                stack.pop();
            }
            let previous = stack.pop();
            history.set(stack);
            previous.unwrap_or_else(|| "/films".to_string())
        };
        navigate(&target, Default::default());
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
                <h1 class="actionbar__title">"Фильм"</h1>
            </div>
        </header>
    }
}

#[component]
fn Topbar() -> impl IntoView {
    let store = expect_context::<DemoStore>();
    view! {
        <header class="topbar">
            <div class="wrap topbar__inner">
                <AppLink href="/" class="brand"><i></i>"Киноклуб"</AppLink>
                {move || {
                    if store.role() == SessionRole::Guest {
                        view! { <GuestButton/> }.into_any()
                    } else {
                        view! { <UserButton/> }.into_any()
                    }
                }}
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
    let location = use_location();
    let pathname = location.pathname;
    let search = location.search;
    let navigate = use_navigate();
    let target = move || {
        let mut current = pathname.get_untracked();
        let query = search.get_untracked();
        if !query.is_empty() {
            if !query.starts_with('?') {
                current.push('?');
            }
            current.push_str(&query);
        }
        login_href(Some(&current), None)
    };
    let href = target;
    let onclick = move |ev: web_sys::MouseEvent| {
        if ev.button() != 0 || ev.meta_key() || ev.ctrl_key() || ev.shift_key() || ev.alt_key() {
            return;
        }
        ev.prevent_default();
        let next = target();
        navigate(&next, Default::default());
    };
    view! { <a href=href class="login" on:click=onclick>"Войти"</a> }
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
fn LoginPage() -> impl IntoView {
    let location = use_location();
    let search = location.search;
    view! {
        <main class="wrap main">
            {move || match parse_login(&search.get()).state {
                LoginState::Ready => view! { <LoginReady/> }.into_any(),
                LoginState::Expired => view! { <LoginExpired/> }.into_any(),
                LoginState::MiniApp => view! { <LoginMiniApp/> }.into_any(),
            }}
        </main>
    }
}

#[component]
fn LoginReady() -> impl IntoView {
    let location = use_location();
    let search = location.search;
    let store = expect_context::<DemoStore>();
    let navigate = use_navigate();
    let onclick = move |_: web_sys::MouseEvent| {
        let destination = parse_login(&search.get_untracked()).destination();
        store.set_role(SessionRole::Paid);
        navigate(&destination, Default::default());
    };
    view! {
        <section class="auth-card" aria-labelledby="login-title">
            <span class="auth-card__eyebrow">"Киноклуб · без пароля"</span>
            <h2 class="auth-card__title" id="login-title">"Вход через Telegram"</h2>
            <p class="auth-card__lead">
                "Откроется Telegram-бот. Подтвердите вход там, и вы вернётесь на нужный экран."
            </p>
            <button class="btn btn--primary btn--block auth-card__btn" type="button" on:click=onclick>
                "Войти через Telegram"
            </button>
        </section>

        <div class="waiting" role="status">
            <span class="waiting__dot" aria-hidden="true"></span>
            <span class="waiting__body">
                <span class="waiting__title">"Ожидаем подтверждение в боте…"</span>
                <span class="waiting__text">
                    "Ссылка одноразовая. После подтверждения она перестанет работать."
                </span>
            </span>
        </div>

        <section class="block" aria-labelledby="steps-title">
            <div class="section-head">
                <h2 class="section-title" id="steps-title">"Как войти"</h2>
            </div>
            <div class="info-card">
                <div class="info-row"><b>"1"</b><span>"Нажмите «Войти через Telegram»."</span></div>
                <div class="info-row"><b>"2"</b><span>"Подтвердите вход в Telegram-боте."</span></div>
                <div class="info-row">
                    <b>"3"</b>
                    <span>"Вернитесь в приложение. Экран откроется сам."</span>
                </div>
            </div>
        </section>
    }
}

#[component]
fn LoginNotice(kind: LoginNoticeKind) -> impl IntoView {
    let location = use_location();
    let search = location.search;
    let navigate = use_navigate();
    let label = match kind {
        LoginNoticeKind::Expired => "Ссылка не действует",
        LoginNoticeKind::MiniApp => "Вход из Mini App не выполнен",
    };
    let text = match kind {
        LoginNoticeKind::Expired => {
            "Одноразовая ссылка истекла или уже использована. Получите новую ссылку и подтвердите вход в боте."
        }
        LoginNoticeKind::MiniApp => {
            "Не удалось проверить данные входа. Возможно, они устарели. Войдите через сайт."
        }
    };
    let eyebrow = match kind {
        LoginNoticeKind::Expired => "Киноклуб · без пароля",
        LoginNoticeKind::MiniApp => "Киноклуб · запасной вход",
    };
    let title = match kind {
        LoginNoticeKind::Expired => "Вход через Telegram",
        LoginNoticeKind::MiniApp => "Вход через сайт",
    };
    let lead = match kind {
        LoginNoticeKind::Expired => {
            "Новая ссылка откроет Telegram-бота. Подтвердите вход там, и вы вернётесь на нужный экран."
        }
        LoginNoticeKind::MiniApp => {
            "Войдите через Telegram на сайте. После входа вернём вас в приложение."
        }
    };
    let button = match kind {
        LoginNoticeKind::Expired => "Получить новую ссылку",
        LoginNoticeKind::MiniApp => "Войти через сайт",
    };
    let href = move || {
        let params = parse_login(&search.get());
        login_href(params.next.as_deref(), params.intent.as_deref())
    };
    let target = href;
    let onclick = move |ev: web_sys::MouseEvent| {
        if ev.button() != 0 || ev.meta_key() || ev.ctrl_key() || ev.shift_key() || ev.alt_key() {
            return;
        }
        ev.prevent_default();
        let href = target();
        navigate(&href, Default::default());
    };
    view! {
        <div class="notice" role="alert">
            <span class="notice__label">{label}</span>
            <p class="notice__text">{text}</p>
        </div>

        <section class="auth-card" aria-labelledby="login-title">
            <span class="auth-card__eyebrow">{eyebrow}</span>
            <h2 class="auth-card__title" id="login-title">{title}</h2>
            <p class="auth-card__lead">{lead}</p>
            <a class="btn btn--primary btn--block auth-card__btn" href=href on:click=onclick>
                {button}
            </a>
        </section>
    }
}

#[derive(Clone, Copy)]
enum LoginNoticeKind {
    Expired,
    MiniApp,
}

#[component]
fn LoginExpired() -> impl IntoView {
    view! { <LoginNotice kind=LoginNoticeKind::Expired/> }
}

#[component]
fn LoginMiniApp() -> impl IntoView {
    view! { <LoginNotice kind=LoginNoticeKind::MiniApp/> }
}

const ROLES: [(SessionRole, &str, &str); 4] = [
    (SessionRole::Guest, "Гость", "без входа"),
    (
        SessionRole::Free,
        "Бесплатный",
        "Мария К. без активной подписки",
    ),
    (
        SessionRole::Paid,
        "Платный",
        "Мария К. с активной подпиской",
    ),
    (SessionRole::Host, "Ведущий", "Ануар Тлегенов"),
];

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

            <section class="block" aria-labelledby="demo-role-title">
                <div class="section-head">
                    <h2 class="section-title" id="demo-role-title">"Роль"</h2>
                </div>
                <div class="info-card">
                    {ROLES
                        .into_iter()
                        .map(|(role, title, hint)| {
                            let store_on = store.clone();
                            let is_on = move || store_on.role() == role;
                            let store_pressed = store.clone();
                            let pressed = move || {
                                if store_pressed.role() == role {
                                    "true"
                                } else {
                                    "false"
                                }
                            };
                            let store_click = store.clone();
                            view! {
                                <button
                                    type="button"
                                    class="info-row demo-option"
                                    class:is-on=is_on
                                    aria-pressed=pressed
                                    on:click=move |_| store_click.set_role(role)
                                >
                                    <b>{role_mark(role)}</b>
                                    <span>
                                        <span class="demo-option__title">{title}</span>
                                        <span class="demo-option__hint">{hint}</span>
                                    </span>
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
            </section>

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

fn role_mark(role: SessionRole) -> &'static str {
    match role {
        SessionRole::Guest => "—",
        SessionRole::Free => "F",
        SessionRole::Paid => "P",
        SessionRole::Host => "H",
    }
}

#[component]
fn SubscribePage() -> impl IntoView {
    view! {
        <main class="wrap main">
            <div class="page-head">
                <h1>"Подписка на клуб"</h1>
            </div>
            <p class="page-lead">"Оплата подписки в демо недоступна."</p>
            <div class="block" style="margin-top: 14px">
                <AppLink href="/demo" class="btn btn--primary">"Открыть демо"</AppLink>
            </div>
        </main>
    }
}

#[component]
fn RootPage() -> impl IntoView {
    let store = expect_context::<DemoStore>();
    move || {
        if store.role() == SessionRole::Guest {
            view! { <GuestHome/> }.into_any()
        } else {
            view! { <StubPage/> }.into_any()
        }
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
