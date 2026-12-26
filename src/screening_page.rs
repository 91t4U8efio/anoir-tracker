//! Экран S-09 «Показ» `/club/<slug>/screenings/<id>`.

use leptos::prelude::*;
use leptos_router::hooks::use_location;

use crate::demo::{ClubMaterial, ClubScreening, DemoData};
use crate::host_page::NavLink;
use crate::routes::Page;
use crate::screening::{
    discuss_href, feed_material_link_label, feed_materials, find_screening, is_archive,
    is_screening_watched, main_material, main_material_link_label, material_has_url,
    screening_deadline_text, ScreeningError, ScreeningTab,
};
use crate::store::DemoStore;

fn not_found_view(club_slug: &str, error: ScreeningError) -> AnyView {
    let (text, label, href) = match error {
        ScreeningError::ClubNotFound => (
            "Клуб не найден в картотеке.",
            "В картотеку",
            "/films".to_string(),
        ),
        ScreeningError::ScreeningNotFound => (
            "Возможно, ссылка устарела или показ перенесли в другой клуб.",
            "К клубу",
            format!("/club/{club_slug}"),
        ),
    };
    view! {
        <div class="empty-state">
            <p class="empty-state__title">"Показ не найден"</p>
            <p class="empty-state__text">{text}</p>
            <NavLink href=href class="btn btn--line">{label}</NavLink>
        </div>
    }
    .into_any()
}

fn check_icon() -> impl IntoView {
    view! {
        <svg viewBox="0 0 16 16" aria-hidden="true">
            <path
                d="M6.2 11.4 3.4 8.6l-1.2 1.2 4 4 7.6-7.6-1.2-1.2-6.4 6.4Z"
                fill="currentColor"
            />
        </svg>
    }
}

fn pin_icon() -> impl IntoView {
    view! {
        <span class="host-post__pin" role="img" aria-label="Закреплено" title="Закреплено">
            <svg viewBox="0 0 24 24" aria-hidden="true">
                <path
                    d="M16 9V4h1c.55 0 1-.45 1-1s-.45-1-1-1H7c-.55 0-1 .45-1 1s.45 1 1 1h1v5c0 1.66-1.34 3-3 3v2h5.97v7l1 1 1-1v-7H19v-2c-1.66 0-3-1.34-3-3Z"
                    fill="currentColor"
                />
            </svg>
        </span>
    }
}

#[component]
fn ScreeningPoster(#[prop(into)] url: String, #[prop(into)] title: String) -> impl IntoView {
    let failed = RwSignal::new(false);
    let alt = format!("Постер фильма «{title}»");
    move || {
        if failed.get() || url.trim().is_empty() {
            view! {
                <figure class="hero-card__poster poster-fallback" aria-hidden="true"></figure>
            }
            .into_any()
        } else {
            let src = url.clone();
            let alt = alt.clone();
            view! {
                <figure class="hero-card__poster">
                    <img src=src alt=alt on:error=move |_| failed.set(true)/>
                </figure>
            }
            .into_any()
        }
    }
}

fn main_material_view(material: &ClubMaterial) -> AnyView {
    let url = material
        .url
        .as_deref()
        .filter(|value| !value.trim().is_empty())
        .map(str::to_string);
    let label = main_material_link_label(material.kind, url.as_deref());
    let link = url.map(|href| {
        view! {
            <a class="btn btn--primary btn--block main-material__btn" href=href>{label}</a>
        }
    });
    view! {
        <article class="auth-card main-material" aria-labelledby="main-material-title">
            <h2 class="main-material__title" id="main-material-title">
                {material.title.clone()}
            </h2>
            <p class="main-material__text">{material.body.clone()}</p>
            {link}
        </article>
    }
    .into_any()
}

fn host_post_view(material: &ClubMaterial, slug: &str, screening_id: &str) -> AnyView {
    let pinned = material.is_pinned;
    let title = material.title.clone();
    let body = material.body.clone();
    let more = material
        .url
        .as_deref()
        .filter(|value| !value.trim().is_empty() && material_has_url(material))
        .map(|href| {
            let label = feed_material_link_label(material.kind);
            view! {
                <a class="host-post__more" href=href.to_string()>{label}</a>
            }
        });
    let discuss = discuss_href(slug, screening_id, &material.id);
    view! {
        <article class="host-post" class:host-post--pinned=pinned>
            {pinned.then(pin_icon)}
            <h3 class="host-post__title">{title}</h3>
            <p class="host-post__text">{body}</p>
            <div class="host-post__actions">
                {more}
                <NavLink href=discuss class="btn btn--line btn--sm">"Обсудить"</NavLink>
            </div>
        </article>
    }
    .into_any()
}

fn host_content(data: &DemoData, slug: &str, screening_id: &str) -> AnyView {
    let main = main_material(data, screening_id);
    let feed = feed_materials(data, screening_id);
    if main.is_none() && feed.is_empty() {
        return view! {
            <div class="empty-state">
                <p class="empty-state__title">"Ведущий пока ничего не публиковал"</p>
                <p class="empty-state__text">
                    "Здесь появятся его посты и ссылки на материалы и мероприятия, которые помогут понять контекст показа."
                </p>
            </div>
        }
        .into_any();
    }
    let main_view = main.map(main_material_view);
    let feed_view = (!feed.is_empty()).then(|| {
        view! {
            <div class="host-feed">
                {feed
                    .into_iter()
                    .map(|material| host_post_view(material, slug, screening_id))
                    .collect_view()}
            </div>
        }
    });
    view! {
        <>
            {main_view}
            {feed_view}
        </>
    }
    .into_any()
}

