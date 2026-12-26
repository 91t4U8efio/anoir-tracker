//! Экран S-04 «Лента» `/feed`.

use leptos::ev;
use leptos::prelude::*;

use crate::demo::Film;
use crate::feed::{
    self, ClubBlock, ClubEvent, ClubEventKind, FeedCard, FeedFilter, FeedMode, HostBlock,
    PlaylistUpdate, ReviewCard, FEED_PAGE_SIZE,
};
use crate::film::{format_rating, poster_available};
use crate::store::DemoStore;

fn club_avatar_class(preset: &str) -> String {
    let preset = preset.trim();
    if preset.is_empty() {
        "club-avatar".to_string()
    } else {
        format!("club-avatar club-preset-{preset}")
    }
}

fn club_event_class(kind: ClubEventKind) -> &'static str {
    match kind {
        ClubEventKind::HostPost => "club-event club-event--host",
        ClubEventKind::Question => "club-event club-event--question",
        ClubEventKind::Message | ClubEventKind::Announcement | ClubEventKind::Material => {
            "club-event"
        }
    }
}

fn club_event_meta_class(kind: ClubEventKind) -> &'static str {
    match kind {
        ClubEventKind::Question => "club-event__meta club-event__meta--question",
        _ => "club-event__meta",
    }
}

fn club_block_view(block: ClubBlock) -> impl IntoView {
    let href = crate::base::app_href(&block.href());
    let avatar_class = club_avatar_class(&block.bg_preset);
    let events = block
        .events
        .into_iter()
        .map(|event| {
            let class = club_event_class(event.kind);
            let meta_class = club_event_meta_class(event.kind);
            let ClubEvent {
                meta, text, href, ..
            } = event;
            let href = crate::base::app_href(&href);
            view! {
                <a class=class href=href>
                    <span class="club-event__body">
                        <span class=meta_class>{meta}</span>
                        <span class="club-event__text">{text}</span>
                    </span>
                </a>
            }
        })
        .collect_view();
    view! {
        <article class="feed-card club-feed">
            <div class="feed-card__head">
                <div class="club-head">
                    <span class=avatar_class aria-hidden="true">
                        <span class="club-avatar__mark">{block.host_initial}</span>
                    </span>
                    <div>
                        <span class="feed-card__eyebrow">{block.club_title}</span>
                        <span class="feed-card__title">{block.film_title}</span>
                    </div>
                </div>
                <a class="feed-card__more" href=href>"Открыть →"</a>
            </div>
            <div class="club-events">{events}</div>
        </article>
    }
}

#[component]
fn HostAvatar(block: HostBlock) -> impl IntoView {
    let failed = RwSignal::new(false);
    let url = block.avatar_url.unwrap_or_default();
    let alt = format!("Фото ведущего {}", block.name);
    let mark: String = block
        .name
        .chars()
        .next()
        .map(|c| c.to_string())
        .unwrap_or_default();
    move || {
        if failed.get() || url.trim().is_empty() {
            let mark = mark.clone();
            view! {
                <span class="host-avatar host-avatar--fallback" aria-hidden="true">
                    {mark}
                </span>
            }
            .into_any()
        } else {
            let src = url.clone();
            let alt = alt.clone();
            view! {
                <img
                    class="host-avatar"
                    src=src
                    alt=alt
                    on:error=move |_| failed.set(true)
                />
            }
            .into_any()
        }
    }
}

fn host_block_view(block: HostBlock) -> impl IntoView {
    let href = crate::base::app_href(&format!("/u/{}", block.slug));
    let name = block.name.clone();
    let avatar_block = block.clone();
    let events = block
        .events
        .into_iter()
        .map(|event| {
            let href = crate::base::app_href(&event.href);
            view! {
                <a class="club-event" href=href>
                    <span class="club-event__body">
                        <span class="club-event__text">{event.text}</span>
                    </span>
                </a>
            }
        })
        .collect_view();
    view! {
        <article class="feed-card">
            <div class="feed-card__head">
                <div class="club-head">
                    <HostAvatar block=avatar_block/>
                    <div>
                        <span class="feed-card__eyebrow">"Ведущий"</span>
                        <span class="feed-card__title">{name}</span>
                    </div>
                </div>
                <a class="feed-card__more" href=href>"Открыть →"</a>
            </div>
            <div class="club-events">{events}</div>
        </article>
    }
}

