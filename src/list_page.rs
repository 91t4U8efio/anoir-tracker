//! Экраны S-12 «Просмотренные» `/watched` и S-13 «Хочу посмотреть» `/watchlist`.

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use crate::demo::{Film, FilmNote};
use crate::film::{format_rating, poster_available};
use crate::store::DemoStore;

/// Действие нижней строки компактной карточки в «Просмотренных».
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchedAction {
    /// У фильма есть заметка: ссылка на её редактирование.
    OpenNote { href: String },
    /// Заметки нет: ссылка на создание заметки с выбранным фильмом.
    AddNote { href: String },
}

/// Строка метаданных карточки: `1995 · драма · ★ 4,6`.
pub fn film_meta(film: &Film) -> String {
    format!(
        "{} · {} · ★ {}",
        film.year,
        film.genre.to_lowercase(),
        format_rating(film.rating)
    )
}

/// Выбирает действие карточки «Просмотренных» по наличию заметки пользователя.
pub fn watched_action(note: Option<&FilmNote>, film_id: &str) -> WatchedAction {
    match note {
        Some(note) => WatchedAction::OpenNote {
            href: format!("/notes/{}/edit", note.id),
        },
        None => WatchedAction::AddNote {
            href: format!("/notes/new?film={film_id}"),
        },
    }
}

/// Личная оценка заметки, если она задана.
pub fn personal_score(note: Option<&FilmNote>) -> Option<f32> {
    note.and_then(|note| note.rating)
}