fn archive_notice() -> impl IntoView {
    view! {
        <div class="notice">
            <span class="notice__label">"Показ в архиве"</span>
            <p class="notice__text">
                "Новые посты, ответы и голоса закрыты. Обсуждение и вопросы остаются для чтения."
            </p>
        </div>
    }
}

fn placeholder_view(title: &'static str, text: &'static str, archived: bool) -> AnyView {
    view! {
        <>
            {archived.then(archive_notice)}
            <div class="empty-state">
                <p class="empty-state__title">{title}</p>
                <p class="empty-state__text">{text}</p>
            </div>
        </>
    }
    .into_any()
}

fn closed_block_view() -> AnyView {
    view! {
        <div class="closed-block">
            <p class="closed-block__text">
                "Обсуждение откроется после входа и добавления показа к себе"
            </p>
        </div>
    }
    .into_any()
}

fn screening_view(
    store: DemoStore,
    slug: String,
    screening: ClubScreening,
    film_title: String,
    poster_url: String,
    tab: RwSignal<ScreeningTab>,
) -> AnyView {
    let archived = is_archive(&screening);
    let data = store.data();
    let watched = archived || is_screening_watched(&data, store.current_user_id(), &screening.id);
    let deadline = screening_deadline_text(&screening);
    let count = screening.watchers_count;

    let foot = if archived || watched {
        view! {
            <button class="btn btn--secondary btn--sm is-on" type="button" aria-pressed="true">
                {check_icon()}
                {format!(" Добавлено · {count}")}
            </button>
        }
        .into_any()
    } else {
        let store_click = store.clone();
        let screening_id = screening.id.clone();
        let onclick = move |_| {
            store_click.add_screening_watch(&screening_id);
        };
        view! {
            <button
                class="btn btn--line btn--sm"
                type="button"
                aria-pressed="false"
                on:click=onclick
            >
                {format!("Добавить к себе · {count}")}
            </button>
        }
        .into_any()
    };

    let locked = !archived && !watched;
    let content = if locked {
        closed_block_view()
    } else {
        match tab.get() {
            ScreeningTab::Host => host_content(&data, &slug, &screening.id),
            ScreeningTab::Discussion => {
                placeholder_view("Обсуждение", "Здесь появится обсуждение показа.", archived)
            }
            ScreeningTab::Questions => {
                placeholder_view("Вопросы", "Здесь появятся вопросы к показу.", archived)
            }
        }
    };

    let tabs = [
        ScreeningTab::Host,
        ScreeningTab::Discussion,
        ScreeningTab::Questions,
    ];
    let tabs_view = tabs
        .into_iter()
        .map(|item| {
            let active = tab.get() == item;
            view! {
                <button
                    class="tabs__btn"
                    class:is-active=active
                    type="button"
                    role="tab"
                    aria-selected=if active { "true" } else { "false" }
                    aria-current=if active { Some("page") } else { None }
                    on:click=move |_| tab.set(item)
                >
                    {item.label()}
                </button>
            }
        })
        .collect_view();

    view! {
        <section class="hero-card screening-hero" aria-labelledby="screening-title">
            <span class="hero-card__band" aria-hidden="true"></span>
            {archived.then(|| {
                view! {
                    <div class="hero-card__top">
                        <span class="hero-card__eyebrow">"Архив показа"</span>
                        <span class="status-chip">"Архив"</span>
                    </div>
                }
            })}
            <div class="hero-card__layout">
                <div>
                    <h2 class="hero-card__title" id="screening-title">{film_title.clone()}</h2>
                    <p class="hero-card__lead">{screening.host_note.clone()}</p>
                </div>
                <div class="screening-hero__poster-col">
                    <span class="deadline">{deadline}</span>
                    <ScreeningPoster url=poster_url title=film_title/>
                </div>
            </div>
            <div class="hero-card__foot screening-hero__foot">{foot}</div>
        </section>
        <nav class="tabs" role="tablist" aria-label="Разделы показа">
            {tabs_view}
        </nav>
        {content}
    }
    .into_any()
}

/// Показ S-09 `/club/<slug>/screenings/<id>`.
#[component]
pub fn ScreeningPage() -> impl IntoView {
    let store = expect_context::<DemoStore>();
    let location = use_location();
    let pathname = location.pathname;
    let search = location.search;
    let tab = RwSignal::new(ScreeningTab::Host);

    Effect::new(move |_| {
        let _ = pathname.get();
        tab.set(ScreeningTab::from_query(&search.get()));
    });

    view! {
        <main class="wrap main">
            {move || {
                let current = pathname.get();
                let (slug, id) = match Page::from_path(&current) {
                    Page::Screening { slug, id } => (slug, id),
                    _ => (String::new(), String::new()),
                };
                let data = store.data();
                match find_screening(&data, &slug, &id) {
                    Err(error) => not_found_view(&slug, error),
                    Ok((club, screening)) => {
                        let film = data
                            .films
                            .iter()
                            .find(|film| film.id == screening.film_id);
                        let title = film
                            .map(|film| film.title_ru.clone())
                            .unwrap_or_default();
                        let poster_url = film
                            .map(|film| film.poster_url.clone())
                            .unwrap_or_default();
                        screening_view(
                            store.clone(),
                            club.slug.clone(),
                            screening.clone(),
                            title,
                            poster_url,
                            tab,
                        )
                    }
                }
            }}
        </main>
    }
}
