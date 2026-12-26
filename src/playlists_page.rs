//! Экраны плейлистов: S-11 «Мои плейлисты» `/playlists` и S-10 `/p/<id>`.

use leptos::ev;
use leptos::prelude::*;
use leptos_router::hooks::{use_location, use_navigate};

use crate::catalogue::Catalogue;
use crate::demo::{Film, Playlist, PlaylistKind, Visibility};
use crate::film::poster_available;
use crate::routes::Page;
use crate::shelf_page::{films_count_label, new_films_label};
use crate::store::DemoStore;

/// Порог длины заметки или рекомендации для кнопки «Показать полностью».
pub const COLLECTION_TEXT_LIMIT: usize = 140;

/// Нужно ли сворачивать заметку или рекомендацию подборки.
pub fn collection_text_is_long(note: &str, recommendation: &str) -> bool {
    note.chars().count() > COLLECTION_TEXT_LIMIT
        || recommendation.chars().count() > COLLECTION_TEXT_LIMIT
}

/// Склонение слова «плейлист» после числа.
pub fn plural_playlists(count: usize) -> &'static str {
    let n = count % 100;
    let n1 = count % 10;
    if (11..=14).contains(&n) {
        "плейлистов"
    } else if n1 == 1 {
        "плейлист"
    } else if (2..=4).contains(&n1) {
        "плейлиста"
    } else {
        "плейлистов"
    }
}

/// Подпись числа плейлистов: «3 плейлиста», «1 плейлист», «5 плейлистов».
pub fn playlists_count_label(count: usize) -> String {
    format!("{count} {}", plural_playlists(count))
}