#[component]
fn ListLink(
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

#[component]
fn CompactPoster(film: Film) -> impl IntoView {
    let failed = RwSignal::new(false);
    let alt = format!("Постер фильма «{}»", film.title_ru);
    view! {
        {move || {
            if failed.get() || !poster_available(&film) {
                view! {
                    <span
                        class="film-entry__poster poster-fallback"
                        aria-hidden="true"
                    ></span>
                }
                .into_any()
            } else {
                let url = film.poster_url.clone();
                view! {
                    <img
                        class="film-entry__poster"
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
fn CompactCard(film: Film, score: Option<f32>, #[prop(into)] foot: AnyView) -> impl IntoView {
    let film_href = format!("/films/{}", film.id);
    let title = film.title_ru.clone();
    let meta = film_meta(&film);
    view! {
        <article class="film-entry film-entry--compact">
            <ListLink href=film_href class="film-entry__main">
                <CompactPoster film=film/>
                <div class="film-entry__body">
                    <div class="film-entry__head">
                        <h2 class="film-entry__title">{title}</h2>
                        {score
                            .map(|value| {
                                view! {
                                    <span class="review__score">
                                        <span class="review__star" aria-hidden="true">
                                            "★"
                                        </span>
                                        " "
                                        <b>{format_rating(value)}</b>
                                    </span>
                                }
                            })}
                    </div>
                    <span class="film-entry__meta">{meta}</span>
                </div>
            </ListLink>
            <div class="film-entry__foot">{foot}</div>
        </article>
    }
}

/// Экран S-12 «Просмотренные».
#[component]
pub fn WatchedPage() -> impl IntoView {
    let store = expect_context::<DemoStore>();
    view! {
        <main class="wrap main">
            {move || {
                let films = store.watched();
                if films.is_empty() {
                    return view! {
                        <div class="empty-state">
                            <p class="empty-state__title">"Пока пусто"</p>
                            <p class="empty-state__text">
                                "Здесь появятся фильмы, о которых вы написали заметку или отметили просмотр в клубе."
                            </p>
                            <ListLink href="/films" class="btn btn--primary btn--block">
                                "Найти фильм"
                            </ListLink>
                        </div>
                    }
                    .into_any();
                }
                view! {
                    <div class="film-entries">
                        {films
                            .into_iter()
                            .map(|film| {
                                let note = store.note_for_film(&film.id);
                                let score = personal_score(note.as_ref());
                                let foot = match watched_action(note.as_ref(), &film.id) {
                                    WatchedAction::OpenNote { href } => {
                                        view! {
                                            <ListLink href=href class="film-entry__link">
                                                "Открыть заметку →"
                                            </ListLink>
                                        }
                                        .into_any()
                                    }
                                    WatchedAction::AddNote { href } => {
                                        view! {
                                            <ListLink
                                                href=href
                                                class="btn btn--line btn--sm"
                                            >
                                                "Добавить заметку"
                                            </ListLink>
                                        }
                                        .into_any()
                                    }
                                };
                                view! { <CompactCard film=film score=score foot=foot/> }
                            })
                            .collect_view()}
                    </div>
                }
                .into_any()
            }}
        </main>
    }
}

/// Экран S-13 «Хочу посмотреть».
#[component]
pub fn WatchlistPage() -> impl IntoView {
    let store = expect_context::<DemoStore>();
    view! {
        <main class="wrap main">
            {move || {
                let films = store.watchlist();
                if films.is_empty() {
                    return view! {
                        <div class="empty-state">
                            <p class="empty-state__title">"Пока пусто"</p>
                            <p class="empty-state__text">
                                "Отложите фильм, чтобы вернуться к нему позже. Он появится в этом списке."
                            </p>
                            <ListLink href="/films" class="btn btn--primary btn--block">
                                "Найти фильм"
                            </ListLink>
                        </div>
                    }
                    .into_any();
                }
                view! {
                    <div class="film-entries">
                        {films
                            .into_iter()
                            .map(|film| {
                                let note = store.note_for_film(&film.id);
                                let score = personal_score(note.as_ref());
                                let store_remove = store.clone();
                                let film_id = film.id.clone();
                                let remove = move |_| {
                                    store_remove.remove_from_watchlist(&film_id);
                                };
                                let foot = view! {
                                    <button
                                        class="text-action"
                                        type="button"
                                        on:click=remove
                                    >
                                        "Убрать"
                                    </button>
                                }
                                .into_any();
                                view! { <CompactCard film=film score=score foot=foot/> }
                            })
                            .collect_view()}
                    </div>
                }
                .into_any()
            }}
        </main>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo::{demo_date, FilmNote, DEMO_NOW};
    use crate::demo_data::initial_data;

    fn note(id: &str, rating: Option<f32>) -> FilmNote {
        FilmNote {
            id: id.to_string(),
            user_id: "maria".to_string(),
            film_id: "sunrise".to_string(),
            watched_on: demo_date(0),
            rating,
            is_rewatch: false,
            is_liked: false,
            text: String::new(),
            is_published: false,
            created_at: DEMO_NOW.to_string(),
            updated_at: DEMO_NOW.to_string(),
            deleted_at: None,
        }
    }

    #[test]
    fn meta_line_uses_year_lowercase_genre_and_formatted_average() {
        let data = initial_data();
        let sunrise = data.films.iter().find(|film| film.id == "sunrise").unwrap();
        assert_eq!(film_meta(sunrise), "1995 · драма · ★ 4,6");
        let after = data
            .films
            .iter()
            .find(|film| film.id == "after-midnight")
            .unwrap();
        assert_eq!(film_meta(after), "1991 · драма · ★ 4,1");
    }

    #[test]
    fn watched_action_depends_on_note() {
        let note = note("note-sunrise", Some(4.5));
        assert_eq!(
            watched_action(Some(&note), "sunrise"),
            WatchedAction::OpenNote {
                href: "/notes/note-sunrise/edit".to_string()
            }
        );
        assert_eq!(
            watched_action(None, "sunset"),
            WatchedAction::AddNote {
                href: "/notes/new?film=sunset".to_string()
            }
        );
    }

    #[test]
    fn personal_score_only_when_rating_exists() {
        let rated = note("note-sunrise", Some(4.5));
        let unrated = note("note-x", None);
        assert_eq!(personal_score(Some(&rated)), Some(4.5));
        assert_eq!(personal_score(Some(&unrated)), None);
        assert_eq!(personal_score(None), None);
    }
}
