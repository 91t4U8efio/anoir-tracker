//! Экран S-06: карточка фильма `/films/<id>`.

use leptos::ev;
use leptos::prelude::*;
use leptos_router::hooks::{use_location, use_navigate};

use crate::auth::{login_href, percent_encode};
use crate::demo::{SessionRole, Visibility};
use crate::film::{format_rating, next_rating, poster_available, review_date_label, review_text};
use crate::routes::Page;
use crate::store::DemoStore;

#[component]
fn NavLink(
    #[prop(into)] href: String,
    #[prop(into)] class: String,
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
        <a href=href class=class on:click=onclick>
            {children()}
        </a>
    }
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

fn plural_reviews(count: usize) -> &'static str {
    let n = count % 100;
    let n1 = count % 10;
    if (11..=14).contains(&n) {
        "отзывов"
    } else if n1 == 1 {
        "отзыв"
    } else if (2..=4).contains(&n1) {
        "отзыва"
    } else {
        "отзывов"
    }
}

/// Карточка фильма S-06.
#[component]
pub fn FilmPage() -> impl IntoView {
    let store = expect_context::<DemoStore>();
    let location = use_location();
    let pathname = location.pathname;
    let film_id = Memo::new(move |_| match Page::from_path(&pathname.get()) {
        Page::Film(id) => id,
        _ => String::new(),
    });

    let sheet_open = RwSignal::new(false);
    let poster_failed = RwSignal::new(false);
    let feedback = RwSignal::new(Option::<String>::None);

    Effect::new(move |_| {
        let _ = film_id.get();
        poster_failed.set(false);
    });

    let escape_handle = window_event_listener(ev::keydown, move |ev| {
        if ev.key() == "Escape" {
            sheet_open.set(false);
        }
    });
    on_cleanup(move || escape_handle.remove());

    let store_main = store.clone();
    let store_sheet = store_main.clone();

    view! {
        <main class="wrap main">
            {move || {
                let id = film_id.get();
                let Some(film) = store_main.film(&id) else {
                    return view! {
                        <div class="empty-state">
                            <p class="empty-state__title">"Фильм не найден"</p>
                            <p class="empty-state__text">
                                "Возможно, ссылка устарела или фильм удалён из картотеки."
                            </p>
                            <NavLink href="/films" class="btn btn--line">"В картотеку"</NavLink>
                        </div>
                    }
                    .into_any();
                };

                let navigate = use_navigate();
                let is_guest = store_main.role() == SessionRole::Guest;
                let film_path = format!("/films/{id}");
                let login_target = login_href(Some(&film_path), None);

                let note = store_main.note_for_film(&id);
                let note_href = if is_guest {
                    login_target.clone()
                } else if let Some(note) = &note {
                    format!("/notes/{}/edit", note.id)
                } else {
                    format!("/notes/new?film={}", percent_encode(&id))
                };

                let rating = note.as_ref().and_then(|note| note.rating);

                let alt = format!("Постер фильма «{}»", film.title_ru);
                let poster = if poster_failed.get() || !poster_available(&film) {
                    view! {
                        <div class="film-hero__poster poster-fallback" aria-hidden="true"></div>
                    }
                    .into_any()
                } else {
                    let failed = poster_failed;
                    view! {
                        <img
                            class="film-hero__poster"
                            src=film.poster_url.clone()
                            alt=alt
                            on:error=move |_| failed.set(true)
                        />
                    }
                    .into_any()
                };

                let in_watchlist = store_main.is_in_watchlist(&id);
                let watched = store_main.is_watched(&id);

                let want_class = if in_watchlist {
                    "btn btn--secondary btn--block"
                } else {
                    "btn btn--line btn--block"
                };
                let want_label = if in_watchlist { "В списке" } else { "Хочу посмотреть" };
                let want_pressed = if in_watchlist { "true" } else { "false" };
                let want_aria = in_watchlist.then_some("Убрать из «Хочу посмотреть»");

                let watched_class = if watched {
                    "btn btn--secondary btn--block"
                } else {
                    "btn btn--line btn--block"
                };
                let watched_pressed = if watched { "true" } else { "false" };

                let reviews = store_main.film_reviews(&id);
                let reviews_empty = reviews.is_empty();
                let users = store_main.data().users;
                let current_user_id = store_main.current_user_id();
                let reviews_count = format!("{} {}", reviews.len(), plural_reviews(reviews.len()));

                // Кнопка заметки.
                let nav_note = navigate.clone();
                let note_target = note_href.clone();
                let note_click = move |ev: web_sys::MouseEvent| {
                    if ev.button() != 0
                        || ev.meta_key()
                        || ev.ctrl_key()
                        || ev.shift_key()
                        || ev.alt_key()
                    {
                        return;
                    }
                    ev.prevent_default();
                    nav_note(&note_target, Default::default());
                };

                // Кнопка «Хочу посмотреть».
                let store_want = store_main.clone();
                let nav_want = navigate.clone();
                let login_want = login_target.clone();
                let id_want = id.clone();
                let want_click = move |_| {
                    if store_want.role() == SessionRole::Guest {
                        nav_want(&login_want, Default::default());
                    } else {
                        store_want.toggle_watchlist(&id_want);
                    }
                };

                // Кнопка «Посмотрел».
                let store_watched = store_main.clone();
                let nav_watched = navigate.clone();
                let login_watched = login_target.clone();
                let id_watched = id.clone();
                let watched_click = move |_| {
                    if store_watched.role() == SessionRole::Guest {
                        nav_watched(&login_watched, Default::default());
                    } else {
                        store_watched.toggle_watched(&id_watched);
                    }
                };

                // Кнопка «Добавить в плейлист».
                let store_sheet = store_main.clone();
                let nav_sheet = navigate.clone();
                let login_sheet = login_target.clone();
                let sheet_click = move |_| {
                    if store_sheet.role() == SessionRole::Guest {
                        nav_sheet(&login_sheet, Default::default());
                    } else {
                        feedback.set(None);
                        sheet_open.set(true);
                    }
                };

                let id_stars = id.clone();
                let stars = (1u8..=5)
                    .map(|star| {
                        let store_star = store_main.clone();
                        let nav_star = navigate.clone();
                        let login_star = login_target.clone();
                        let id_star = id_stars.clone();
                        let current = rating;
                        let is_on = current.is_some_and(|value| value >= f32::from(star));
                        let is_half = !is_on
                            && current.is_some_and(|value| value >= f32::from(star) - 0.5);
                        let class = if is_on {
                            "rating__star is-on"
                        } else if is_half {
                            "rating__star is-half"
                        } else {
                            "rating__star"
                        };
                        let symbol = if is_on || is_half { "★" } else { "☆" };
                        let pressed = if is_on || is_half { "true" } else { "false" };
                        let aria = format!("Оценка {star}");
                        let click = move |_| {
                            if store_star.role() == SessionRole::Guest {
                                nav_star(&login_star, Default::default());
                                return;
                            }
                            let current = store_star
                                .note_for_film(&id_star)
                                .and_then(|note| note.rating);
                            match next_rating(current, star) {
                                Some(value) => store_star.rate_film(&id_star, value),
                                None => store_star.clear_film_rating(&id_star),
                            }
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
                    .collect_view();

                let rating_value = rating.map(|value| {
                    view! { <span class="rating__value">{format_rating(value)}</span> }.into_any()
                });

                let film_title = film.title_ru.clone();
                let year = film.year.to_string();
                let genre = film.genre.clone();
                let director = film.director.clone();
                let screenwriters = film.screenwriters.join(", ");
                let cast = film.cast.join(", ");
                let overall_score = format!("★ {}", format_rating(film.rating));
                let votes = format!("{} оценок", film.ratings_count);

                let review_items = reviews
                    .into_iter()
                    .map(|note| {
                        let author = users
                            .iter()
                            .find(|user| user.id == note.user_id)
                            .map(|user| user.display_name.clone())
                            .unwrap_or_default();
                        let avatar = author
                            .chars()
                            .next()
                            .map(|ch| ch.to_uppercase().collect::<String>())
                            .unwrap_or_default();
                        let is_own = current_user_id == Some(note.user_id.as_str());
                        let card_class = if is_own { "review review--own" } else { "review" };
                        let date = review_date_label(&note.watched_on);
                        let score = note.rating.map(|rating| {
                            view! {
                                <span class="review__score">
                                    <span class="review__star" aria-hidden="true">"★"</span>
                                    <b>{format_rating(rating)}</b>
                                </span>
                            }
                            .into_any()
                        });
                        let text = review_text(&note.text);
                        let edit = is_own.then(|| {
                            view! {
                                <NavLink
                                    href=format!("/notes/{}/edit", note.id)
                                    class="review__edit"
                                >
                                    "Редактировать заметку"
                                </NavLink>
                            }
                            .into_any()
                        });
                        view! {
                            <article class=card_class>
                                <div class="review__head">
                                    <div class="review__author">
                                        <span class="review__avatar" aria-hidden="true">
                                            {avatar}
                                        </span>
                                        <span>
                                            <span class="review__name">{author}</span>
                                            <span class="review__meta">{date}</span>
                                        </span>
                                    </div>
                                    {score}
                                </div>
                                <p class="review__text">{text}</p>
                                {edit}
                            </article>
                        }
                    })
                    .collect_view();

                let reviews_block = if reviews_empty {
                    view! {
                        <div class="empty-state">
                            <p class="empty-state__title">"Пока нет отзывов"</p>
                            <p class="empty-state__text">
                                "Здесь появятся опубликованные отзывы."
                            </p>
                        </div>
                    }
                    .into_any()
                } else {
                    view! { <div>{review_items}</div> }.into_any()
                };

                let feedback_block = feedback.get().map(|message| {
                    view! {
                        <div class="notice" role="status">
                            <span class="notice__label">"Плейлист"</span>
                            <p class="notice__text">{message}</p>
                        </div>
                    }
                });

                view! {
                    <section class="film-hero" aria-labelledby="film-title">
                        <div class="film-hero__layout">
                            <div class="film-hero__body">
                                <h2 class="film-hero__title" id="film-title">{film_title}</h2>
                                <span class="film-hero__orig">{film.original_title}</span>
                                <div class="film-hero__rating" aria-label="Общая оценка фильма">
                                    <span class="film-hero__score">{overall_score}</span>
                                    <span class="film-hero__dot" aria-hidden="true">"·"</span>
                                    <span class="film-hero__votes">{votes}</span>
                                </div>
                            </div>
                            {poster}
                        </div>
                    </section>

                    <div class="rate-row" role="group" aria-label="Оценка фильма">
                        <div class="rating__stars">{stars}</div>
                        {rating_value}
                    </div>

                    <section class="block" aria-labelledby="about-title">
                        <div class="section-head">
                            <h2 class="section-title" id="about-title">"О фильме"</h2>
                        </div>
                        <p class="film-desc">{film.synopsis}</p>
                        <dl class="film-credits">
                            <div><dt>"Год"</dt><dd>{year}</dd></div>
                            <div><dt>"Жанр"</dt><dd>{genre}</dd></div>
                            <div><dt>"Режиссёр"</dt><dd>{director}</dd></div>
                            <div><dt>"Сценаристы"</dt><dd>{screenwriters}</dd></div>
                            <div><dt>"В ролях"</dt><dd>{cast}</dd></div>
                        </dl>
                    </section>

                    <div class="film-actions">
                        <a href=note_href class="btn btn--primary btn--block" on:click=note_click>
                            "Написать заметку"
                        </a>
                        <div class="film-actions__pair">
                            <button
                                class=want_class
                                type="button"
                                aria-pressed=want_pressed
                                aria-label=want_aria
                                title=want_aria
                                on:click=want_click
                            >
                                {want_label}
                            </button>
                            <button
                                class=watched_class
                                type="button"
                                aria-pressed=watched_pressed
                                on:click=watched_click
                            >
                                "Посмотрел"
                            </button>
                        </div>
                        <button
                            class="btn btn--line btn--block"
                            type="button"
                            on:click=sheet_click
                        >
                            "＋ Добавить в плейлист"
                        </button>
                    </div>

                    {feedback_block}

                    <section class="block" aria-labelledby="reviews-title">
                        <div class="section-head">
                            <h2 class="section-title" id="reviews-title">"Отзывы"</h2>
                            <span class="meta" style="margin:0">{reviews_count}</span>
                        </div>
                        {reviews_block}
                    </section>
                }
                .into_any()
            }}
        </main>

        {move || {
            if !sheet_open.get() {
                return None;
            }
            let id = film_id.get();
            let _film = store_sheet.film(&id)?;
            let playlists: Vec<_> = store_sheet
                .own_playlists()
                .into_iter()
                .map(|playlist| {
                    let count = store_sheet.playlist_items(&playlist.id).len();
                    let cover = playlist
                        .cover_film_id
                        .as_deref()
                        .and_then(|film_id| store_sheet.film(film_id))
                        .map(|cover| cover.poster_url)
                        .unwrap_or_default();
                    (playlist, count, cover)
                })
                .collect();
            let limit_reached = store_sheet.playlist_limit_reached();
            let film_path = format!("/films/{id}");
            let create_href = format!("/playlists/new?film={}", percent_encode(&id));
            let subscribe_href = format!("/subscribe?next={}", percent_encode(&film_path));

            let items = playlists
                .into_iter()
                .map(|(playlist, count, cover)| {
                    let title = playlist.title.clone();
                    let visibility = match playlist.visibility {
                        Visibility::Private => "приватный",
                        Visibility::Public => "публичный",
                    };
                    let meta = format!("{} {} · {visibility}", count, plural_films(count));
                    let alt = format!("Обложка плейлиста «{}»", playlist.title);
                    let cover_view = if cover.is_empty() {
                        view! {
                            <span class="film-list__poster poster-fallback" aria-hidden="true"></span>
                        }
                        .into_any()
                    } else {
                        view! { <img class="film-list__poster" src=cover alt=alt/> }.into_any()
                    };
                    let store_click = store_sheet.clone();
                    let id_click = id.clone();
                    let playlist_id = playlist.id.clone();
                    let title_click = playlist.title.clone();
                    let click = move |_| {
                        let added =
                            store_click.add_film_to_playlist(&playlist_id, &id_click);
                        let message = if added {
                            format!("Фильм добавлен в «{title_click}».")
                        } else {
                            format!("Фильм уже в плейлисте «{title_click}».")
                        };
                        feedback.set(Some(message));
                        sheet_open.set(false);
                    };
                    view! {
                        <button class="sheet-item" type="button" on:click=click>
                            {cover_view}
                            <span class="sheet-item__body">
                                <span class="sheet-item__title">{title}</span>
                                <span class="sheet-item__meta">{meta}</span>
                            </span>
                            <span class="sheet-item__go" aria-hidden="true">"＋"</span>
                        </button>
                    }
                })
                .collect_view();

            let create_action = if limit_reached {
                view! {
                    <div class="notice" style="margin:10px 0 0">
                        <span class="notice__label">"Лимит бесплатного"</span>
                        <p class="notice__text">
                            "Достигнут лимит 3 плейлиста. Новый плейлист доступен по подписке на клуб."
                        </p>
                    </div>
                    <div class="sheet__actions">
                        <NavLink href=subscribe_href class="btn btn--line btn--block">
                            <svg viewBox="0 0 16 16" aria-hidden="true">
                                <path
                                    d="M4 7V5a4 4 0 0 1 8 0v2h1v7H3V7h1Zm1.5 0h5V5a2.5 2.5 0 0 0-5 0v2Z"
                                    fill="currentColor"
                                />
                            </svg>
                            "Создать новый плейлист"
                        </NavLink>
                    </div>
                }
                .into_any()
            } else {
                view! {
                    <div class="sheet__actions">
                        <NavLink href=create_href class="btn btn--line btn--block">
                            "＋ Создать новый плейлист"
                        </NavLink>
                    </div>
                }
                .into_any()
            };

            Some(view! {
                <div class="sheet-scrim" on:click=move |_| sheet_open.set(false)>
                    <section
                        class="sheet"
                        role="dialog"
                        aria-modal="true"
                        aria-labelledby="playlist-sheet-title"
                        on:click=|ev: web_sys::MouseEvent| ev.stop_propagation()
                    >
                        <div class="sheet__grip" aria-hidden="true"></div>
                        <div class="sheet__head">
                            <h2 class="sheet__title" id="playlist-sheet-title">
                                "Добавить в плейлист"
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
                        <div class="sheet__list">{items}</div>
                        {create_action}
                    </section>
                </div>
            })
        }}
    }
}
