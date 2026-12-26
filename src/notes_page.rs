//! Экраны заметок: лента S-15 `/notes`, новая заметка S-16 `/notes/new`
//! и редактирование S-17 `/notes/<id>/edit`.

use leptos::ev;
use leptos::prelude::*;
use leptos_router::hooks::{use_location, use_navigate};

use crate::app::take_back_target;
use crate::demo::Film;
use crate::film::{format_rating, next_rating, poster_available};
use crate::note::{self, NoteDraft};
use crate::params::query_param;
use crate::routes::Page;
use crate::store::DemoStore;

const NOTE_PLACEHOLDER: &str = "Напишите, что запомнилось: мысли, детали, вопросы";

#[component]
fn NoteLink(
    #[prop(into)] href: String,
    #[prop(into)] class: String,
    #[prop(optional)] aria_label: Option<&'static str>,
    #[prop(optional)] title: Option<&'static str>,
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
        <a href=href_attr class=class aria-label=aria_label title=title on:click=onclick>
            {children()}
        </a>
    }
}

#[component]
fn EntryPoster(film: Film) -> impl IntoView {
    let failed = RwSignal::new(false);
    let alt = format!("Постер фильма «{}»", film.title_ru);
    view! {
        {move || {
            if failed.get() || !poster_available(&film) {
                view! { <span class="note-entry__poster poster-fallback" aria-hidden="true"></span> }
                    .into_any()
            } else {
                let url = film.poster_url.clone();
                view! {
                    <img
                        src=url
                        alt=alt.clone()
                        on:error=move |_| failed.set(true)
                    />
                }
                .into_any()
            }
        }}
    }
}

#[component]
fn FilmPoster(film: Film) -> impl IntoView {
    let failed = RwSignal::new(false);
    let alt = format!("Постер фильма «{}»", film.title_ru);
    view! {
        {move || {
            if failed.get() || !poster_available(&film) {
                view! {
                    <span
                        class="note-film__poster poster-fallback"
                        aria-hidden="true"
                    ></span>
                }
                .into_any()
            } else {
                let url = film.poster_url.clone();
                view! {
                    <img
                        class="note-film__poster"
                        src=url
                        alt=alt.clone()
                        on:error=move |_| failed.set(true)
                    />
                }
                .into_any()
            }
        }}
    }
}

#[component]
fn NoteRating(rating: RwSignal<Option<f32>>) -> impl IntoView {
    view! {
        <div class="rating__stars">
            {(1u8..=5)
                .map(|star| {
                    let star_value = f32::from(star);
                    let is_on = move || {
                        rating
                            .get()
                            .is_some_and(|value| value >= star_value)
                    };
                    let is_half = move || {
                        let current = rating.get();
                        !current.is_some_and(|value| value >= star_value)
                            && current.is_some_and(|value| value >= star_value - 0.5)
                    };
                    let class = move || {
                        if is_on() {
                            "rating__star is-on"
                        } else if is_half() {
                            "rating__star is-half"
                        } else {
                            "rating__star"
                        }
                    };
                    let symbol = move || if is_on() || is_half() { "★" } else { "☆" };
                    let pressed = move || if is_on() || is_half() { "true" } else { "false" };
                    let aria = format!("Оценка {star}");
                    let click = move |_| {
                        rating.update(|current| *current = next_rating(*current, star));
                    };
                    view! {
                        <button
                            class=class
                            type="button"
                            aria-label=aria
                            aria-pressed=pressed
                            on:click=click
                        >
                            {symbol}
                        </button>
                    }
                })
                .collect_view()}
        </div>
    }
}

fn rating_value(rating: RwSignal<Option<f32>>) -> impl IntoView {
    move || {
        rating.get().map(|value| {
            view! { <span class="rating__value">{format_rating(value)}</span> }
        })
    }
}