fn film_line(film: Film) -> impl IntoView {
    let failed = RwSignal::new(false);
    let href = crate::base::app_href(&format!("/films/{}", film.id));
    let title = film.title_ru.clone();
    let meta = format!("{} · {}", film.year, film.genre.to_lowercase());
    let poster_url = film.poster_url.clone();
    let available = poster_available(&film);
    let poster = move || {
        if failed.get() || !available {
            view! {
                <span class="film-line__poster poster-fallback" aria-hidden="true"></span>
            }
            .into_any()
        } else {
            let src = poster_url.clone();
            view! {
                <img
                    class="film-line__poster"
                    src=src
                    alt=""
                    on:error=move |_| failed.set(true)
                />
            }
            .into_any()
        }
    };
    view! {
        <a class="film-line" href=href>
            {poster}
            <span class="film-line__body">
                <span class="film-line__title">{title}</span>
                <span class="film-line__meta">{meta}</span>
            </span>
        </a>
    }
}

fn playlist_update_view(update: PlaylistUpdate) -> impl IntoView {
    let href = crate::base::app_href(&format!("/p/{}", update.playlist_id));
    let lines = update.films.into_iter().map(film_line).collect_view();
    view! {
        <article class="feed-card">
            <div class="feed-card__head">
                <div>
                    <span class="feed-card__eyebrow">{update.eyebrow}</span>
                    <span class="feed-card__title">{update.title}</span>
                </div>
                <a class="feed-card__more" href=href>"Открыть →"</a>
            </div>
            {lines}
        </article>
    }
}

fn review_card_view(review: ReviewCard) -> impl IntoView {
    let href = crate::base::app_href(&format!("/films/{}#reviews-title", review.film_id));
    let eyebrow = format!("Отзыв · {}", review.author);
    let score = review.rating.map(|rating| {
        view! {
            <span class="review__score">
                <span class="review__star" aria-hidden="true">"★"</span>
                <b>{format_rating(rating)}</b>
            </span>
        }
    });
    let text = (!review.text.is_empty()).then(|| {
        view! { <p class="feed-card__text">{review.text}</p> }
    });
    view! {
        <article class="feed-card feed-review">
            <div class="feed-card__head">
                <div>
                    <span class="feed-card__eyebrow">{eyebrow}</span>
                    <span class="feed-card__title">{review.film_title}</span>
                </div>
                <a class="feed-card__more" href=href>"Открыть →"</a>
            </div>
            {score}
            {text}
        </article>
    }
}

fn render_card(card: FeedCard) -> AnyView {
    match card {
        FeedCard::Club(block) => club_block_view(block).into_any(),
        FeedCard::Host(block) => host_block_view(block).into_any(),
        FeedCard::Playlist(update) => playlist_update_view(update).into_any(),
        FeedCard::Review(review) => review_card_view(review).into_any(),
    }
}