#[component]
fn PlaylistLink(
    #[prop(into)] href: String,
    #[prop(into)] class: String,
    #[prop(optional)] aria_label: Option<String>,
    #[prop(optional)] title: Option<String>,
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

fn cover_film(store: &DemoStore, playlist: &Playlist) -> Option<Film> {
    let data = store.data();
    let cover = playlist
        .cover_film_id
        .as_deref()
        .and_then(|film_id| data.films.iter().find(|film| film.id == film_id));
    let first = || {
        data.playlist_items
            .iter()
            .filter(|item| item.playlist_id == playlist.id)
            .min_by_key(|item| item.position)
            .and_then(|item| data.films.iter().find(|film| film.id == item.film_id))
    };
    cover.or_else(first).cloned()
}

fn owner_name(store: &DemoStore, owner_id: &str) -> String {
    store
        .data()
        .users
        .iter()
        .find(|user| user.id == owner_id)
        .map(|user| user.display_name.clone())
        .unwrap_or_default()
}

#[component]
fn SmallCover(
    film: Option<Film>,
    #[prop(into)] class: String,
    #[prop(into)] alt: String,
) -> impl IntoView {
    let failed = RwSignal::new(false);
    view! {
        {move || {
            let fallback = {
                let class = format!("{class} poster-fallback");
                view! { <span class=class aria-hidden="true"></span> }.into_any()
            };
            let Some(film) = film.clone() else {
                return fallback;
            };
            if failed.get() || !poster_available(&film) {
                return fallback;
            }
            let url = film.poster_url.clone();
            let img_class = class.clone();
            let alt = alt.clone();
            view! {
                <img
                    class=img_class
                    src=url
                    alt=alt
                    on:error=move |_| failed.set(true)
                />
            }
            .into_any()
        }}
    }
}

#[component]
fn HeroCover(film: Option<Film>, #[prop(into)] alt: String) -> impl IntoView {
    let failed = RwSignal::new(false);
    view! {
        {move || {
            let fallback = view! {
                <span
                    class="list-hero__cover poster-fallback"
                    role="img"
                    aria-label="Обложка ещё не выбрана"
                ></span>
            }
            .into_any();
            let Some(film) = film.clone() else {
                return fallback;
            };
            if failed.get() || !poster_available(&film) {
                return fallback;
            }
            let url = film.poster_url.clone();
            let alt = alt.clone();
            view! {
                <img
                    class="list-hero__cover"
                    src=url
                    alt=alt
                    on:error=move |_| failed.set(true)
                />
            }
            .into_any()
        }}
    }
}

#[component]
fn CollageImage(#[prop(into)] url: String) -> impl IntoView {
    let failed = RwSignal::new(false);
    view! {
        {move || {
            if failed.get() {
                return view! { <span class="poster-fallback" aria-hidden="true"></span> }.into_any();
            }
            let src = url.clone();
            view! {
                <img src=src alt="" on:error=move |_| failed.set(true)/>
            }
            .into_any()
        }}
    }
}

#[component]
fn CollectionFilm(
    film: Film,
    #[prop(into)] note: String,
    #[prop(into)] recommendation: String,
) -> impl IntoView {
    let expanded = RwSignal::new(false);
    let expandable = collection_text_is_long(&note, &recommendation);
    let href = format!("/films/{}", film.id);
    let alt = format!("Постер фильма «{}»", film.title_ru);
    let meta = format!("{} · {}", film.year, film.genre.to_lowercase());
    let poster_film = Some(film.clone());
    let title = film.title_ru.clone();
    let note = note.trim().to_string();
    let recommendation = recommendation.trim().to_string();
    let note_block = (!note.is_empty()).then(|| {
        view! {
            <div>
                <span class="collection-note__label">"Заметка ведущего"</span>
                <p class="collection-note__text">{note}</p>
            </div>
        }
    });
    let recommendation_block = (!recommendation.is_empty()).then(|| {
        view! {
            <div>
                <span class="collection-note__label">"Рекомендация"</span>
                <p class="collection-note__text">{recommendation}</p>
            </div>
        }
    });
    let article_class = move || {
        if expandable && !expanded.get() {
            "collection-film is-clamped"
        } else {
            "collection-film"
        }
    };
    view! {
        <article class=article_class>
            <PlaylistLink href=href class="collection-film__head">
                <SmallCover film=poster_film class="collection-film__poster" alt=alt/>
                <span class="collection-film__body">
                    <span class="collection-film__title">{title}</span>
                    <span class="collection-film__meta">{meta}</span>
                </span>
                <span class="collection-film__go" aria-hidden="true">"→"</span>
            </PlaylistLink>
            <div class="collection-film__notes">
                {note_block}
                {recommendation_block}
            </div>
            {expandable
                .then(|| {
                    let pressed = move || if expanded.get() { "true" } else { "false" };
                    let label = move || {
                        if expanded.get() {
                            "Свернуть"
                        } else {
                            "Показать полностью"
                        }
                    };
                    view! {
                        <button
                            class="collection-film__more"
                            type="button"
                            aria-expanded=pressed
                            on:click=move |_| expanded.update(|value| *value = !*value)
                        >
                            {label}
                        </button>
                    }
                })}
        </article>
    }
}

/// Экран S-11 «Мои плейлисты».
#[component]
pub fn PlaylistsPage() -> impl IntoView {
    let store = expect_context::<DemoStore>();
    let store_watched = store.clone();
    let store_watchlist = store.clone();
    let store_list = store.clone();

    let watched_icon = view! {
        <span class="special-card__ico" aria-hidden="true">
            <svg viewBox="0 0 20 20" aria-hidden="true">
                <path
                    d="M10 4C5.5 4 2 7.2 1 10c1 2.8 4.5 6 9 6s8-3.2 9-6c-1-2.8-4.5-6-9-6Zm0 9.6A3.6 3.6 0 1 1 10 6.4a3.6 3.6 0 0 1 0 7.2Zm0-5.4a1.8 1.8 0 1 0 0 3.6 1.8 1.8 0 0 0 0-3.6Z"
                    fill="currentColor"
                />
            </svg>
        </span>
    };
    let watchlist_icon = view! {
        <span class="special-card__ico" aria-hidden="true">
            <svg viewBox="0 0 20 20" aria-hidden="true">
                <path d="M5 2h10v16l-5-3.4L5 18V2Z" fill="currentColor"/>
            </svg>
        </span>
    };

    view! {
        <main class="wrap main">
            <div class="special-list">
                <PlaylistLink href="/watched" class="special-card">
                    {watched_icon}
                    <span class="special-card__body">
                        <span class="special-card__title">"Просмотренные"</span>
                        <span class="special-card__meta">
                            {move || {
                                format!("{} · особый плейлист", films_count_label(store_watched.watched().len()))
                            }}
                        </span>
                    </span>
                    <span class="special-card__go" aria-hidden="true">"→"</span>
                </PlaylistLink>
                <PlaylistLink href="/watchlist" class="special-card">
                    {watchlist_icon}
                    <span class="special-card__body">
                        <span class="special-card__title">"Хочу посмотреть"</span>
                        <span class="special-card__meta">
                            {move || {
                                format!("{} · особый плейлист", films_count_label(store_watchlist.watchlist().len()))
                            }}
                        </span>
                    </span>
                    <span class="special-card__go" aria-hidden="true">"→"</span>
                </PlaylistLink>
            </div>

            <section class="block" aria-labelledby="playlists-title">
                {move || {
                    let store = store_list.clone();
                    let playlists = store.own_playlists();
                    let count = playlists.len();
                    let head_meta = (count > 0).then(|| {
                        view! { <span class="meta" style="margin:0">{playlists_count_label(count)}</span> }
                    });
                    let body = if playlists.is_empty() {
                        view! {
                            <div class="empty-state">
                                <p class="empty-state__title">"Плейлистов пока нет"</p>
                                <p class="empty-state__text">
                                    "Соберите фильмы в список: например, «Вечернее кино» или «Поездка за город». Особые списки выше считаются отдельно."
                                </p>
                                <PlaylistLink
                                    href=crate::base::app_href("/playlists/new")
                                    class="btn btn--primary btn--sm"
                                >
                                    "＋ Создать"
                                </PlaylistLink>
                            </div>
                        }
                        .into_any()
                    } else {
                        let items = playlists
                            .into_iter()
                            .map(|playlist| {
                                let id = playlist.id.clone();
                                let title = playlist.title.clone();
                                let count = store.playlist_items(&id).len();
                                let visibility_class = match playlist.visibility {
                                    Visibility::Private => "vis-badge vis-badge--private",
                                    Visibility::Public => "vis-badge vis-badge--public",
                                };
                                let visibility_label = match playlist.visibility {
                                    Visibility::Private => "Приватный",
                                    Visibility::Public => "Публичный",
                                };
                                let cover = cover_film(&store, &playlist);
                                let alt = format!("Обложка плейлиста «{title}»");
                                let main_href = format!("/p/{id}");
                                let edit_href = format!("/playlists/{id}/edit");
                                let edit_aria = format!("Редактировать плейлист «{title}»");
                                view! {
                                    <article class="pl-item">
                                        <PlaylistLink href=main_href class="pl-item__main">
                                            <SmallCover
                                                film=cover
                                                class="pl-item__cover"
                                                alt=alt
                                            />
                                            <span class="pl-item__body">
                                                <span class="pl-item__title">{title}</span>
                                                <span class="pl-item__meta">
                                                    {films_count_label(count)}
                                                </span>
                                                <span class=visibility_class>
                                                    {visibility_label}
                                                </span>
                                            </span>
                                        </PlaylistLink>
                                        <PlaylistLink
                                            href=edit_href
                                            class="pl-item__edit"
                                            aria_label=edit_aria
                                            title="Редактировать".to_string()
                                        >
                                            <svg viewBox="0 0 16 16" aria-hidden="true">
                                                <path
                                                    d="M11.6 1.9 14.1 4.4 5.9 12.6 2.6 13.4l.8-3.3 8.2-8.2ZM2 14.5h12V16H2v-1.5Z"
                                                    fill="currentColor"
                                                />
                                            </svg>
                                        </PlaylistLink>
                                    </article>
                                }
                            })
                            .collect_view();
                        view! {
                            <>
                                <div class="pl-list">{items}</div>
                                <PlaylistLink
                                    href=crate::base::app_href("/playlists/new")
                                    class="btn btn--line btn--block"
                                >
                                    "＋ Создать"
                                </PlaylistLink>
                            </>
                        }
                        .into_any()
                    };
                    view! {
                        <div class="section-head">
                            <h2 class="section-title" id="playlists-title">"Плейлисты"</h2>
                            {head_meta}
                        </div>
                        {body}
                    }
                }}
            </section>
        </main>
    }
}

#[cfg(target_arch = "wasm32")]
fn fallback_copy(text: &str) -> bool {
    use wasm_bindgen::JsCast;

    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return false;
    };
    let Ok(element) = document.create_element("textarea") else {
        return false;
    };
    let Ok(textarea) = element.dyn_into::<web_sys::HtmlTextAreaElement>() else {
        return false;
    };
    textarea.set_value(text);
    let _ = textarea.set_attribute("readonly", "");
    let _ = textarea.set_attribute(
        "style",
        "position:fixed;top:0;left:0;opacity:0;pointer-events:none",
    );
    let Some(body) = document.body() else {
        return false;
    };
    let _ = body.append_child(&textarea);
    textarea.select();
    let copied = document
        .dyn_ref::<web_sys::HtmlDocument>()
        .and_then(|html| html.exec_command("copy").ok())
        .unwrap_or(false);
    let _ = body.remove_child(&textarea);
    copied
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn copy_to_clipboard(text: String) {
    use wasm_bindgen_futures::JsFuture;

    let Some(window) = web_sys::window() else {
        return;
    };
    let clipboard = window.navigator().clipboard();
    wasm_bindgen_futures::spawn_local(async move {
        if JsFuture::from(clipboard.write_text(&text)).await.is_err() {
            let _ = fallback_copy(&text);
        }
    });
}

/// Страница плейлиста S-10 `/p/<id>` для пользовательских плейлистов.
#[component]
pub fn PlaylistPage() -> impl IntoView {
    let store = expect_context::<DemoStore>();
    let location = use_location();
    let pathname = location.pathname;
    let playlist_id = Memo::new(move |_| match Page::from_path(&pathname.get()) {
        Page::PlaylistPublic(id) => id,
        _ => String::new(),
    });

    let store_seen = store.clone();
    let collection_new = RwSignal::new((String::new(), 0usize));
    Effect::new(move |_| {
        let id = playlist_id.get();
        if !id.is_empty() {
            let new_count = untrack(|| store_seen.new_film_ids(&id).len());
            collection_new.set((id.clone(), new_count));
            untrack(|| store_seen.mark_playlist_seen(&id));
        }
    });

    let delete_open = RwSignal::new(false);
    let unfollow_open = RwSignal::new(false);
    let copied = RwSignal::new(false);
    let store_main = store.clone();

    Effect::new(move |_| {
        let _ = playlist_id.get();
        delete_open.set(false);
        unfollow_open.set(false);
        copied.set(false);
    });

    let escape_handle = window_event_listener(ev::keydown, move |ev| {
        if ev.key() == "Escape" {
            delete_open.set(false);
            unfollow_open.set(false);
        }
    });
    on_cleanup(move || escape_handle.remove());

    let navigate_delete = use_navigate();
    let store_delete = store.clone();
    let store_sheet_delete = store.clone();
    let store_sheet_unfollow = store.clone();
    let delete_click = move |_| {
        let target_id = playlist_id.get_untracked();
        if store_delete.delete_playlist(&target_id) {
            delete_open.set(false);
            navigate_delete("/playlists", Default::default());
        }
    };

    view! {
        <main class="wrap main">
            {move || {
                let id = playlist_id.get();
                let Some(playlist) = store_main.playlist(&id) else {
                    return view! {
                        <div class="empty-state">
                            <p class="empty-state__title">"Плейлист не найден"</p>
                            <p class="empty-state__text">
                                "Возможно, ссылка устарела или плейлист удалён."
                            </p>
                            <PlaylistLink href="/playlists" class="btn btn--line">
                                "К плейлистам"
                            </PlaylistLink>
                        </div>
                    }
                    .into_any();
                };

                if playlist.kind == PlaylistKind::Curated {
                    let data = store_main.data();
                    let catalogue = Catalogue::new(&data);
                    let card = catalogue
                        .collections
                        .into_iter()
                        .find(|card| card.id == id);
                    let number = card
                        .as_ref()
                        .map(|card| format!("{:02}", card.number))
                        .unwrap_or_default();
                    let posters = card
                        .map(|card| card.posters)
                        .unwrap_or_default();
                    let mut collage_slots: Vec<Option<String>> = posters
                        .into_iter()
                        .take(4)
                        .map(Some)
                        .collect();
                    while collage_slots.len() < 4 {
                        collage_slots.push(None);
                    }
                    let collage = collage_slots
                        .into_iter()
                        .map(|url| match url {
                            Some(url) => view! { <CollageImage url=url/> }.into_any(),
                            None => view! {
                                <span class="poster-fallback" aria-hidden="true"></span>
                            }
                            .into_any(),
                        })
                        .collect_view();
                    let author = owner_name(&store_main, &playlist.owner_id);
                    let canvas_text = playlist
                        .canvas
                        .clone()
                        .filter(|text| !text.trim().is_empty())
                        .unwrap_or_else(|| playlist.description.clone());
                    let mark_id = id.clone();
                    let new_mark = move || {
                        let (mark_id_value, count) = collection_new.get();
                        if mark_id_value == mark_id && count > 0 {
                            Some(view! {
                                <span class="new-mark list-hero__new">
                                    {new_films_label(count)}
                                </span>
                            })
                        } else {
                            None
                        }
                    };
                    let hero = view! {
                        <section
                            class="auth-card list-hero list-hero--collection"
                            aria-labelledby="list-title"
                        >
                            <div class="list-hero__row">
                                <div class="list-hero__body">
                                    <h2 class="list-hero__title" id="list-title">
                                        <b>{number}</b>
                                        {playlist.title.clone()}
                                    </h2>
                                    <span class="list-hero__meta">{author}</span>
                                    {new_mark}
                                </div>
                                <span class="list-hero__collage" aria-hidden="true">
                                    {collage}
                                </span>
                            </div>
                            <div class="list-hero__canvas">
                                <p>{canvas_text}</p>
                            </div>
                        </section>
                    };

                    let followed = store_main.is_playlist_followed(&id);
                    let followers = playlist.followers_count;
                    let store_follow = store_main.clone();
                    let id_follow = id.clone();
                    let click = move |_| {
                        if store_follow.is_playlist_followed(&id_follow) {
                            unfollow_open.set(true);
                        } else {
                            store_follow.follow_playlist(&id_follow);
                        }
                    };
                    let class = if followed {
                        "btn btn--line btn--block is-on"
                    } else {
                        "btn btn--line btn--block"
                    };
                    let pressed = if followed { "true" } else { "false" };
                    let label = if followed {
                        format!("Добавлено · {followers}")
                    } else {
                        format!("Добавить к себе · {followers}")
                    };
                    let check = followed.then(|| {
                        view! {
                            <svg viewBox="0 0 16 16" aria-hidden="true">
                                <path
                                    d="M6.2 11.4 3.4 8.6l-1.2 1.2 4 4 7.6-7.6-1.2-1.2-6.4 6.4Z"
                                    fill="currentColor"
                                />
                            </svg>
                        }
                    });
                    let actions = view! {
                        <div class="list-actions">
                            <button
                                class=class
                                type="button"
                                aria-pressed=pressed
                                on:click=click
                            >
                                {check}
                                {format!(" {label}")}
                            </button>
                        </div>
                    };

                    let items = store_main.playlist_items(&id);
                    let count = items.len();
                    let film_cards = items
                        .into_iter()
                        .filter_map(|item| {
                            let film = store_main.film(&item.film_id)?;
                            Some(view! {
                                <CollectionFilm
                                    film=film
                                    note=item.note
                                    recommendation=item.recommendation
                                />
                            })
                        })
                        .collect_view();
                    let films_block = if count == 0 {
                        view! {
                            <div class="empty-state list-empty">
                                <p class="empty-state__title">"В подборке пока нет фильмов"</p>
                                <p class="empty-state__text">
                                    "Ведущий ещё не добавил фильмы в эту подборку."
                                </p>
                            </div>
                        }
                        .into_any()
                    } else {
                        view! {
                            <section class="block" aria-labelledby="list-films-title">
                                <div class="section-head">
                                    <h2 class="section-title" id="list-films-title">"Фильмы"</h2>
                                    <span class="meta" style="margin:0">
                                        {films_count_label(count)}
                                    </span>
                                </div>
                                <div class="collection-films">{film_cards}</div>
                            </section>
                        }
                        .into_any()
                    };

                    return view! { <>{hero}{actions}{films_block}</> }.into_any();
                }

                let own = playlist.owner_id == store_main.current_user_id();
                let visibility_eyebrow = match playlist.visibility {
                    Visibility::Private => "Плейлист · приватный",
                    Visibility::Public => "Плейлист · публичный",
                };
                let items = store_main.playlist_items(&id);
                let count = items.len();
                let cover = if count == 0 {
                    None
                } else {
                    cover_film(&store_main, &playlist)
                };
                let author = owner_name(&store_main, &playlist.owner_id);
                let alt = format!("Обложка плейлиста «{}»", playlist.title);
                let desc = (!playlist.description.trim().is_empty()).then(|| {
                    view! { <p class="list-hero__desc">{playlist.description.clone()}</p> }
                });

                let hero = view! {
                    <section class="auth-card list-hero" aria-labelledby="list-title">
                        <div class="list-hero__top">
                            <span class="auth-card__eyebrow">{visibility_eyebrow}</span>
                            <span class="list-hero__count">{films_count_label(count)}</span>
                        </div>
                        <div class="list-hero__row">
                            <HeroCover film=cover alt=alt/>
                            <div class="list-hero__body">
                                <h2 class="list-hero__title" id="list-title">
                                    {playlist.title.clone()}
                                </h2>
                                <span class="list-hero__meta">
                                    {format!("Автор · {author}")}
                                </span>
                                {desc}
                            </div>
                        </div>
                    </section>
                }
                .into_any();

                let film_rows = items
                    .into_iter()
                    .filter_map(|item| {
                        let film = store_main.film(&item.film_id)?;
                        let href = format!("/films/{}", film.id);
                        let alt = format!("Постер фильма «{}»", film.title_ru);
                        let meta = format!("{} · {}", film.year, film.genre.to_lowercase());
                        let poster_film = Some(film.clone());
                        Some(view! {
                            <PlaylistLink href=href class="playlist-film">
                                <SmallCover
                                    film=poster_film
                                    class="playlist-film__poster"
                                    alt=alt
                                />
                                <span class="playlist-film__body">
                                    <span class="playlist-film__title">
                                        {film.title_ru.clone()}
                                    </span>
                                    <span class="playlist-film__meta">{meta}</span>
                                </span>
                                <span class="playlist-film__go" aria-hidden="true">"→"</span>
                            </PlaylistLink>
                        })
                    })
                    .collect_view();

                let films_block = if count == 0 {
                    view! {
                        <div class="empty-state list-empty">
                            <p class="empty-state__title">"В плейлисте пока нет фильмов"</p>
                            <p class="empty-state__text">
                                "Добавьте фильмы из картотеки — они появятся здесь по порядку, а постер одного из них станет обложкой."
                            </p>
                            {own
                                .then(|| {
                                    view! {
                                        <PlaylistLink
                                            href=crate::base::app_href("/films")
                                            class="btn btn--primary btn--sm"
                                        >
                                            "＋ Добавить фильм"
                                        </PlaylistLink>
                                    }
                                })}
                        </div>
                    }
                    .into_any()
                } else {
                    view! {
                        <section class="block" aria-labelledby="list-films-title">
                            <div class="section-head">
                                <h2 class="section-title" id="list-films-title">"Фильмы"</h2>
                                <span class="meta" style="margin:0">
                                    {films_count_label(count)}
                                </span>
                            </div>
                            <div class="playlist-films">{film_rows}</div>
                        </section>
                    }
                    .into_any()
                };

                let link_url = crate::base::app_href(&format!("/p/{id}"));
                #[cfg(target_arch = "wasm32")]
                let copy_url = link_url.clone();
                let copy_click = move |_| {
                    copied.set(true);
                    #[cfg(target_arch = "wasm32")]
                    copy_to_clipboard(copy_url.clone());
                };

                let owner_actions = own.then(|| {
                    let edit_href = format!("/playlists/{id}/edit");
                    let hint = match playlist.visibility {
                        Visibility::Private => "Приватный плейлист открывается только по ссылке: в картотеке и поиске его нет.",
                        Visibility::Public => "Публичный плейлист виден в картотеке и поиске. Ссылкой можно поделиться.",
                    };
                    view! {
                        <div class="list-actions">
                            <PlaylistLink
                                href=edit_href
                                class="btn btn--primary btn--block"
                            >
                                "Редактировать"
                            </PlaylistLink>
                        </div>
                        <div class="link-copy list-actions">
                            <span class="field-label">"Ссылка на плейлист"</span>
                            <div class="link-copy__row">
                                <code class="link-copy__url">{link_url.clone()}</code>
                                <button
                                    class="btn btn--line btn--sm"
                                    type="button"
                                    on:click=copy_click
                                >
                                    "Скопировать ссылку"
                                </button>
                            </div>
                            <span class="field-hint">{hint}</span>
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
                });

                let foreign_actions = (!own
                    && playlist.kind == PlaylistKind::User
                    && playlist.visibility == Visibility::Public)
                    .then(|| {
                        let followed = store_main.is_playlist_followed(&id);
                        let followers = playlist.followers_count;
                        let store_follow = store_main.clone();
                        let id_follow = id.clone();
                        let click = move |_| {
                            if store_follow.is_playlist_followed(&id_follow) {
                                unfollow_open.set(true);
                            } else {
                                store_follow.follow_playlist(&id_follow);
                            }
                        };
                        let class = if followed {
                            "btn btn--line btn--block is-on"
                        } else {
                            "btn btn--line btn--block"
                        };
                        let pressed = if followed { "true" } else { "false" };
                        let label = if followed {
                            format!("Добавлено · {followers}")
                        } else {
                            format!("Добавить к себе · {followers}")
                        };
                        let check = followed.then(|| {
                            view! {
                                <svg viewBox="0 0 16 16" aria-hidden="true">
                                    <path
                                        d="M6.2 11.4 3.4 8.6l-1.2 1.2 4 4 7.6-7.6-1.2-1.2-6.4 6.4Z"
                                        fill="currentColor"
                                    />
                                </svg>
                            }
                        });
                        view! {
                            <div class="stack-actions list-actions">
                                <button
                                    class=class
                                    type="button"
                                    aria-pressed=pressed
                                    on:click=click
                                >
                                    {check}
                                    {format!(" {label}")}
                                </button>
                            </div>
                        }
                    });

                if own && count == 0 {
                    view! {
                        <>{hero}{films_block}{owner_actions}</>
                    }
                    .into_any()
                } else {
                    view! {
                        <>{hero}{owner_actions}{foreign_actions}{films_block}</>
                    }
                    .into_any()
                }
            }}
        </main>

        {move || {
            if !delete_open.get() {
                return None;
            }
            let id = playlist_id.get();
            let playlist = store_sheet_delete.playlist(&id)?;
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
            })
        }}

        {move || {
            if !unfollow_open.get() {
                return None;
            }
            let id = playlist_id.get();
            let is_curated = store_sheet_unfollow
                .playlist(&id)
                .is_some_and(|playlist| playlist.kind == PlaylistKind::Curated);
            let store_unfollow = store_sheet_unfollow.clone();
            let id_unfollow = id.clone();
            let confirm_click = move |_| {
                store_unfollow.unfollow_playlist(&id_unfollow);
                collection_new.set((id_unfollow.clone(), 0));
                unfollow_open.set(false);
            };
            Some(view! {
                <div class="sheet-scrim" on:click=move |_| unfollow_open.set(false)>
                    <section
                        class="sheet"
                        role="dialog"
                        aria-modal="true"
                        aria-labelledby="unfollow-title"
                        on:click=|ev: web_sys::MouseEvent| ev.stop_propagation()
                    >
                        <div class="sheet__grip" aria-hidden="true"></div>
                        <div class="sheet__head">
                            <h2 class="sheet__title" id="unfollow-title">
                                "Перестать следить?"
                            </h2>
                            <button
                                class="sheet__close"
                                type="button"
                                aria-label="Закрыть"
                                on:click=move |_| unfollow_open.set(false)
                            >
                                "×"
                            </button>
                        </div>
                        <p class="page-lead">
                            {if is_curated {
                                "Подборка исчезнет из блока «Подборки» на полке. Подписаться можно снова в любой момент."
                            } else {
                                "Плейлист исчезнет из «Чужих плейлистов» на полке. Подписаться можно снова в любой момент."
                            }}
                        </p>
                        <div class="sheet__actions">
                            <button
                                class="btn btn--secondary btn--block"
                                type="button"
                                on:click=confirm_click
                            >
                                "Перестать следить"
                            </button>
                            <button
                                class="btn btn--line btn--block"
                                type="button"
                                on:click=move |_| unfollow_open.set(false)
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

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use leptos::prelude::untrack;

    use super::*;
    use crate::demo::DEMO_NOW;
    use crate::store::{StorageBackend, STORAGE_KEY};

    #[derive(Default)]
    struct MemoryStorage {
        values: std::sync::Mutex<std::collections::HashMap<String, String>>,
    }

    impl StorageBackend for MemoryStorage {
        fn get(&self, key: &str) -> Option<String> {
            self.values.lock().unwrap().get(key).cloned()
        }

        fn set(&self, key: &str, value: &str) {
            self.values
                .lock()
                .unwrap()
                .insert(key.to_string(), value.to_string());
        }
    }

    #[test]
    fn playlist_plurals_match_russian_rules() {
        assert_eq!(playlists_count_label(1), "1 плейлист");
        assert_eq!(playlists_count_label(2), "2 плейлиста");
        assert_eq!(playlists_count_label(3), "3 плейлиста");
        assert_eq!(playlists_count_label(4), "4 плейлиста");
        assert_eq!(playlists_count_label(5), "5 плейлистов");
        assert_eq!(playlists_count_label(11), "11 плейлистов");
        assert_eq!(playlists_count_label(12), "12 плейлистов");
        assert_eq!(playlists_count_label(14), "14 плейлистов");
        assert_eq!(playlists_count_label(21), "21 плейлист");
        assert_eq!(playlists_count_label(22), "22 плейлиста");
        assert_eq!(playlists_count_label(0), "0 плейлистов");
    }

    #[test]
    fn follow_and_unfollow_change_follows_counter_and_storage() {
        untrack(|| {
            let storage = Arc::new(MemoryStorage::default());
            let store = DemoStore::with_storage(storage.clone());
            assert!(store.is_playlist_followed("doroga-domoy"));
            assert_eq!(store.playlist("doroga-domoy").unwrap().followers_count, 15);

            assert!(store.unfollow_playlist("doroga-domoy"));
            assert!(!store.is_playlist_followed("doroga-domoy"));
            assert_eq!(store.playlist("doroga-domoy").unwrap().followers_count, 14);
            assert!(!store
                .follows()
                .playlist_ids
                .contains(&"doroga-domoy".to_string()));
            assert!(!store.unfollow_playlist("doroga-domoy"));
            assert_eq!(store.playlist("doroga-domoy").unwrap().followers_count, 14);

            let reloaded = DemoStore::with_storage(storage.clone());
            assert!(!reloaded.is_playlist_followed("doroga-domoy"));
            assert_eq!(
                reloaded.playlist("doroga-domoy").unwrap().followers_count,
                14
            );

            assert!(reloaded.follow_playlist("doroga-domoy"));
            assert!(reloaded.is_playlist_followed("doroga-domoy"));
            assert_eq!(
                reloaded.playlist("doroga-domoy").unwrap().followers_count,
                15
            );
            let follow = reloaded
                .snapshot()
                .data
                .playlist_follows
                .iter()
                .find(|f| f.user_id == "maria" && f.playlist_id == "doroga-domoy")
                .unwrap()
                .clone();
            assert_eq!(follow.created_at, DEMO_NOW);
            assert_eq!(follow.last_seen_at, DEMO_NOW);
            assert!(!reloaded.follow_playlist("doroga-domoy"));
            assert!(!reloaded.follow_playlist("nochnye-goroda"));

            let saved = DemoStore::with_storage(storage);
            assert!(saved.is_playlist_followed("doroga-domoy"));
            assert_eq!(saved.playlist("doroga-domoy").unwrap().followers_count, 15);
            assert!(saved.snapshot().data.playlist_follows.iter().any(|f| {
                f.user_id == "maria"
                    && f.playlist_id == "doroga-domoy"
                    && f.last_seen_at == DEMO_NOW
            }));
        });
    }

    #[test]
    fn marking_playlist_seen_resets_new_films_and_persists() {
        untrack(|| {
            let storage = Arc::new(MemoryStorage::default());
            let store = DemoStore::with_storage(storage.clone());
            assert_eq!(store.new_film_ids("doroga-domoy"), ["drive"]);

            // Свой плейлист и неотслеживаемая подборка не меняются.
            let before = store.snapshot();
            store.mark_playlist_seen("vechernee-kino");
            assert_eq!(store.snapshot(), before);
            store.mark_playlist_seen("nope");
            assert_eq!(store.snapshot(), before);

            store.mark_playlist_seen("doroga-domoy");
            assert!(store.new_film_ids("doroga-domoy").is_empty());
            let follow = store
                .snapshot()
                .data
                .playlist_follows
                .iter()
                .find(|f| f.user_id == "maria" && f.playlist_id == "doroga-domoy")
                .unwrap()
                .clone();
            assert_eq!(follow.last_seen_at, DEMO_NOW);

            let reloaded = DemoStore::with_storage(storage);
            assert!(reloaded.new_film_ids("doroga-domoy").is_empty());
            assert_eq!(
                reloaded.new_film_ids("night-city"),
                ["collateral", "zodiac"]
            );
        });
    }

    #[test]
    fn deleting_playlist_removes_items_follows_and_persists() {
        untrack(|| {
            let storage = Arc::new(MemoryStorage::default());
            let store = DemoStore::with_storage(storage.clone());
            store.update_data(|data| {
                data.playlist_follows.push(crate::demo::PlaylistFollow {
                    user_id: "maria".to_string(),
                    playlist_id: "vechernee-kino".to_string(),
                    created_at: DEMO_NOW.to_string(),
                    last_seen_at: DEMO_NOW.to_string(),
                });
            });

            assert!(!store.delete_playlist("doroga-domoy"));
            assert!(store.delete_playlist("vechernee-kino"));
            assert!(!store.is_own_playlist("vechernee-kino"));
            assert!(store.playlist("vechernee-kino").is_none());
            assert!(store
                .own_playlists()
                .iter()
                .all(|p| p.id != "vechernee-kino"));
            assert!(store.playlist_items("vechernee-kino").is_empty());
            assert!(store
                .follows()
                .playlist_ids
                .iter()
                .all(|id| id != "vechernee-kino"));
            assert!(!store.delete_playlist("vechernee-kino"));

            let reloaded = DemoStore::with_storage(storage);
            assert!(reloaded.playlist("vechernee-kino").is_none());
            assert!(reloaded
                .own_playlists()
                .iter()
                .all(|p| p.id != "vechernee-kino"));
            assert!(reloaded.playlist_items("vechernee-kino").is_empty());
            assert!(reloaded
                .snapshot()
                .data
                .playlist_items
                .iter()
                .all(|item| item.playlist_id != "vechernee-kino"));
            assert!(reloaded
                .snapshot()
                .data
                .playlist_follows
                .iter()
                .all(|follow| follow.playlist_id != "vechernee-kino"));
        });
    }

    #[test]
    fn state_raw_mentions_storage_key_only_for_sanity() {
        // Ключ хранилища не должен меняться в рамках задачи.
        assert_eq!(STORAGE_KEY, "anoir.demo.v1");
    }

    #[test]
    fn curated_collection_follow_and_unfollow_persist() {
        untrack(|| {
            let storage = Arc::new(MemoryStorage::default());
            let store = DemoStore::with_storage(storage.clone());
            assert!(store.is_playlist_followed("night-city"));
            assert_eq!(store.playlist("night-city").unwrap().followers_count, 26);

            assert!(store.unfollow_playlist("night-city"));
            assert!(!store.is_playlist_followed("night-city"));
            assert_eq!(store.playlist("night-city").unwrap().followers_count, 25);

            let reloaded = DemoStore::with_storage(storage.clone());
            assert!(!reloaded.is_playlist_followed("night-city"));
            assert_eq!(reloaded.playlist("night-city").unwrap().followers_count, 25);

            assert!(reloaded.follow_playlist("night-city"));
            assert!(reloaded.is_playlist_followed("night-city"));
            assert_eq!(reloaded.playlist("night-city").unwrap().followers_count, 26);
            let follow = reloaded
                .snapshot()
                .data
                .playlist_follows
                .iter()
                .find(|f| f.user_id == "maria" && f.playlist_id == "night-city")
                .unwrap()
                .clone();
            assert_eq!(follow.created_at, DEMO_NOW);
            assert_eq!(follow.last_seen_at, DEMO_NOW);

            let saved = DemoStore::with_storage(storage);
            assert!(saved.is_playlist_followed("night-city"));
            assert_eq!(saved.playlist("night-city").unwrap().followers_count, 26);
        });
    }

    #[test]
    fn own_or_private_collection_cannot_be_followed() {
        untrack(|| {
            let store = DemoStore::default();
            assert!(store.unfollow_playlist("quiet-endings"));
            store.update_data(|data| {
                let playlist = data
                    .playlists
                    .iter_mut()
                    .find(|playlist| playlist.id == "quiet-endings")
                    .unwrap();
                playlist.visibility = Visibility::Private;
            });
            assert!(!store.follow_playlist("quiet-endings"));
            store.update_data(|data| {
                let playlist = data
                    .playlists
                    .iter_mut()
                    .find(|playlist| playlist.id == "quiet-endings")
                    .unwrap();
                playlist.visibility = Visibility::Public;
                playlist.owner_id = "maria".to_string();
            });
            assert!(!store.follow_playlist("quiet-endings"));
            assert!(!store.follow_playlist("nochnye-goroda"));
        });
    }

    #[test]
    fn marking_collection_seen_resets_new_films() {
        untrack(|| {
            let storage = Arc::new(MemoryStorage::default());
            let store = DemoStore::with_storage(storage.clone());
            assert_eq!(store.new_film_ids("night-city"), ["collateral", "zodiac"]);
            store.mark_playlist_seen("night-city");
            assert!(store.new_film_ids("night-city").is_empty());
            let reloaded = DemoStore::with_storage(storage);
            assert!(reloaded.new_film_ids("night-city").is_empty());
            assert!(reloaded.new_film_ids("quiet-endings").is_empty());
        });
    }

    #[test]
    fn collection_text_expands_only_when_longer_than_140_chars() {
        assert_eq!(COLLECTION_TEXT_LIMIT, 140);
        let exact = "а".repeat(140);
        let long = "а".repeat(141);
        assert!(!collection_text_is_long(&exact, "коротко"));
        assert!(!collection_text_is_long("коротко", &exact));
        assert!(collection_text_is_long(&long, "коротко"));
        assert!(collection_text_is_long("коротко", &long));

        let store = DemoStore::default();
        let items = store.playlist_items("night-city");
        let drive = items.iter().find(|item| item.film_id == "drive").unwrap();
        assert_eq!(drive.note.chars().count(), 261);
        assert_eq!(drive.recommendation.chars().count(), 195);
        assert!(collection_text_is_long(&drive.note, &drive.recommendation));
        for item in items.iter().filter(|item| item.film_id != "drive") {
            assert!(!collection_text_is_long(&item.note, &item.recommendation));
        }
        for item in store.playlist_items("quiet-endings") {
            assert!(!collection_text_is_long(&item.note, &item.recommendation));
        }
    }
}