/// Лента заметок S-15.
#[component]
pub fn NotesPage() -> impl IntoView {
    let store = expect_context::<DemoStore>();
    let limit = RwSignal::new(note::FEED_PAGE_SIZE);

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
            let total = store_scroll.notes().len();
            limit.update(|current| {
                *current = note::load_more_limit(*current, total);
            });
        }
    });
    on_cleanup(move || scroll_handle.remove());

    view! {
        <main class="wrap main">
            {move || {
                let notes = store.notes();
                if notes.is_empty() {
                    return view! {
                        <div class="empty-state">
                            <p class="empty-state__title">"Пока пусто"</p>
                            <p class="empty-state__text">
                                "Здесь появятся ваши заметки о просмотрах."
                            </p>
                            <NoteLink href="/notes/new" class="btn btn--primary btn--block">
                                "＋ Новая заметка"
                            </NoteLink>
                        </div>
                    }
                    .into_any();
                }
                let total = notes.len();
                let visible_limit = limit.get();
                let groups = note::group_notes_by_day(note::feed_slice(&notes, visible_limit));
                let has_more = visible_limit < total;
                view! {
                    <div class="note-feed">
                        {groups
                            .into_iter()
                            .map(|group| {
                                let day_id = format!("day-{}", group.date);
                                view! {
                                    <section class="note-day" aria-labelledby=day_id.clone()>
                                        <h2 class="note-day__title" id=day_id.clone()>
                                            {group.label}
                                        </h2>
                                        {group
                                            .notes
                                            .into_iter()
                                            .filter_map(|note| {
                                                let film = store.film(&note.film_id)?;
                                                let href = format!("/notes/{}/edit", note.id);
                                                let score = note.rating.map(|value| {
                                                    view! {
                                                        <span class="review__score">
                                                            <span class="review__star" aria-hidden="true">
                                                                "★"
                                                            </span>
                                                            " "
                                                            <b>{format_rating(value)}</b>
                                                        </span>
                                                    }
                                                });
                                                let text = (!note.text.trim().is_empty()).then(|| {
                                                    view! {
                                                        <span class="note-entry__text">
                                                            {note.text.clone()}
                                                        </span>
                                                    }
                                                });
                                                let status = note.is_published.then(|| {
                                                    view! {
                                                        <span class="note-card__status">
                                                            "Опубликовано как отзыв"
                                                        </span>
                                                    }
                                                });
                                                Some(view! {
                                                    <NoteLink href=href class="note-entry">
                                                        <EntryPoster film=film.clone()/>
                                                        <span class="note-entry__body">
                                                            <span class="note-entry__head">
                                                                <h3>{film.title_ru.clone()}</h3>
                                                                {score}
                                                            </span>
                                                            {text}
                                                            {status}
                                                        </span>
                                                    </NoteLink>
                                                })
                                            })
                                            .collect_view()}
                                    </section>
                                }
                            })
                            .collect_view()}
                    </div>
                    {has_more
                        .then(|| {
                            view! {
                                <div class="note-feed__sentinel" aria-hidden="true"></div>
                            }
                        })}
                }
                .into_any()
            }}
        </main>

        <NoteLink
            href="/notes/new"
            class="fab"
            aria_label="Новая заметка"
            title="Новая заметка"
        >
            "+"
        </NoteLink>
    }
}