/// Лента S-04 `/feed`.
#[component]
pub fn FeedPage() -> impl IntoView {
    let store = expect_context::<DemoStore>();
    let mode = RwSignal::new(FeedMode::Mine);
    let filter = RwSignal::new(FeedFilter::All);
    let limit = RwSignal::new(FEED_PAGE_SIZE);

    let store_scroll = store.clone();
    let scroll_handle = window_event_listener(ev::scroll, move |_| {
        let Some(window) = web_sys::window() else {
            return;
        };
        let Some(document) = window.document() else {
            return;
        };
        let Some(root) = document.document_element() else {
            return;
        };
        let scroll_y = window.scroll_y().unwrap_or(0.0);
        let inner_height = window
            .inner_height()
            .ok()
            .and_then(|value| value.as_f64())
            .unwrap_or(0.0);
        let scroll_height = f64::from(root.scroll_height());
        if scroll_y + inner_height >= scroll_height - 24.0 {
            let cards = feed::feed_cards(&store_scroll, mode.get_untracked());
            let filtered = feed::filter_cards(&cards, filter.get_untracked());
            let total = filtered.len();
            limit.update(|current| {
                *current = feed::load_more_limit(*current, total);
            });
        }
    });
    on_cleanup(move || scroll_handle.remove());

    let set_mode = move |next: FeedMode| {
        mode.set(next);
        limit.set(FEED_PAGE_SIZE);
    };
    let set_filter = move |next: FeedFilter| {
        filter.set(next);
        limit.set(FEED_PAGE_SIZE);
    };

    view! {
        <main class="wrap main">
            <div class="page-head">
                <h1>"Лента"</h1>
            </div>

            <div class="feed-tools">
                <div class="seg" role="tablist" aria-label="Режим ленты">
                    <button
                        type="button"
                        class="seg__btn"
                        class:is-active=move || mode.get() == FeedMode::Mine
                        role="tab"
                        aria-selected=move || {
                            if mode.get() == FeedMode::Mine { "true" } else { "false" }
                        }
                        on:click=move |_| set_mode(FeedMode::Mine)
                    >
                        "Моё"
                    </button>
                    <button
                        type="button"
                        class="seg__btn"
                        class:is-active=move || mode.get() == FeedMode::Platform
                        role="tab"
                        aria-selected=move || {
                            if mode.get() == FeedMode::Platform { "true" } else { "false" }
                        }
                        on:click=move |_| set_mode(FeedMode::Platform)
                    >
                        "Платформа"
                    </button>
                </div>
                <div class="filters" role="group" aria-label="Фильтры ленты">
                    {[
                        (FeedFilter::All, "Всё"),
                        (FeedFilter::Clubs, "Клубы"),
                        (FeedFilter::Collections, "Подборки"),
                        (FeedFilter::Reviews, "Отзывы"),
                    ]
                    .into_iter()
                    .map(|(value, label)| {
                        view! {
                            <button
                                type="button"
                                class="chip"
                                class:is-active=move || filter.get() == value
                                aria-pressed=move || {
                                    if filter.get() == value { "true" } else { "false" }
                                }
                                on:click=move |_| set_filter(value)
                            >
                                {label}
                            </button>
                        }
                    })
                    .collect_view()}
                </div>
            </div>

            {move || {
                let cards = feed::feed_cards(&store, mode.get());
                if cards.is_empty() {
                    return view! {
                        <div class="empty-state">
                            <p class="empty-state__title">"Пока пусто"</p>
                            <p class="empty-state__text">
                                "Здесь появятся обновления клубов, ведущих, подборок и плейлистов, за которыми вы следите. Переключитесь на «Платформу», чтобы увидеть события всего клуба."
                            </p>
                            <a
                                class="btn btn--primary btn--block"
                                href=crate::base::app_href("/films")
                            >
                                "Найти подборку"
                            </a>
                        </div>
                    }
                    .into_any();
                }

                let filtered = feed::filter_cards(&cards, filter.get());
                if filtered.is_empty() {
                    return view! {
                        <div class="empty-state">
                            <p class="empty-state__title">"Пока пусто"</p>
                            <p class="empty-state__text">"В этом фильтре пока нет событий."</p>
                            <button
                                type="button"
                                class="btn btn--line"
                                on:click=move |_| set_filter(FeedFilter::All)
                            >
                                "Показать всё"
                            </button>
                        </div>
                    }
                    .into_any();
                }

                let visible = feed::feed_slice(&filtered, limit.get());
                view! {
                    <div class="feed-list">
                        {visible.iter().cloned().map(render_card).collect_view()}
                        <div class="note-feed__sentinel" aria-hidden="true"></div>
                    </div>
                }
                .into_any()
            }}
        </main>
    }
}
