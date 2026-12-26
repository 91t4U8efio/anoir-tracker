//! Экран S-03 «Моя полка» `/`.

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use crate::catalogue::{Catalogue, ClubCardData, CollectionCardData};
use crate::demo::{DemoData, Film, FilmNote, Playlist, PlaylistKind, Visibility};
use crate::film::{format_rating, poster_available, review_date_label};
use crate::list_page::film_meta;
use crate::store::DemoStore;

/// Сколько последних заметок показывается на полке.
pub const SHELF_NOTES_LIMIT: usize = 3;
/// Сколько фильмов показывается в «Хочу посмотреть» и «Просмотренные».
pub const SHELF_FILMS_LIMIT: usize = 5;

/// Склонение слова «фильм» после числа.
pub fn plural_films(count: usize) -> &'static str {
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

/// Подпись числа фильмов: «3 фильма», «1 фильм», «5 фильмов».
pub fn films_count_label(count: usize) -> String {
    format!("{count} {}", plural_films(count))
}

/// Склонение «новый фильм / новых фильма / новых фильмов» после числа.
pub fn plural_new_films(count: usize) -> &'static str {
    let n = count % 100;
    let n1 = count % 10;
    if (11..=14).contains(&n) {
        "новых фильмов"
    } else if n1 == 1 {
        "новый фильм"
    } else if (2..=4).contains(&n1) {
        "новых фильма"
    } else {
        "новых фильмов"
    }
}

/// Метка новых фильмов: «1 новый фильм», «2 новых фильма», «5 новых фильмов».
pub fn new_films_label(count: usize) -> String {
    format!("{count} {}", plural_new_films(count))
}

/// Заметка на полке вместе с фильмом.
#[derive(Debug, Clone, PartialEq)]
pub struct ShelfNote {
    pub note: FilmNote,
    pub film: Film,
}

/// Подборка ведущего на полке и число новых фильмов.
#[derive(Debug, Clone, PartialEq)]
pub struct ShelfCollection {
    pub card: CollectionCardData,
    pub new_count: usize,
}

/// Плейлист на полке: свой или чужой.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShelfPlaylist {
    pub id: String,
    pub title: String,
    pub cover_url: Option<String>,
    pub meta: String,
    pub foreign: bool,
}

/// Все семь блоков полки, подготовленные из хранилища.
#[derive(Debug, Clone, PartialEq)]
pub struct ShelfModel {
    pub notes: Vec<ShelfNote>,
    pub watchlist: Vec<Film>,
    pub collections: Vec<ShelfCollection>,
    pub own_playlists: Vec<ShelfPlaylist>,
    pub foreign_playlists: Vec<ShelfPlaylist>,
    pub clubs: Vec<ClubCardData>,
    pub watched: Vec<Film>,
}

fn playlist_cover(data: &DemoData, playlist: &Playlist) -> Option<String> {
    let cover_film = playlist
        .cover_film_id
        .as_deref()
        .and_then(|film_id| data.films.iter().find(|film| film.id == film_id))
        .or_else(|| {
            data.playlist_items
                .iter()
                .filter(|item| item.playlist_id == playlist.id)
                .min_by_key(|item| item.position)
                .and_then(|item| data.films.iter().find(|film| film.id == item.film_id))
        });
    cover_film.map(|film| film.poster_url.clone())
}

fn owner_name(data: &DemoData, owner_id: &str) -> String {
    data.users
        .iter()
        .find(|user| user.id == owner_id)
        .map(|user| user.display_name.clone())
        .unwrap_or_default()
}

fn own_playlist_meta(count: usize, visibility: Visibility) -> String {
    let visibility = match visibility {
        Visibility::Private => "приватный",
        Visibility::Public => "публичный",
    };
    format!("{} · {visibility}", films_count_label(count))
}

/// Мета чужего плейлиста: «Павел · 4 фильма · 1 новый фильм».
pub fn foreign_playlist_meta(author: &str, count: usize, new_count: usize) -> String {
    let base = format!("{author} · {}", films_count_label(count));
    if new_count == 0 {
        base
    } else {
        format!("{base} · {}", new_films_label(new_count))
    }
}