/// Новая заметка S-16.
#[component]
pub fn NoteNewPage() -> impl IntoView {
    let store = expect_context::<DemoStore>();
    let draft = expect_context::<RwSignal<Option<NoteDraft>>>();
    let history = expect_context::<RwSignal<Vec<String>>>();
    let navigate = use_navigate();
    let location = use_location();
    let search = location.search;
    let pathname = location.pathname;

    let store_memo = store.clone();
    let film_id = Memo::new(move |_| {
        query_param(&search.get(), "film").filter(|id| store_memo.film(id).is_some())
    });

    let initial_film = film_id.get_untracked();
    let initial_draft = if initial_film.is_some() {
        draft.get_untracked()
    } else {
        draft.set(None);
        None
    };
    let initial_rating = match &initial_draft {
        Some(saved) => saved.rating,
        None => initial_film
            .as_deref()
            .and_then(|id| store.note_for_film(id))
            .and_then(|note| note.rating),
    };
    let text = RwSignal::new(
        initial_draft
            .as_ref()
            .map(|saved| saved.text.clone())
            .unwrap_or_default(),
    );
    let rating = RwSignal::new(initial_rating);
    let error = RwSignal::new(false);

    let pick_click = {
        let navigate = navigate.clone();
        move |ev: web_sys::MouseEvent| {
            if ev.button() != 0 || ev.meta_key() || ev.ctrl_key() || ev.shift_key() || ev.alt_key()
            {
                return;
            }
            ev.prevent_default();
            draft.set(Some(NoteDraft {
                text: text.get_untracked(),
                rating: rating.get_untracked(),
            }));
            navigate("/films?pick=note", Default::default());
        }
    };
    let change_click = {
        let navigate = navigate.clone();
        move |ev: web_sys::MouseEvent| {
            if ev.button() != 0 || ev.meta_key() || ev.ctrl_key() || ev.shift_key() || ev.alt_key()
            {
                return;
            }
            ev.prevent_default();
            draft.set(Some(NoteDraft {
                text: text.get_untracked(),
                rating: rating.get_untracked(),
            }));
            navigate("/films?pick=note", Default::default());
        }
    };

    let submit_navigate = navigate.clone();
    let store_save = store.clone();
    let submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let film = film_id.get_untracked();
        if note::require_film(film.as_deref()).is_err() {
            error.set(true);
            return;
        }
        let Some(film) = film else {
            return;
        };
        error.set(false);
        store_save.save_note(&film, rating.get_untracked(), &text.get_untracked());
        draft.set(None);
        let current = crate::base::route_path(&pathname.get_untracked());
        let target = take_back_target(history, &current, "/");
        submit_navigate(&target, Default::default());
    };

    view! {
        <main class="wrap main">
            <form class="note-form" on:submit=submit>
                {move || {
                    if let Some(id) = film_id.get() {
                        let Some(film) = store.film(&id) else {
                            return view! {
                                <div class="note-film">
                                    <a
                                        class="btn btn--line btn--block"
                                        href=crate::base::app_href("/films?pick=note")
                                        on:click=pick_click.clone()
                                    >
                                        "Выбрать фильм"
                                    </a>
                                </div>
                            }
                            .into_any();
                        };
                        let film_href = format!("/films/{}", film.id);
                        let film_title = film.title_ru.clone();
                        let meta = format!(
                            "{} · {}",
                            film.year,
                            film.genre.to_lowercase()
                        );
                        view! {
                            <div class="note-film">
                                <div class="note-film__card">
                                    <NoteLink href=film_href.clone() class="note-film__poster-link">
                                        <FilmPoster film=film.clone()/>
                                    </NoteLink>
                                    <div class="note-film__body">
                                        <div class="note-film__top">
                                            <NoteLink
                                                href=film_href
                                                class="note-film__title-link"
                                            >
                                                <span class="note-film__title">
                                                    {film_title}
                                                </span>
                                                <span class="note-film__meta">{meta}</span>
                                            </NoteLink>
                                            <a
                                                class="btn btn--line btn--sm note-film__change"
                                                href=crate::base::app_href("/films?pick=note")
                                                on:click=change_click.clone()
                                            >
                                                "Изменить"
                                            </a>
                                        </div>
                                        <div
                                            class="rate-row note-film__rating"
                                            role="group"
                                            aria-label="Оценка от 0,5 до 5 с шагом 0,5"
                                        >
                                            <NoteRating rating=rating/>
                                            {rating_value(rating)}
                                        </div>
                                    </div>
                                </div>
                            </div>
                        }
                        .into_any()
                    } else {
                        view! {
                            <div class="note-film">
                                <a
                                    class="btn btn--line btn--block"
                                    href=crate::base::app_href("/films?pick=note")
                                    on:click=pick_click.clone()
                                >
                                    "Выбрать фильм"
                                </a>
                                {move || {
                                    error
                                        .get()
                                        .then(|| {
                                            view! {
                                                <p class="field-error" id="film-error">
                                                    "Выберите фильм."
                                                </p>
                                            }
                                        })
                                }}
                            </div>
                        }
                        .into_any()
                    }
                }}

                <textarea
                    class="input textarea textarea--note"
                    id="note-text"
                    name="text"
                    rows="5"
                    placeholder=NOTE_PLACEHOLDER
                    prop:value=move || text.get()
                    on:input=move |ev| text.set(event_target_value(&ev))
                ></textarea>

                <button class="btn btn--primary btn--block" type="submit">
                    "Сохранить"
                </button>
            </form>
        </main>
    }
}

