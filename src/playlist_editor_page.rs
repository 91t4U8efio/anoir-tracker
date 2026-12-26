//! Экран S-14: новый и существующий плейлист `/playlists/new`, `/playlists/<id>/edit`.

use leptos::ev;
use leptos::prelude::*;
use leptos_router::hooks::{use_location, use_navigate};

use crate::app::take_back_target;
use crate::demo::{Film, Visibility};
use crate::film::{format_rating, poster_available};
use crate::params::query_param;
use crate::playlist_editor::{effective_cover, move_film, validate_title, PlaylistDraft};
use crate::routes::Page;
use crate::shelf_page::films_count_label;
use crate::store::DemoStore;

#[component]
fn EditorLink(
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
fn EditFilmPoster(film: Film) -> impl IntoView {
    let failed = RwSignal::new(false);
    let alt = format!("Постер фильма «{}»", film.title_ru);
    view! {
        {move || {
            if failed.get() || !poster_available(&film) {
                view! {
                    <span class="edit-film__poster poster-fallback" aria-hidden="true"></span>
                }
                .into_any()
            } else {
                let url = film.poster_url.clone();
                view! {
                    <img
                        class="edit-film__poster"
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
fn CoverOption(film: Film, selected: bool, cover: RwSignal<Option<String>>) -> impl IntoView {
    let failed = RwSignal::new(false);
    let film_id = film.id.clone();
    let aria = format!("Обложка: постер фильма «{}»", film.title_ru);
    let class = if selected {
        "cover-opt is-selected"
    } else {
        "cover-opt"
    };
    let pressed = if selected { "true" } else { "false" };
    let click = move |_| cover.set(Some(film_id.clone()));
    view! {
        <button
            class=class
            type="button"
            aria-pressed=pressed
            aria-label=aria
            on:click=click
        >
            {move || {
                if failed.get() || !poster_available(&film) {
                    view! {
                        <span
                            class="cover-opt__fallback poster-fallback"
                            aria-hidden="true"
                        ></span>
                    }
                    .into_any()
                } else {
                    let url = film.poster_url.clone();
                    view! {
                        <img src=url alt="" on:error=move |_| failed.set(true)/>
                    }
                    .into_any()
                }
            }}
            {selected
                .then(|| {
                    view! {
                        <span class="cover-opt__check" aria-hidden="true">"✓"</span>
                    }
                })}
        </button>
    }
}

fn draft_snapshot(
    editing_id: &Option<String>,
    from_film_id: &Option<String>,
    title: RwSignal<String>,
    description: RwSignal<String>,
    cover: RwSignal<Option<String>>,
    films: RwSignal<Vec<String>>,
) -> PlaylistDraft {
    let film_ids = films.get_untracked();
    let cover = effective_cover(cover.get_untracked(), &film_ids);
    PlaylistDraft {
        editing_id: editing_id.clone(),
        title: title.get_untracked(),
        description: description.get_untracked(),
        cover_film_id: cover,
        film_ids,
        from_film_id: from_film_id.clone(),
    }
}

/// Экран S-14 для нового и существующего плейлиста.
#[component]
pub fn PlaylistEditorPage() -> impl IntoView {
    let store = expect_context::<DemoStore>();
    let location = use_location();
    let pathname = location.pathname;
    let page = Memo::new(move |_| Page::from_path(&pathname.get()));
    view! {
        {move || match page.get() {
            Page::PlaylistEdit(id) if !store.is_own_playlist(&id) => {
                view! {
                    <main class="wrap main">
                        <div class="empty-state">
                            <p class="empty-state__title">"Плейлист не найден"</p>
                            <p class="empty-state__text">
                                "Возможно, ссылка устарела или плейлист удалён."
                            </p>
                            <EditorLink href="/playlists" class="btn btn--line">
                                "К плейлистам"
                            </EditorLink>
                        </div>
                    </main>
                }
                .into_any()
            }
            Page::PlaylistEdit(id) => {
                view! { <PlaylistEditorForm editing_id=Some(id)/> }.into_any()
            }
            _ => view! { <PlaylistEditorForm editing_id=None/> }.into_any(),
        }}
    }
}

#[component]
fn PlaylistEditorForm(editing_id: Option<String>) -> impl IntoView {
    let store = expect_context::<DemoStore>();
    let draft_ctx = expect_context::<RwSignal<Option<PlaylistDraft>>>();
    let history = expect_context::<RwSignal<Vec<String>>>();
    let confirmation = expect_context::<RwSignal<Option<(String, String)>>>();
    let navigate = use_navigate();
    let location = use_location();
    let pathname = location.pathname;
    let search = location.search;

    let initial_query_film = if editing_id.is_none() {
        query_param(&search.get_untracked(), "film").filter(|id| store.film(id).is_some())
    } else {
        None
    };
    let restored = if editing_id.is_none() && initial_query_film.is_some() {
        if draft_ctx.get_untracked().is_some() {
            draft_ctx.set(None);
        }
        None
    } else {
        draft_ctx
            .get_untracked()
            .filter(|draft| draft.editing_id == editing_id)
    };
    let initial = if let Some(draft) = restored {
        draft
    } else if let Some(id) = editing_id.as_deref() {
        if let Some(playlist) = store.playlist(id) {
            let film_ids: Vec<String> = store
                .playlist_items(id)
                .into_iter()
                .map(|item| item.film_id)
                .collect();
            let cover = effective_cover(playlist.cover_film_id.clone(), &film_ids);
            PlaylistDraft {
                editing_id: Some(id.to_string()),
                title: playlist.title,
                description: playlist.description,
                cover_film_id: cover,
                film_ids,
                from_film_id: None,
            }
        } else {
            PlaylistDraft::default()
        }
    } else {
        let mut draft = PlaylistDraft::default();
        if let Some(film_id) = initial_query_film.clone() {
            draft.add_film(&film_id);
            draft.cover_film_id = Some(film_id.clone());
            draft.from_film_id = Some(film_id);
        }
        draft
    };

    let from_film_id = initial.from_film_id.clone();
    let title = RwSignal::new(initial.title);
    let description = RwSignal::new(initial.description);
    let films = RwSignal::new(initial.film_ids);
    let cover = RwSignal::new(initial.cover_film_id);
    let error = RwSignal::new(false);
    let copied = RwSignal::new(false);
    let delete_open = RwSignal::new(false);
    let published = RwSignal::new(
        editing_id
            .as_deref()
            .and_then(|id| store.playlist(id))
            .is_some_and(|playlist| playlist.visibility == Visibility::Public),
    );
    let drag_index = RwSignal::new(Option::<usize>::None);

    let escape_handle = window_event_listener(ev::keydown, move |ev| {
        if ev.key() == "Escape" {
            delete_open.set(false);
        }
    });
    on_cleanup(move || escape_handle.remove());

    let editing_for_add = editing_id.clone();
    let from_for_add = from_film_id.clone();
    let navigate_add = navigate.clone();
    let add_click = move |ev: web_sys::MouseEvent| {
        if ev.button() != 0 || ev.meta_key() || ev.ctrl_key() || ev.shift_key() || ev.alt_key() {
            return;
        }
        ev.prevent_default();
        let draft = draft_snapshot(
            &editing_for_add,
            &from_for_add,
            title,
            description,
            cover,
            films,
        );
        draft_ctx.set(Some(draft));
        navigate_add("/films?pick=playlist", Default::default());
    };

    let editing_for_save = editing_id.clone();
    let from_for_save = from_film_id.clone();
    let store_save = store.clone();
    let navigate_save = navigate.clone();
    let submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let Ok(trimmed) = validate_title(&title.get_untracked()) else {
            error.set(true);
            return;
        };
        error.set(false);
        title.set(trimmed.clone());
        let mut draft = draft_snapshot(
            &editing_for_save,
            &from_for_save,
            title,
            description,
            cover,
            films,
        );
        draft.title = trimmed;
        let result = match editing_for_save.as_deref() {
            Some(id) => store_save
                .update_playlist(id, &draft)
                .map(|_| id.to_string()),
            None => store_save.create_playlist(&draft),
        };
        let Ok(created_id) = result else {
            error.set(true);
            return;
        };
        draft_ctx.set(None);
        let current = crate::base::route_path(&pathname.get_untracked());
        let target = take_back_target(history, &current, "/playlists");
        if editing_for_save.is_none() {
            if let Some(film_id) = from_for_save.as_deref() {
                if target == format!("/films/{film_id}") {
                    let film_title = store_save
                        .film(film_id)
                        .map(|film| film.title_ru)
                        .unwrap_or_default();
                    let playlist_title = store_save
                        .playlist(&created_id)
                        .map(|playlist| playlist.title)
                        .unwrap_or_default();
                    confirmation.set(Some((
                        film_id.to_string(),
                        format!(
                            "Плейлист «{playlist_title}» создан, фильм «{film_title}» добавлен."
                        ),
                    )));
                }
            }
        }
        navigate_save(&target, Default::default());
    };

    let editing_for_delete = editing_id.clone();
    let store_delete = store.clone();
    let navigate_delete = navigate.clone();
    let delete_click = move |_| {
        let Some(id) = editing_for_delete.as_deref() else {
            return;
        };
        if store_delete.delete_playlist(id) {
            draft_ctx.set(None);
            delete_open.set(false);
            let current = crate::base::route_path(&pathname.get_untracked());
            history.update(|stack| {
                if stack.last().map(String::as_str) == Some(current.as_str()) {
                    stack.pop();
                }
            });
            navigate_delete("/playlists", Default::default());
        }
    };

    let editing_for_publish = editing_id.clone();
    let store_publish = store.clone();
    let publish_click = move |_| {
        let Some(id) = editing_for_publish.as_deref() else {
            return;
        };
        let next = !published.get_untracked();
        if store_publish.set_playlist_visibility(id, next) {
            published.set(next);
        } else {
            published.set(
                store_publish
                    .playlist(id)
                    .is_some_and(|playlist| playlist.visibility == Visibility::Public),
            );
        }
    };

    let sheet_id = editing_id.clone();
    let store_sheet = store.clone();
    let add_click_empty = add_click.clone();
    let add_click_bottom = add_click.clone();
    let delete_click_sheet = delete_click.clone();

    let show_controls = editing_id.is_some();
    let link_id = editing_id.clone();
    let store_cover = store.clone();
    let store_films = store.clone();

    view! {
        <main class="wrap main">
            <form class="editor-form" id="playlist-form" on:submit=submit>
                <label class="field">
                    <span class="field-label">"Название"</span>
                    <input
                        class=move || {
                            if error.get() { "input is-error" } else { "input" }
                        }
                        id="pl-title"
                        name="title"
                        type="text"
                        placeholder="Например, «Вечернее кино»"
                        prop:value=move || title.get()
                        aria-invalid=move || if error.get() { "true" } else { "false" }
                        aria-describedby=move || if error.get() { "title-error" } else { "" }
                        on:input=move |ev| {
                            title.set(event_target_value(&ev));
                            if error.get_untracked() {
                                error.set(false);
                            }
                        }
                    />
                    {move || {
                        error
                            .get()
                            .then(|| {
                                view! {
                                    <p class="field-error" id="title-error">
                                        "Введите название плейлиста."
                                    </p>
                                }
                            })
                    }}
                </label>

                <label class="field">
                    <span class="field-label">"Описание"</span>
                    <textarea
                        class="input textarea textarea--sm"
                        id="pl-desc"
                        name="description"
                        rows="3"
                        placeholder="Коротко о том, зачем эти фильмы"
                        prop:value=move || description.get()
                        on:input=move |ev| description.set(event_target_value(&ev))
                    ></textarea>
                </label>

                {move || {
                    let ids = films.get();
                    let store = store_cover.clone();
                    if ids.is_empty() {
                        view! {
                            <fieldset class="fieldset-reset cover-field">
                                <legend class="field-label">"Обложка"</legend>
                                <p class="cover-empty">
                                    "Обложка появится после первого фильма — ей станет постер одного из фильмов плейлиста."
                                </p>
                            </fieldset>
                        }
                        .into_any()
                    } else {
                        let selected = effective_cover(cover.get(), &ids);
                        let options = ids
                            .iter()
                            .filter_map(|film_id| {
                                let film = store.film(film_id)?;
                                let is_selected =
                                    selected.as_deref() == Some(film.id.as_str());
                                Some(
                                    view! {
                                        <CoverOption
                                            film=film
                                            selected=is_selected
                                            cover=cover
                                        />
                                    },
                                )
                            })
                            .collect_view();
                        view! {
                            <fieldset class="fieldset-reset cover-field">
                                <legend class="field-label">"Обложка"</legend>
                                <div
                                    class="cover-grid"
                                    role="group"
                                    aria-label="Выбор обложки"
                                >
                                    {options}
                                </div>
                                <span class="field-hint">
                                    "Обложка — постер одного из фильмов плейлиста."
                                </span>
                            </fieldset>
                        }
                        .into_any()
                    }
                }}

                {move || {
                    let ids = films.get();
                    let store = store_films.clone();
                    let count = films_count_label(ids.len());
                    let body = if ids.is_empty() {
                        view! {
                            <div class="empty-state editor-empty">
                                <p class="empty-state__title">"Фильмов пока нет"</p>
                                <p class="empty-state__text">
                                    "Добавьте первый фильм из картотеки — он появится в списке, а его постер можно будет выбрать обложкой."
                                </p>
                                <a
                                    class="btn btn--line btn--sm"
                                    href=crate::base::app_href("/films?pick=playlist")
                                    on:click=add_click_empty.clone()
                                >
                                    "＋ Добавить фильм"
                                </a>
                            </div>
                        }
                        .into_any()
                    } else {
                        let rows = ids
                            .iter()
                            .enumerate()
                            .filter_map(|(index, film_id)| {
                                let film = store.film(film_id)?;
                                let title_text = film.title_ru.clone();
                                let score = store
                                    .note_for_film(&film.id)
                                    .and_then(|note| note.rating)
                                    .map(|rating| {
                                        view! {
                                            <span class="review__score">
                                                <span class="review__star" aria-hidden="true">
                                                    "★"
                                                </span>
                                                " "
                                                <b>{format_rating(rating)}</b>
                                            </span>
                                        }
                                    });
                                let meta = format!(
                                    "{} · {} · ★ {}",
                                    film.year,
                                    film.genre.to_lowercase(),
                                    format_rating(film.rating)
                                );
                                let drag_label = format!("Перетащить фильм «{title_text}»");
                                let remove_label =
                                    format!("Убрать фильм «{title_text}» из плейлиста");
                                let start = move |ev: web_sys::DragEvent| {
                                    drag_index.set(Some(index));
                                    if let Some(data) = ev.data_transfer() {
                                        let _ = data.set_data("text/plain", &index.to_string());
                                        data.set_effect_allowed("move");
                                    }
                                };
                                let over = move |ev: web_sys::DragEvent| {
                                    ev.prevent_default();
                                    if let Some(data) = ev.data_transfer() {
                                        data.set_drop_effect("move");
                                    }
                                };
                                let drop_handler = move |ev: web_sys::DragEvent| {
                                    ev.prevent_default();
                                    let from = drag_index.get_untracked().or_else(|| {
                                        ev.data_transfer().and_then(|data| {
                                            data.get_data("text/plain")
                                                .ok()
                                                .and_then(|value| value.parse().ok())
                                        })
                                    });
                                    if let Some(from) = from {
                                        films.update(|list| {
                                            move_film(list, from, index);
                                        });
                                    }
                                    drag_index.set(None);
                                };
                                let end = move |_ev: web_sys::DragEvent| {
                                    drag_index.set(None);
                                };
                                let remove_film_id = film.id.clone();
                                let remove = move |_| {
                                    let target = remove_film_id.clone();
                                    films.update(|list| list.retain(|id| id != &target));
                                    let remaining = films.get_untracked();
                                    let current = cover.get_untracked();
                                    if !current
                                        .as_ref()
                                        .is_some_and(|id| remaining.contains(id))
                                    {
                                        cover.set(remaining.first().cloned());
                                    }
                                };
                                Some(
                                    view! {
                                        <li
                                            class="edit-film"
                                            draggable="true"
                                            on:dragstart=start
                                            on:dragover=over
                                            on:drop=drop_handler
                                            on:dragend=end
                                        >
                                            <button
                                                class="drag-handle"
                                                type="button"
                                                aria-label=drag_label
                                            >
                                                <svg viewBox="0 0 16 16" aria-hidden="true">
                                                    <g fill="currentColor">
                                                        <circle cx="5" cy="3" r="1.3"/>
                                                        <circle cx="11" cy="3" r="1.3"/>
                                                        <circle cx="5" cy="8" r="1.3"/>
                                                        <circle cx="11" cy="8" r="1.3"/>
                                                        <circle cx="5" cy="13" r="1.3"/>
                                                        <circle cx="11" cy="13" r="1.3"/>
                                                    </g>
                                                </svg>
                                            </button>
                                            <EditFilmPoster film=film.clone()/>
                                            <div class="edit-film__body">
                                                <div class="edit-film__head">
                                                    <h3 class="edit-film__title">
                                                        {film.title_ru.clone()}
                                                    </h3>
                                                    {score}
                                                </div>
                                                <span class="edit-film__meta">{meta}</span>
                                            </div>
                                            <button
                                                class="edit-film__remove"
                                                type="button"
                                                aria-label=remove_label
                                                on:click=remove
                                            >
                                                "Убрать"
                                            </button>
                                        </li>
                                    },
                                )
                            })
                            .collect_view();
                        view! {
                            <>
                                <p class="field-hint edit-films__hint">
                                    "Перетащите фильмы, чтобы изменить порядок."
                                </p>
                                <ol class="edit-films">{rows}</ol>
                                <a
                                    class="btn btn--line btn--block"
                                    href=crate::base::app_href("/films?pick=playlist")
                                    on:click=add_click_bottom.clone()
                                >
                                    "＋ Добавить фильм"
                                </a>
                            </>
                        }
                        .into_any()
                    };
                    view! {
                        <section aria-labelledby="edit-films-title">
                            <div class="section-head">
                                <h2 class="section-title" id="edit-films-title">"Фильмы"</h2>
                                <span class="meta" style="margin:0">{count}</span>
                            </div>
                            {body}
                        </section>
                    }
                }}

                {link_id
                    .clone()
                    .map(|id| {
                        let url = crate::base::app_href(&format!("/p/{id}"));
                        #[cfg(target_arch = "wasm32")]
                        let copy_url = url.clone();
                        let copy_click = move |_| {
                            copied.set(true);
                            #[cfg(target_arch = "wasm32")]
                            crate::playlists_page::copy_to_clipboard(copy_url.clone());
                        };
                        view! {
                            <div class="link-copy">
                                <span class="field-label">"Ссылка на плейлист"</span>
                                <div class="link-copy__row">
                                    <code class="link-copy__url">{url}</code>
                                    <button
                                        class="btn btn--line btn--sm"
                                        type="button"
                                        on:click=copy_click
                                    >
                                        "Скопировать ссылку"
                                    </button>
                                </div>
                                <span class="field-hint">
                                    "Ссылка работает и для приватного плейлиста: её можно отправить любому."
                                </span>
                                {move || {
                                    copied
                                        .get()
                                        .then(|| {
                                            view! {
                                                <p class="page-lead" role="status">
                                                    "Ссылка скопирована"
                                                </p>
                                            }
                                        })
                                }}
                            </div>
                        }
                    })}

                {(!show_controls)
                    .then(|| {
                        view! {
                            <p class="hint-note">
                                "Ссылка на плейлист появится после сохранения — её можно будет скопировать и отправить любому, даже если плейлист приватный."
                            </p>
                        }
                    })}

                <button class="btn btn--primary btn--block" type="submit">
                    "Сохранить"
                </button>

                {show_controls
                    .then(|| {
                        view! {
                            <button
                                class=move || {
                                    if published.get() {
                                        "btn btn--line btn--block note-publish editor-publish is-on"
                                    } else {
                                        "btn btn--line btn--block note-publish editor-publish"
                                    }
                                }
                                type="button"
                                aria-pressed=move || if published.get() { "true" } else { "false" }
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
                                {move || {
                                    if published.get() {
                                        "Сделать приватным"
                                    } else {
                                        "Сделать публичным"
                                    }
                                }}
                            </button>
                        }
                    })}

                {show_controls
                    .then(|| {
                        view! {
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
                                    " Удалить плейлист"
                                </button>
                            </div>
                        }
                    })}
            </form>
        </main>

        {move || {
            if !delete_open.get() {
                return None;
            }
            let id = sheet_id.as_deref()?;
            let playlist = store_sheet.playlist(id)?;
            let title = playlist.title;
            Some(view! {
                <div class="sheet-scrim" on:click=move |_| delete_open.set(false)>
                    <section
                        class="sheet"
                        role="dialog"
                        aria-modal="true"
                        aria-labelledby="delete-playlist-title"
                        on:click=|ev: web_sys::MouseEvent| ev.stop_propagation()
                    >
                        <div class="sheet__grip" aria-hidden="true"></div>
                        <div class="sheet__head">
                            <h2 class="sheet__title" id="delete-playlist-title">
                                "Удалить плейлист?"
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
                            {format!("Плейлист «{title}» исчезнет из «Моих плейлистов» и перестанет открываться по ссылке. Фильмы и заметки останутся на месте.")}
                        </p>
                        <div class="sheet__actions">
                            <button
                                class="btn btn--secondary btn--block"
                                type="button"
                                on:click=delete_click_sheet.clone()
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
            })
        }}
    }
}