/// Собирает данные всех блоков полки из хранилища без пересортировки.
pub fn shelf_model(store: &DemoStore) -> ShelfModel {
    let data = store.data();

    let notes = store
        .notes()
        .into_iter()
        .take(SHELF_NOTES_LIMIT)
        .filter_map(|note| {
            let film = data
                .films
                .iter()
                .find(|film| film.id == note.film_id)?
                .clone();
            Some(ShelfNote { note, film })
        })
        .collect();

    let watchlist = store
        .watchlist()
        .into_iter()
        .take(SHELF_FILMS_LIMIT)
        .collect();

    let watched = store
        .watched()
        .into_iter()
        .take(SHELF_FILMS_LIMIT)
        .collect();

    let catalogue = Catalogue::new(&data);
    let collections = catalogue
        .collections
        .into_iter()
        .filter(|card| store.is_playlist_followed(&card.id))
        .map(|card| {
            let new_count = store.new_film_ids(&card.id).len();
            ShelfCollection { card, new_count }
        })
        .collect();

    let own_playlists = store
        .own_playlists()
        .into_iter()
        .map(|playlist| {
            let count = store.playlist_items(&playlist.id).len();
            let cover_url = playlist_cover(&data, &playlist);
            ShelfPlaylist {
                id: playlist.id.clone(),
                title: playlist.title.clone(),
                cover_url,
                meta: own_playlist_meta(count, playlist.visibility),
                foreign: false,
            }
        })
        .collect();

    let foreign_playlists = store
        .follows()
        .playlists
        .into_iter()
        .filter(|playlist| {
            playlist.kind == PlaylistKind::User
                && playlist.owner_id != store.current_user_id()
                && playlist.visibility == Visibility::Public
        })
        .map(|playlist| {
            let count = store.playlist_items(&playlist.id).len();
            let new_count = store.new_film_ids(&playlist.id).len();
            let author = owner_name(&data, &playlist.owner_id);
            let cover_url = playlist_cover(&data, &playlist);
            ShelfPlaylist {
                id: playlist.id.clone(),
                title: playlist.title.clone(),
                cover_url,
                meta: foreign_playlist_meta(&author, count, new_count),
                foreign: true,
            }
        })
        .collect();

    let follows = store.follows();
    let clubs = follows
        .club_ids
        .iter()
        .filter_map(|id| catalogue.clubs.iter().find(|club| &club.id == id).cloned())
        .collect();

    ShelfModel {
        notes,
        watchlist,
        collections,
        own_playlists,
        foreign_playlists,
        clubs,
        watched,
    }
}