/// Редактирование заметки S-17.
#[component]
pub fn NoteEditPage() -> impl IntoView {
    let store = expect_context::<DemoStore>();
    let history = expect_context::<RwSignal<Vec<String>>>();
    let navigate = use_navigate();
    let location = use_location();
    let pathname = location.pathname;

    let note_id = Memo::new(move |_| match Page::from_path(&pathname.get()) {
        Page::NoteEdit(id) => id,
        _ => String::new(),
    });
    let initial_note = store.own_note(&note_id.get_untracked());
    let text = RwSignal::new(
        initial_note
            .as_ref()
            .map(|note| note.text.clone())
            .unwrap_or_default(),
    );
    let rating = RwSignal::new(initial_note.as_ref().and_then(|note| note.rating));
    let published = RwSignal::new(
        initial_note
            .as_ref()
            .map(|note| note.is_published)
            .unwrap_or(false),
    );
    let delete_open = RwSignal::new(false);

    let escape_handle = window_event_listener(ev::keydown, move |ev| {
        if ev.key() == "Escape" {
            delete_open.set(false);
        }
    });
    on_cleanup(move || escape_handle.remove());

    let save_navigate = navigate.clone();
    let store_save = store.clone();
    let save_click = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let id = note_id.get_untracked();
        store_save.update_note(&id, rating.get_untracked(), &text.get_untracked());
        let current = crate::base::route_path(&pathname.get_untracked());
        let target = take_back_target(history, &current, "/notes");
        save_navigate(&target, Default::default());
    };

    let store_publish = store.clone();
    let publish_click = move |_| {
        let id = note_id.get_untracked();
        let next = !published.get_untracked();
        if store_publish.set_note_published(&id, next) {
            published.set(next);
        } else {
            published.set(
                store_publish
                    .own_note(&id)
                    .map(|note| note.is_published)
                    .unwrap_or(false),
            );
        }
    };

    let store_delete = store.clone();
    let delete_navigate = navigate.clone();
    let delete_click = move |_| {
        let id = note_id.get_untracked();
        if store_delete.delete_note(&id) {
            let current = crate::base::route_path(&pathname.get_untracked());
            history.update(|stack| {
                if stack.last().map(String::as_str) == Some(current.as_str()) {
                    stack.pop();
                }
            });
            delete_navigate("/notes", Default::default());
        }
    };

    view! {
        <main class="wrap main">
            {move || {
                let id = note_id.get();
                let Some(note) = store.own_note(&id) else {
                    return view! {
                        <div class="empty-state">
                            <p class="empty-state__title">"Заметка не найдена"</p>
                            <NoteLink href="/notes" class="btn btn--line">
                                "К заметкам"
                            </NoteLink>
                        </div>
                    }
                    .into_any();
                };
                let Some(film) = store.film(&note.film_id) else {
                    return view! {
                        <div class="empty-state">
                            <p class="empty-state__title">"Заметка не найдена"</p>
                            <NoteLink href="/notes" class="btn btn--line">
                                "К заметкам"
                            </NoteLink>
                        </div>
                    }
                    .into_any();
                };
                let film_href = format!("/films/{}", film.id);
                let film_title = film.title_ru.clone();
                let meta = format!(
                    "{} · {}",
                    film.year,
                    film.genre.to_lowercase()
                );
                let is_published = published.get();
                let publish_class = if is_published {
                    "btn btn--line btn--block note-publish is-on"
                } else {
                    "btn btn--line btn--block note-publish"
                };
                let publish_label = if is_published {
                    "Опубликовано"
                } else {
                    "Опубликовать"
                };
                let publish_pressed = if is_published { "true" } else { "false" };
                view! {
                    <form class="note-form note-form--fill" on:submit=save_click.clone()>
                        <div class="note-film">
                            <div class="note-film__card">
                                <NoteLink
                                    href=film_href.clone()
                                    class="note-film__poster-link"
                                >
                                    <FilmPoster film=film.clone()/>
                                </NoteLink>
                                <div class="note-film__body">
                                    <div class="note-film__top">
                                        <NoteLink
                                            href=film_href
                                            class="note-film__title-link"
                                        >
                                            <span class="note-film__title">
                                                {film_title}
                                            </span>
                                            <span class="note-film__meta">{meta}</span>
                                        </NoteLink>
                                    </div>
                                    <div
                                        class="rate-row note-film__rating"
                                        role="group"
                                        aria-label="Оценка от 0,5 до 5 с шагом 0,5"
                                    >
                                        <NoteRating rating=rating/>
                                        {rating_value(rating)}
                                    </div>
                                </div>
                            </div>
                        </div>

                        <div class="note-delete-row">
                            <button
                                class="note-delete"
                                type="button"
                                on:click=move |_| delete_open.set(true)
                            >
                                <svg viewBox="0 0 16 16" aria-hidden="true">
                                    <path
                                        d="M3 4h10v1.5H3V4Zm2-2h6l.6 1.5H14V5H2V3.5h2.4L5 2Zm-.8 4.5h7.6L11.2 14H4.8L4.2 6.5Zm2 1.2v4.6h1V7.7h-1Zm2.6 0v4.6h1V7.7h-1Z"
                                        fill="currentColor"
                                    />
                                </svg>
                                " Удалить заметку"
                            </button>
                        </div>

                        <textarea
                            class="input textarea textarea--note"
                            id="note-text"
                            name="text"
                            rows="5"
                            placeholder=NOTE_PLACEHOLDER
                            prop:value=move || text.get()
                            on:input=move |ev| text.set(event_target_value(&ev))
                        ></textarea>

                        <button class="btn btn--primary btn--block" type="submit">
                            "Сохранить"
                        </button>
                        <button
                            class=publish_class
                            type="button"
                            aria-pressed=publish_pressed
                            on:click=publish_click.clone()
                        >
                            <svg viewBox="0 0 16 16" aria-hidden="true">
                                <circle
                                    cx="8"
                                    cy="8"
                                    r="6"
                                    fill="none"
                                    stroke="currentColor"
                                    stroke-width="1.5"
                                />
                                <ellipse
                                    cx="8"
                                    cy="8"
                                    rx="2.6"
                                    ry="6"
                                    fill="none"
                                    stroke="currentColor"
                                    stroke-width="1.5"
                                />
                                <path
                                    d="M2.5 8h11"
                                    stroke="currentColor"
                                    stroke-width="1.5"
                                />
                            </svg>
                            {publish_label}
                        </button>
                    </form>
                }
                .into_any()
            }}
        </main>

        {move || {
            delete_open
                .get()
                .then(|| {
                    view! {
                        <div
                            class="sheet-scrim"
                            on:click=move |_| delete_open.set(false)
                        >
                            <section
                                class="sheet"
                                role="dialog"
                                aria-modal="true"
                                aria-labelledby="delete-title"
                                on:click=|ev: web_sys::MouseEvent| ev.stop_propagation()
                            >
                                <div class="sheet__grip" aria-hidden="true"></div>
                                <div class="sheet__head">
                                    <h2 class="sheet__title" id="delete-title">
                                        "Удалить заметку?"
                                    </h2>
                                    <button
                                        class="sheet__close"
                                        type="button"
                                        aria-label="Закрыть"
                                        on:click=move |_| delete_open.set(false)
                                    >
                                        "×"
                                    </button>
                                </div>
                                <p class="page-lead">
                                    "Заметка и отзыв исчезнут из списков, профиля и страницы фильма. Это действие нельзя отменить."
                                </p>
                                <div class="sheet__actions">
                                    <button
                                        class="btn btn--secondary btn--block"
                                        type="button"
                                        on:click=delete_click.clone()
                                    >
                                        "Удалить"
                                    </button>
                                    <button
                                        class="btn btn--line btn--block"
                                        type="button"
                                        on:click=move |_| delete_open.set(false)
                                    >
                                        "Отмена"
                                    </button>
                                </div>
                            </section>
                        </div>
                    }
                })
        }}
    }
}