#[component]
fn ShelfLink(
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
fn NotePoster(film: Film) -> impl IntoView {
    let failed = RwSignal::new(false);
    let alt = format!("Постер фильма «{}»", film.title_ru);
    view! {
        {move || {
            if failed.get() || !poster_available(&film) {
                view! {
                    <span class="note-card__poster poster-fallback" aria-hidden="true"></span>
                }
                    .into_any()
            } else {
                let url = film.poster_url.clone();
                view! {
                    <img src=url alt=alt.clone() on:error=move |_| failed.set(true)/>
                }
                    .into_any()
            }
        }}
    }
}

#[component]
fn NoteCard(item: ShelfNote) -> impl IntoView {
    let ShelfNote { note, film } = item;
    let href = format!("/notes/{}/edit", note.id);
    let date = review_date_label(&note.watched_on);
    let meta = match note.rating {
        Some(rating) => format!("{date} · ★ {}", format_rating(rating)),
        None => date,
    };
    let text = (!note.text.trim().is_empty())
        .then(|| view! { <p class="note-card__text">{note.text.clone()}</p> });
    view! {
        <ShelfLink href=href class="note-card note-card--link">
            <NotePoster film=film.clone()/>
            <div class="note-card__body">
                <h3>{film.title_ru}</h3>
                <p class="meta">{meta}</p>
                {text}
            </div>
        </ShelfLink>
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
                        class="film-list__poster poster-fallback"
                        aria-hidden="true"
                    ></span>
                }
                    .into_any()
            } else {
                let url = film.poster_url.clone();
                view! {
                    <img
                        class="film-list__poster"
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
fn FilmListItem(film: Film) -> impl IntoView {
    let href = format!("/films/{}", film.id);
    let meta = film_meta(&film);
    view! {
        <ShelfLink href=href class="film-list__item">
            <FilmPoster film=film.clone()/>
            <span class="film-list__body">
                <span class="film-list__title">{film.title_ru}</span>
                <span class="film-list__meta">{meta}</span>
            </span>
            <span class="film-list__go" aria-hidden="true">"→"</span>
        </ShelfLink>
    }
}

#[component]
fn CollectionCard(item: ShelfCollection) -> impl IntoView {
    let ShelfCollection { card, new_count } = item;
    let href = format!("/p/{}", card.id);
    let number = format!("{:02}", card.number);
    let count = films_count_label(card.count);
    let posters: Vec<String> = card.posters.clone();
    let new_mark = (new_count > 0).then(|| {
        view! { <span class="new-mark mini__new">{new_films_label(new_count)}</span> }
    });
    view! {
        <ShelfLink href=href class="mini">
            <span class="mini__card">
                <span class="mini__collage" aria-hidden="true">
                    {posters
                        .into_iter()
                        .map(|poster| view! { <img src=poster alt=""/> })
                        .collect_view()}
                </span>
                <span class="mini__veil" aria-hidden="true"></span>
                {new_mark}
                <span class="mini__count">{count}</span>
                <span class="mini__title"><b>{number}</b>{card.title}</span>
                <span class="mini__meta">{card.author_meta}</span>
            </span>
        </ShelfLink>
    }
}

#[component]
fn PlaylistPoster(playlist: ShelfPlaylist) -> impl IntoView {
    let failed = RwSignal::new(false);
    let alt = format!("Обложка плейлиста «{}»", playlist.title);
    view! {
        {move || {
            let url = playlist
                .cover_url
                .clone()
                .filter(|url| !url.trim().is_empty());
            match url {
                Some(url) if !failed.get() => view! {
                    <img src=url alt=alt.clone() on:error=move |_| failed.set(true)/>
                }
                    .into_any(),
                _ => view! {
                    <span class="playlist__cover poster-fallback" aria-hidden="true"></span>
                }
                    .into_any(),
            }
        }}
    }
}

#[component]
fn PlaylistCard(playlist: ShelfPlaylist) -> impl IntoView {
    let href = format!("/p/{}", playlist.id);
    let class = if playlist.foreign {
        "playlist playlist--foreign"
    } else {
        "playlist"
    };
    let title = playlist.title.clone();
    let meta = playlist.meta.clone();
    view! {
        <ShelfLink href=href class=class>
            <PlaylistPoster playlist=playlist/>
            <span>{title}</span>
            <em>{meta}</em>
        </ShelfLink>
    }
}

#[component]
fn ClubCard(club: ClubCardData) -> impl IntoView {
    let href = format!("/club/{}", club.slug);
    let class = format!("club-card club-preset-{}", club.bg_preset);
    let meta = match &club.film_title {
        Some(film) => format!("Ведущий: {} · фильм «{}»", club.host_name, film),
        None => format!("Ведущий: {}", club.host_name),
    };
    let deadline = club
        .deadline_label
        .clone()
        .map(|label| view! { <span class="deadline">{label}</span> }.into_any());
    let marked_label = format!("Добавили: {}", club.watchers_count);
    let watchers = club.watchers_count;
    view! {
        <ShelfLink href=href class=class>
            <span class="club-card__head">
                <span class="club-card__eyebrow">{club.status_label}</span>
                {deadline}
            </span>
            <h3 class="club-card__title">{club.title}</h3>
            <p class="club-card__meta">{meta}</p>
            <span class="club-card__foot">
                <span class="club-card__marked" aria-label=marked_label><b>{watchers}</b></span>
                <span class="club-card__go">"Открыть клуб →"</span>
            </span>
        </ShelfLink>
    }
}

fn empty_block(text: &'static str, href: &'static str, action: &'static str) -> AnyView {
    view! {
        <div class="empty-state">
            <p class="empty-state__title">"Пока пусто"</p>
            <p class="empty-state__text">{text}</p>
            <ShelfLink href=href class="btn btn--line btn--block">{action}</ShelfLink>
        </div>
    }
    .into_any()
}

fn notes_body(notes: Vec<ShelfNote>) -> AnyView {
    if notes.is_empty() {
        return empty_block(
            "Здесь появятся ваши заметки о просмотрах.",
            "/notes",
            "Открыть заметки",
        );
    }
    view! {
        <div>
            {notes
                .into_iter()
                .map(|item| view! { <NoteCard item=item/> })
                .collect_view()}
        </div>
    }
    .into_any()
}

fn films_body(
    films: Vec<Film>,
    empty_text: &'static str,
    href: &'static str,
    action: &'static str,
) -> AnyView {
    if films.is_empty() {
        return empty_block(empty_text, href, action);
    }
    view! {
        <div class="film-list">
            {films
                .into_iter()
                .map(|film| view! { <FilmListItem film=film/> })
                .collect_view()}
        </div>
    }
    .into_any()
}

fn collections_body(collections: Vec<ShelfCollection>) -> AnyView {
    if collections.is_empty() {
        return empty_block(
            "Подпишитесь на подборки ведущих, чтобы видеть их здесь.",
            "/films?type=collections",
            "Все подборки",
        );
    }
    view! {
        <div class="mini-grid">
            {collections
                .into_iter()
                .map(|item| view! { <CollectionCard item=item/> })
                .collect_view()}
        </div>
    }
    .into_any()
}

fn playlists_body(
    playlists: Vec<ShelfPlaylist>,
    empty_text: &'static str,
    href: &'static str,
    action: &'static str,
) -> AnyView {
    if playlists.is_empty() {
        return empty_block(empty_text, href, action);
    }
    view! {
        <div class="playlists">
            {playlists
                .into_iter()
                .map(|playlist| view! { <PlaylistCard playlist=playlist/> })
                .collect_view()}
        </div>
    }
    .into_any()
}

fn clubs_body(clubs: Vec<ClubCardData>) -> AnyView {
    if clubs.is_empty() {
        return empty_block(
            "Подпишитесь на клуб, чтобы видеть его на полке.",
            "/films?type=clubs",
            "Все клубы",
        );
    }
    view! {
        <div>
            {clubs
                .into_iter()
                .map(|club| view! { <ClubCard club=club/> })
                .collect_view()}
        </div>
    }
    .into_any()
}

/// Экран S-03 «Моя полка».
#[component]
pub fn ShelfPage() -> impl IntoView {
    let store = expect_context::<DemoStore>();
    view! {
        <main class="wrap main">
            <div class="page-head">
                <h1>"Моя полка"</h1>
            </div>

            {move || {
                let model = shelf_model(&store);
                view! {
                    <section class="block" aria-labelledby="notes-title">
                        <div class="section-head">
                            <h2 class="section-title" id="notes-title">"Заметки"</h2>
                            <ShelfLink href="/notes" class="link-more">"Все заметки →"</ShelfLink>
                        </div>
                        {notes_body(model.notes)}
                    </section>

                    <section class="block" aria-labelledby="watchlist-title">
                        <div class="section-head">
                            <h2 class="section-title" id="watchlist-title">"Хочу посмотреть"</h2>
                            <ShelfLink href="/watchlist" class="link-more">
                                "Весь список →"
                            </ShelfLink>
                        </div>
                        {films_body(
                            model.watchlist,
                            "Отложите фильм, чтобы вернуться к нему позже.",
                            "/films",
                            "Найти фильм",
                        )}
                    </section>

                    <section class="block" aria-labelledby="collections-title">
                        <div class="section-head">
                            <h2 class="section-title" id="collections-title">"Подборки"</h2>
                            <ShelfLink href="/films" class="link-more">"Все →"</ShelfLink>
                        </div>
                        {collections_body(model.collections)}
                    </section>

                    <section class="block" aria-labelledby="playlists-title">
                        <div class="section-head">
                            <h2 class="section-title" id="playlists-title">"Мои плейлисты"</h2>
                            <ShelfLink href="/playlists" class="link-more">
                                "Все плейлисты →"
                            </ShelfLink>
                        </div>
                        {playlists_body(
                            model.own_playlists,
                            "Создайте первый плейлист в разделе плейлистов.",
                            "/playlists",
                            "Все плейлисты",
                        )}
                    </section>

                    <section class="block" aria-labelledby="foreign-playlists-title">
                        <div class="section-head">
                            <h2 class="section-title" id="foreign-playlists-title">
                                "Чужие плейлисты"
                            </h2>
                            <ShelfLink href="/films?type=playlists" class="link-more">
                                "Все →"
                            </ShelfLink>
                        </div>
                        {playlists_body(
                            model.foreign_playlists,
                            "Добавьте к себе публичный плейлист, чтобы следить за новыми фильмами.",
                            "/films?type=playlists",
                            "Найти плейлисты",
                        )}
                    </section>

                    <section class="block" aria-labelledby="clubs-title">
                        <div class="section-head">
                            <h2 class="section-title" id="clubs-title">"Клубы"</h2>
                            <ShelfLink href="/films" class="link-more">"Все →"</ShelfLink>
                        </div>
                        {clubs_body(model.clubs)}
                    </section>

                    <section class="block" aria-labelledby="watched-title">
                        <div class="section-head">
                            <h2 class="section-title" id="watched-title">"Просмотренные"</h2>
                            <ShelfLink href="/watched" class="link-more">"Все →"</ShelfLink>
                        </div>
                        {films_body(
                            model.watched,
                            "Здесь появятся фильмы, о которых вы написали заметку или отметили просмотр.",
                            "/watched",
                            "Все просмотренные",
                        )}
                    </section>
                }
            }}
        </main>
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use leptos::prelude::untrack;

    use super::*;
    use crate::demo::PlaylistKind;
    use crate::store::StorageBackend;

    #[derive(Default)]
    struct MemoryStorage;

    impl StorageBackend for MemoryStorage {
        fn get(&self, _key: &str) -> Option<String> {
            None
        }

        fn set(&self, _key: &str, _value: &str) {}
    }

    fn store() -> DemoStore {
        DemoStore::with_storage(Arc::new(MemoryStorage))
    }

    #[test]
    fn plurals_match_russian_rules() {
        assert_eq!(films_count_label(1), "1 фильм");
        assert_eq!(films_count_label(2), "2 фильма");
        assert_eq!(films_count_label(3), "3 фильма");
        assert_eq!(films_count_label(4), "4 фильма");
        assert_eq!(films_count_label(5), "5 фильмов");
        assert_eq!(films_count_label(11), "11 фильмов");
        assert_eq!(films_count_label(21), "21 фильм");
        assert_eq!(films_count_label(22), "22 фильма");

        assert_eq!(new_films_label(1), "1 новый фильм");
        assert_eq!(new_films_label(2), "2 новых фильма");
        assert_eq!(new_films_label(3), "3 новых фильма");
        assert_eq!(new_films_label(5), "5 новых фильмов");
        assert_eq!(new_films_label(11), "11 новых фильмов");
        assert_eq!(new_films_label(21), "21 новый фильм");
        assert_eq!(new_films_label(22), "22 новых фильма");
    }

    #[test]
    fn initial_shelf_matches_mockup_and_limits() {
        untrack(|| {
            let store = store();
            let model = shelf_model(&store);

            assert_eq!(model.notes.len(), SHELF_NOTES_LIMIT);
            let note_titles: Vec<&str> = model
                .notes
                .iter()
                .map(|item| item.film.title_ru.as_str())
                .collect();
            assert_eq!(note_titles, ["Перед рассветом", "После полуночи", "Драйв"]);
            assert_eq!(model.notes[0].note.id, "note-sunrise");
            assert_eq!(model.notes[0].note.rating, Some(4.5));
            assert_eq!(model.notes[1].note.rating, Some(4.0));
            assert_eq!(model.notes[2].note.rating, Some(5.0));

            let watchlist: Vec<&str> = model
                .watchlist
                .iter()
                .map(|film| film.title_ru.as_str())
                .collect();
            assert_eq!(
                watchlist,
                [
                    "Перед полуночью",
                    "Смерть ей к лицу",
                    "Зодиак",
                    "Соучастник"
                ]
            );

            let watched: Vec<&str> = model
                .watched
                .iter()
                .map(|film| film.title_ru.as_str())
                .collect();
            assert_eq!(
                watched,
                [
                    "Перед рассветом",
                    "После полуночи",
                    "Драйв",
                    "Семь",
                    "Перед закатом"
                ]
            );

            assert_eq!(model.collections.len(), 2);
            let night = &model.collections[0];
            assert_eq!(night.card.id, "night-city");
            assert_eq!(night.card.number, 1);
            assert_eq!(night.card.title, "Ночь города");
            assert_eq!(night.card.count, 4);
            assert_eq!(night.card.author_meta, "Ведущий · Ануар");
            assert_eq!(night.new_count, 2);
            assert_eq!(new_films_label(night.new_count), "2 новых фильма");
            let quiet = &model.collections[1];
            assert_eq!(quiet.card.id, "quiet-endings");
            assert_eq!(quiet.card.number, 2);
            assert_eq!(quiet.card.title, "Тихие финалы");
            assert_eq!(quiet.new_count, 0);

            assert_eq!(model.own_playlists.len(), 3);
            let own: Vec<(&str, &str)> = model
                .own_playlists
                .iter()
                .map(|p| (p.title.as_str(), p.meta.as_str()))
                .collect();
            assert_eq!(
                own,
                [
                    ("Вечернее кино", "3 фильма · приватный"),
                    ("Поездка за город", "4 фильма · приватный"),
                    ("Ночные города", "4 фильма · публичный"),
                ]
            );
            assert!(model.own_playlists.iter().all(|p| !p.foreign));
            assert_eq!(
                model.own_playlists[0].cover_url.as_deref(),
                Some("demo-posters/before-sunrise.jpg")
            );

            assert_eq!(model.foreign_playlists.len(), 1);
            let foreign = &model.foreign_playlists[0];
            assert_eq!(foreign.id, "doroga-domoy");
            assert_eq!(foreign.title, "Дорога домой");
            assert_eq!(foreign.meta, "Павел · 4 фильма · 1 новый фильм");
            assert!(foreign.foreign);
            assert_eq!(foreign.cover_url.as_deref(), Some("demo-posters/drive.jpg"));

            assert_eq!(model.clubs.len(), 1);
            let club = &model.clubs[0];
            assert_eq!(club.slug, "kino-club");
            assert_eq!(club.title, "Киноклуб");
            assert_eq!(club.status_label, "Идёт показ");
            assert_eq!(club.deadline_label.as_deref(), Some("Осталось 14 дней"));
            assert_eq!(club.watchers_count, 128);
            assert_eq!(club.film_title.as_deref(), Some("После полуночи"));
            assert_eq!(club.host_name, "Ануар Тлегенов");

            // Открытие полки не сбрасывает last_seen_at отслеживаний.
            let before: Vec<_> = store
                .snapshot()
                .data
                .playlist_follows
                .iter()
                .map(|f| (f.playlist_id.clone(), f.last_seen_at.clone()))
                .collect();
            let _ = shelf_model(&store);
            let after: Vec<_> = store
                .snapshot()
                .data
                .playlist_follows
                .iter()
                .map(|f| (f.playlist_id.clone(), f.last_seen_at.clone()))
                .collect();
            assert_eq!(before, after);
        });
    }

    #[test]
    fn shelf_respects_limits_and_storage_order() {
        untrack(|| {
            let store = store();
            store.update_data(|data| {
                let template = data
                    .film_notes
                    .iter()
                    .find(|note| note.id == "note-sunrise")
                    .unwrap()
                    .clone();
                for (index, film_id) in ["seven", "drive", "sunset", "zodiac"]
                    .into_iter()
                    .enumerate()
                {
                    let mut note = template.clone();
                    note.id = format!("note-extra-{index}");
                    note.film_id = film_id.to_string();
                    note.watched_on = crate::demo::demo_date(-(index as i32));
                    note.text = format!("Заметка {index}");
                    data.film_notes.push(note);
                }
                for (index, film_id) in ["sunrise", "seven", "sunset"].into_iter().enumerate() {
                    data.watchlist_items.push(crate::demo::WatchlistItem {
                        user_id: "maria".to_string(),
                        film_id: film_id.to_string(),
                        created_at: crate::demo::demo_datetime(index as i32 + 1, "09:00:00"),
                    });
                }
            });

            let model = shelf_model(&store);
            assert_eq!(model.notes.len(), SHELF_NOTES_LIMIT);
            assert_eq!(model.watchlist.len(), SHELF_FILMS_LIMIT);
            assert_eq!(model.watched.len(), SHELF_FILMS_LIMIT);
            // Новые заметки идут первыми: сегодняшняя дата (0) и -1.
            assert_eq!(model.notes[0].note.id, "note-extra-0");
            // Свежие элементы watchlist идут первыми по created_at.
            assert_eq!(model.watchlist[0].id, "sunset");
            assert_eq!(model.watchlist[1].id, "seven");
        });
    }

    #[test]
    fn shelf_collections_follow_subscriptions() {
        untrack(|| {
            let store = store();
            assert_eq!(shelf_model(&store).collections.len(), 2);

            assert!(store.unfollow_playlist("night-city"));
            let model = shelf_model(&store);
            assert_eq!(model.collections.len(), 1);
            assert_eq!(model.collections[0].card.id, "quiet-endings");
            assert_eq!(model.collections[0].card.number, 2);

            assert!(store.unfollow_playlist("quiet-endings"));
            assert!(shelf_model(&store).collections.is_empty());

            assert!(store.follow_playlist("night-city"));
            let model = shelf_model(&store);
            assert_eq!(model.collections.len(), 1);
            assert_eq!(model.collections[0].card.id, "night-city");
            assert_eq!(model.collections[0].card.number, 1);
            assert_eq!(model.collections[0].new_count, 0);
        });
    }

    #[test]
    fn empty_sources_produce_empty_shelf_blocks() {
        untrack(|| {
            let store = store();
            store.update_data(|data| {
                data.film_notes.retain(|note| note.user_id != "maria");
                data.watchlist_items.retain(|item| item.user_id != "maria");
                data.film_watches.retain(|watch| watch.user_id != "maria");
                data.club_watches.retain(|watch| watch.user_id != "maria");
                data.playlist_follows
                    .retain(|follow| follow.user_id != "maria");
                data.club_follows.retain(|follow| follow.user_id != "maria");
                data.influencer_follows
                    .retain(|follow| follow.user_id != "maria");
                data.playlists.retain(|playlist| {
                    playlist.owner_id != "maria" && playlist.kind != PlaylistKind::Curated
                });
            });
            let model = shelf_model(&store);
            assert!(model.notes.is_empty());
            assert!(model.watchlist.is_empty());
            assert!(model.collections.is_empty());
            assert!(model.own_playlists.is_empty());
            assert!(model.foreign_playlists.is_empty());
            assert!(model.clubs.is_empty());
            assert!(model.watched.is_empty());
        });
    }
}
