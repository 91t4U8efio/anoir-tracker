//! Картотека: чистые функции поиска, фильтрации и сбора данных для витрин и полных списков.

use crate::demo::{
    Club, ClubScreening, DemoData, Film, Influencer, PlaylistKind, ScreeningStatus, Visibility,
    DEMO_NOW,
};
use crate::params::{percent_encode, query_param};

/// Тип раздела картотеки. Порядок вариантов задаёт порядок витрин и групп поиска.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogueType {
    Films,
    Hosts,
    Clubs,
    Collections,
    Playlists,
}

impl CatalogueType {
    /// Все типы в порядке витрин.
    pub const ALL: [CatalogueType; 5] = [
        CatalogueType::Films,
        CatalogueType::Hosts,
        CatalogueType::Clubs,
        CatalogueType::Collections,
        CatalogueType::Playlists,
    ];

    /// Значение параметра `type` и суффикс ссылки «Все →».
    pub fn slug(self) -> &'static str {
        match self {
            CatalogueType::Films => "films",
            CatalogueType::Hosts => "hosts",
            CatalogueType::Clubs => "clubs",
            CatalogueType::Collections => "collections",
            CatalogueType::Playlists => "playlists",
        }
    }

    /// Заголовок раздела и полного списка.
    pub fn title(self) -> &'static str {
        match self {
            CatalogueType::Films => "Фильмы",
            CatalogueType::Hosts => "Ведущие",
            CatalogueType::Clubs => "Клубы",
            CatalogueType::Collections => "Подборки",
            CatalogueType::Playlists => "Плейлисты",
        }
    }

    /// Разбирает `type` из адреса. Неизвестное значение игнорируется.
    pub fn from_slug(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.slug() == value)
    }
}

/// Параметры картотеки из строки запроса.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogueQuery {
    /// `Some` даже для пустого `?q=`.
    pub q: Option<String>,
    pub kind: Option<CatalogueType>,
}

impl CatalogueQuery {
    /// Разбирает `q` и `type` из строки запроса (значения декодируются).
    pub fn parse(search: &str) -> Self {
        Self {
            q: query_param(search, "q"),
            kind: query_param(search, "type")
                .as_deref()
                .and_then(CatalogueType::from_slug),
        }
    }

    /// Режим поиска по всем типам (`?q=` без `type`).
    pub fn is_search(&self) -> bool {
        self.kind.is_none() && self.q.is_some()
    }

    /// Режим полного списка типа (`?type=`).
    pub fn is_list(&self) -> bool {
        self.kind.is_some()
    }

    /// Режим витрин (`/films` без `q` и `type`).
    pub fn is_showcase(&self) -> bool {
        self.kind.is_none() && self.q.is_none()
    }
}

/// Строит адрес `/films` с типом и/или поисковым запросом. Пустой `q` не добавляется.
pub fn films_href(q: Option<&str>, kind: Option<CatalogueType>) -> String {
    let mut href = "/films".to_string();
    let mut first = true;
    if let Some(kind) = kind {
        href.push(if first { '?' } else { '&' });
        first = false;
        href.push_str("type=");
        href.push_str(kind.slug());
    }
    if let Some(q) = q {
        let q = q.trim();
        if !q.is_empty() {
            href.push(if first { '?' } else { '&' });
            href.push_str("q=");
            href.push_str(&percent_encode(q));
        }
    }
    href
}

/// Карточка ведущего.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostCardData {
    pub id: String,
    pub slug: String,
    pub name: String,
    pub photo_url: Option<String>,
}

/// Карточка клуба с данными активного показа, если он есть.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClubCardData {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub bg_preset: String,
    pub host_name: String,
    pub film_title: Option<String>,
    pub has_active: bool,
    pub status_label: String,
    pub deadline_label: Option<String>,
    pub watchers_count: u32,
}

/// Карточка подборки.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollectionCardData {
    pub id: String,
    /// Порядковый номер подборки в картотеке (с 1).
    pub number: usize,
    pub title: String,
    pub count: usize,
    pub posters: Vec<String>,
    pub author_meta: String,
}

/// Карточка публичного плейлиста.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaylistCardData {
    pub id: String,
    pub title: String,
    pub author: String,
    pub count: usize,
    pub cover_url: Option<String>,
}

/// Результаты поиска или срез витрины по типам.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CatalogueResults {
    pub films: Vec<Film>,
    pub hosts: Vec<HostCardData>,
    pub clubs: Vec<ClubCardData>,
    pub collections: Vec<CollectionCardData>,
    pub playlists: Vec<PlaylistCardData>,
}

/// Непустая группа результатов с количеством элементов.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResultGroup {
    pub kind: CatalogueType,
    pub count: usize,
}

impl CatalogueResults {
    /// Общее число результатов.
    pub fn total(&self) -> usize {
        self.films.len()
            + self.hosts.len()
            + self.clubs.len()
            + self.collections.len()
            + self.playlists.len()
    }

    /// Нет ли результатов.
    pub fn is_empty(&self) -> bool {
        self.total() == 0
    }

    /// Непустые группы в порядке витрин.
    pub fn groups(&self) -> Vec<ResultGroup> {
        let mut groups = Vec::new();
        let mut push = |kind: CatalogueType, count: usize| {
            if count > 0 {
                groups.push(ResultGroup { kind, count });
            }
        };
        push(CatalogueType::Films, self.films.len());
        push(CatalogueType::Hosts, self.hosts.len());
        push(CatalogueType::Clubs, self.clubs.len());
        push(CatalogueType::Collections, self.collections.len());
        push(CatalogueType::Playlists, self.playlists.len());
        groups
    }

    /// Оставляет только элементы одного типа.
    pub fn retain_kind(&mut self, kind: CatalogueType) {
        if kind != CatalogueType::Films {
            self.films.clear();
        }
        if kind != CatalogueType::Hosts {
            self.hosts.clear();
        }
        if kind != CatalogueType::Clubs {
            self.clubs.clear();
        }
        if kind != CatalogueType::Collections {
            self.collections.clear();
        }
        if kind != CatalogueType::Playlists {
            self.playlists.clear();
        }
    }

    fn truncate(&mut self, limit: usize) {
        self.films.truncate(limit);
        self.hosts.truncate(limit);
        self.clubs.truncate(limit);
        self.collections.truncate(limit);
        self.playlists.truncate(limit);
    }
}

/// Полный каталог, собранный из демо-данных.
#[derive(Debug, Clone, PartialEq)]
pub struct Catalogue {
    pub films: Vec<Film>,
    pub hosts: Vec<HostCardData>,
    pub clubs: Vec<ClubCardData>,
    pub collections: Vec<CollectionCardData>,
    pub playlists: Vec<PlaylistCardData>,
}

impl Catalogue {
    /// Собирает картотеку из данных демо: только публичные плейлисты и подборки.
    pub fn new(data: &DemoData) -> Self {
        let films = data.films.clone();
        let hosts = data
            .influencers
            .iter()
            .map(|influencer| host_card(data, influencer))
            .collect();
        let clubs = data
            .clubs
            .iter()
            .map(|club| {
                let screening = data.club_screenings.iter().find(|screening| {
                    screening.club_id == club.id && screening.status == ScreeningStatus::Active
                });
                club_card(data, club, screening)
            })
            .collect();
        let collections = data
            .playlists
            .iter()
            .filter(|playlist| {
                playlist.kind == PlaylistKind::Curated && playlist.visibility == Visibility::Public
            })
            .enumerate()
            .map(|(index, playlist)| collection_card(data, playlist, index + 1))
            .collect();
        let playlists = data
            .playlists
            .iter()
            .filter(|playlist| {
                playlist.kind == PlaylistKind::User && playlist.visibility == Visibility::Public
            })
            .map(|playlist| playlist_card(data, playlist))
            .collect();

        Self {
            films,
            hosts,
            clubs,
            collections,
            playlists,
        }
    }

    /// Все элементы по типам без ограничений.
    pub fn all(&self) -> CatalogueResults {
        CatalogueResults {
            films: self.films.clone(),
            hosts: self.hosts.clone(),
            clubs: self.clubs.clone(),
            collections: self.collections.clone(),
            playlists: self.playlists.clone(),
        }
    }

    /// Витрина `/films`: фильмы как в макете, остальные типы до 3 карточек.
    pub fn showcase(&self) -> CatalogueResults {
        let mut films: Vec<Film> = SHOWCASE_FILM_IDS
            .iter()
            .filter_map(|id| self.films.iter().find(|film| film.id == *id).cloned())
            .collect();
        if films.len() < 2 {
            for film in &self.films {
                if films.len() >= 2 {
                    break;
                }
                if !films.iter().any(|item| item.id == film.id) {
                    films.push(film.clone());
                }
            }
        }
        CatalogueResults {
            films,
            hosts: self.hosts.iter().take(3).cloned().collect(),
            clubs: self.clubs.iter().take(3).cloned().collect(),
            collections: self.collections.iter().take(3).cloned().collect(),
            playlists: self.playlists.iter().take(3).cloned().collect(),
        }
    }

    /// Поиск по всем типам. Пустой запрос после `trim` ничего не находит.
    pub fn search(&self, query: &str) -> CatalogueResults {
        let needle = query.trim().to_lowercase();
        if needle.is_empty() {
            return CatalogueResults::default();
        }
        let matches = |values: &[&str]| {
            values
                .iter()
                .any(|value| value.to_lowercase().contains(&needle))
        };

        CatalogueResults {
            films: self
                .films
                .iter()
                .filter(|film| matches(&[&film.title_ru, &film.original_title]))
                .cloned()
                .collect(),
            hosts: self
                .hosts
                .iter()
                .filter(|host| matches(&[&host.name]))
                .cloned()
                .collect(),
            clubs: self
                .clubs
                .iter()
                .filter(|club| matches(&[&club.title]))
                .cloned()
                .collect(),
            collections: self
                .collections
                .iter()
                .filter(|collection| matches(&[&collection.title]))
                .cloned()
                .collect(),
            playlists: self
                .playlists
                .iter()
                .filter(|playlist| matches(&[&playlist.title]))
                .cloned()
                .collect(),
        }
    }

    /// Живая фильтрация витрины: до 3 карточек в каждой ленте, пустые скрываются.
    pub fn showcase_filtered(&self, query: &str) -> CatalogueResults {
        if query.trim().is_empty() {
            return self.showcase();
        }
        let mut results = self.search(query);
        results.truncate(3);
        results
    }

    /// Полный список выбранного типа с поиском только по этому типу.
    pub fn list(&self, kind: CatalogueType, query: &str) -> CatalogueResults {
        let mut results = if query.trim().is_empty() {
            self.all()
        } else {
            self.search(query)
        };
        results.retain_kind(kind);
        results
    }
}

/// Два фильма ленты «Фильмы» на витрине, как в макете `catalogue.html`.
const SHOWCASE_FILM_IDS: [&str; 2] = ["after-midnight", "seven"];

/// Активные клубы для гостевой главной: по карточке на каждый активный показ.
pub fn active_clubs(data: &DemoData) -> Vec<ClubCardData> {
    data.club_screenings
        .iter()
        .filter(|screening| screening.status == ScreeningStatus::Active)
        .filter_map(|screening| {
            let club = data
                .clubs
                .iter()
                .find(|club| club.id == screening.club_id)?;
            Some(club_card(data, club, Some(screening)))
        })
        .collect()
}

fn host_card(data: &DemoData, influencer: &Influencer) -> HostCardData {
    let photo_url = data
        .users
        .iter()
        .find(|user| user.id == influencer.user_id)
        .and_then(|user| user.avatar_url.clone());
    HostCardData {
        id: influencer.id.clone(),
        slug: influencer.slug.clone(),
        name: influencer.display_name.clone(),
        photo_url,
    }
}

fn club_card(data: &DemoData, club: &Club, screening: Option<&ClubScreening>) -> ClubCardData {
    let host_name = data
        .users
        .iter()
        .find(|user| user.id == club.host_id)
        .map(|user| user.display_name.clone())
        .unwrap_or_default();
    let film_title = screening.and_then(|screening| {
        data.films
            .iter()
            .find(|film| film.id == screening.film_id)
            .map(|film| film.title_ru.clone())
    });
    let has_active = screening.is_some();
    ClubCardData {
        id: club.id.clone(),
        slug: club.slug.clone(),
        title: club.title.clone(),
        bg_preset: club.bg_preset.clone(),
        host_name,
        film_title,
        has_active,
        status_label: if has_active {
            "Идёт показ".to_string()
        } else {
            "Нет активного показа".to_string()
        },
        deadline_label: screening.map(|screening| deadline_label(&screening.deadline_at, DEMO_NOW)),
        watchers_count: screening
            .map(|screening| screening.watchers_count)
            .unwrap_or(0),
    }
}

fn collection_card(
    data: &DemoData,
    playlist: &crate::demo::Playlist,
    number: usize,
) -> CollectionCardData {
    let mut items: Vec<_> = data
        .playlist_items
        .iter()
        .filter(|item| item.playlist_id == playlist.id)
        .collect();
    items.sort_by_key(|item| item.position);
    let posters = items
        .iter()
        .filter_map(|item| {
            data.films
                .iter()
                .find(|film| film.id == item.film_id)
                .map(|film| film.poster_url.clone())
        })
        .take(4)
        .collect();
    let owner_name = owner_display_name(data, &playlist.owner_id);
    let first_name = owner_name.split_whitespace().next().unwrap_or("");
    CollectionCardData {
        id: playlist.id.clone(),
        number,
        title: playlist.title.clone(),
        count: items.len(),
        posters,
        author_meta: format!("Ведущий · {first_name}"),
    }
}

fn playlist_card(data: &DemoData, playlist: &crate::demo::Playlist) -> PlaylistCardData {
    let count = data
        .playlist_items
        .iter()
        .filter(|item| item.playlist_id == playlist.id)
        .count();
    let cover_url = playlist
        .cover_film_id
        .as_deref()
        .and_then(|film_id| data.films.iter().find(|film| film.id == film_id))
        .or_else(|| {
            data.playlist_items
                .iter()
                .filter(|item| item.playlist_id == playlist.id)
                .min_by_key(|item| item.position)
                .and_then(|item| data.films.iter().find(|film| film.id == item.film_id))
        })
        .map(|film| film.poster_url.clone());
    PlaylistCardData {
        id: playlist.id.clone(),
        title: playlist.title.clone(),
        author: owner_display_name(data, &playlist.owner_id),
        count,
        cover_url,
    }
}

fn owner_display_name(data: &DemoData, owner_id: &str) -> String {
    data.users
        .iter()
        .find(|user| user.id == owner_id)
        .map(|user| user.display_name.clone())
        .unwrap_or_default()
}

/// Подпись срока показа: «Осталось 14 дней» и т. п.
pub fn deadline_label(deadline_at: &str, now: &str) -> String {
    let Some(deadline) = parse_date(deadline_at) else {
        return String::new();
    };
    let Some(now) = parse_date(now) else {
        return String::new();
    };
    let days = days_from_civil(deadline) - days_from_civil(now);
    if days < 0 {
        "Срок истёк".to_string()
    } else {
        format!("Осталось {days} {}", plural_days(days))
    }
}

fn plural_days(days: i64) -> &'static str {
    let n = days.rem_euclid(100);
    let n1 = days.rem_euclid(10);
    if (11..=14).contains(&n) {
        "дней"
    } else if n1 == 1 {
        "день"
    } else if (2..=4).contains(&n1) {
        "дня"
    } else {
        "дней"
    }
}

fn parse_date(value: &str) -> Option<(i64, u32, u32)> {
    let date = value.get(0..10)?;
    let mut parts = date.split('-');
    let year: i64 = parts.next()?.parse().ok()?;
    let month: u32 = parts.next()?.parse().ok()?;
    let day: u32 = parts.next()?.parse().ok()?;
    (parts.next().is_none() && (1..=12).contains(&month) && (1..=31).contains(&day))
        .then_some((year, month, day))
}

/// Число суток от 1970-01-01 по http://howardhinnant.github.io/date_algorithms.html.
fn days_from_civil(date: (i64, u32, u32)) -> i64 {
    let (year, month, day) = date;
    let year = if month <= 2 { year - 1 } else { year };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let yoe = year - era * 400;
    let mp = (i64::from(month) + 9) % 12;
    let doy = (153 * mp + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo_data::initial_data;

    fn catalogue() -> Catalogue {
        Catalogue::new(&initial_data())
    }

    #[test]
    fn showcase_order_and_limits_match_mockup() {
        let cat = catalogue();
        let showcase = cat.showcase();
        let film_titles: Vec<&str> = showcase.films.iter().map(|f| f.title_ru.as_str()).collect();
        assert_eq!(film_titles, ["После полуночи", "Семь"]);
        assert_eq!(showcase.hosts.len(), 1);
        assert_eq!(showcase.hosts[0].slug, "anuar");
        assert_eq!(showcase.hosts[0].name, "Ануар Тлегенов");
        assert_eq!(
            showcase.hosts[0].photo_url.as_deref(),
            Some("/demo-photos/curator.jpg")
        );
        assert_eq!(showcase.clubs.len(), 1);
        assert_eq!(showcase.clubs[0].title, "Клуб Ануара");
        assert_eq!(
            showcase.clubs[0].film_title.as_deref(),
            Some("После полуночи")
        );
        assert_eq!(
            showcase.clubs[0].deadline_label.as_deref(),
            Some("Осталось 14 дней")
        );
        assert_eq!(showcase.clubs[0].watchers_count, 128);
        let collection_titles: Vec<&str> = showcase
            .collections
            .iter()
            .map(|c| c.title.as_str())
            .collect();
        assert_eq!(collection_titles, ["Ночь города", "Тихие финалы"]);
        assert_eq!(showcase.collections[0].number, 1);
        assert_eq!(showcase.collections[0].count, 4);
        assert_eq!(showcase.collections[0].author_meta, "Ведущий · Ануар");
        assert_eq!(
            showcase.collections[0].posters,
            [
                "/demo-posters/drive.jpg",
                "/demo-posters/collateral.jpg",
                "/demo-posters/se7en.jpg",
                "/demo-posters/zodiac.jpg"
            ]
        );
        let playlist_titles: Vec<&str> = showcase
            .playlists
            .iter()
            .map(|p| p.title.as_str())
            .collect();
        assert_eq!(playlist_titles, ["Ночные города", "Дорога домой"]);
        assert_eq!(showcase.playlists[0].author, "Мария К.");
        assert_eq!(showcase.playlists[1].author, "Павел");
        assert_eq!(showcase.playlists[0].count, 4);
        assert_eq!(
            showcase.playlists[0].cover_url.as_deref(),
            Some("/demo-posters/cycle-past-midnight.jpg")
        );
    }

    #[test]
    fn private_playlists_are_excluded_everywhere() {
        let cat = catalogue();
        let titles: Vec<&str> = cat.playlists.iter().map(|p| p.title.as_str()).collect();
        assert_eq!(titles, ["Ночные города", "Дорога домой"]);
        for needle in ["Вечернее", "Поездка"] {
            assert!(cat.search(needle).is_empty(), "нашлось приватное: {needle}");
            let list = cat.list(CatalogueType::Playlists, needle);
            assert!(list.is_empty(), "полный список нашёл приватное: {needle}");
        }
        let all = cat.list(CatalogueType::Playlists, "");
        assert_eq!(all.playlists.len(), 2);
    }

    #[test]
    fn search_is_case_insensitive_and_matches_original_titles() {
        let cat = catalogue();
        let by_title = cat.search("  семь  ");
        assert_eq!(by_title.films.len(), 1);
        assert_eq!(by_title.films[0].id, "seven");
        let by_original = cat.search("se7en");
        assert_eq!(by_original.films.len(), 1);
        assert_eq!(by_original.films[0].id, "seven");
        assert_eq!(cat.search("ануар").hosts.len(), 1);
        assert_eq!(cat.search("клуб ануара").clubs.len(), 1);
        assert_eq!(cat.search("ночь города").collections.len(), 1);
        assert_eq!(cat.search("дорога домой").playlists.len(), 1);
        assert_eq!(cat.search("перед").films.len(), 3);
    }

    #[test]
    fn search_groups_keep_catalogue_order_and_counts() {
        let cat = catalogue();
        // «ноч» встречается в фильмах «После полуночи» и «Перед полуночью»,
        // подборке «Ночь города» и плейлисте «Ночные города».
        let results = cat.search("ноч");
        assert_eq!(
            results.groups(),
            [
                ResultGroup {
                    kind: CatalogueType::Films,
                    count: results.films.len()
                },
                ResultGroup {
                    kind: CatalogueType::Collections,
                    count: results.collections.len()
                },
                ResultGroup {
                    kind: CatalogueType::Playlists,
                    count: results.playlists.len()
                },
            ]
        );
        assert!(!results.films.is_empty());
        assert_eq!(results.collections.len(), 1);
        assert_eq!(results.playlists.len(), 1);
        // Порядок групп всегда по витринам, даже если пустые типы пропущены.
        let all_groups = cat.search("а").groups();
        let kinds: Vec<CatalogueType> = all_groups.iter().map(|g| g.kind).collect();
        let mut sorted = kinds.clone();
        sorted.sort_by_key(|kind| CatalogueType::ALL.iter().position(|k| k == kind));
        assert_eq!(kinds, sorted);
        assert!(all_groups.iter().all(|g| g.count > 0));
    }

    #[test]
    fn empty_query_and_no_results() {
        let cat = catalogue();
        assert!(cat.search("").is_empty());
        assert!(cat.search("   ").is_empty());
        assert!(cat.search("иван").is_empty());
        let filtered = cat.showcase_filtered("иван");
        assert!(filtered.is_empty());
        assert_eq!(cat.showcase_filtered("  "), cat.showcase());
    }

    #[test]
    fn live_showcase_filter_limits_to_three_and_hides_empty() {
        let cat = catalogue();
        let results = cat.showcase_filtered("перед");
        assert_eq!(results.films.len(), 3);
        assert!(results.hosts.is_empty());
        assert!(results.clubs.is_empty());
        assert!(results.collections.is_empty());
        assert!(results.playlists.is_empty());
    }

    #[test]
    fn full_list_filters_only_selected_type() {
        let cat = catalogue();
        let films = cat.list(CatalogueType::Films, "семь");
        assert_eq!(films.films.len(), 1);
        assert!(films.hosts.is_empty() && films.clubs.is_empty());
        let all_films = cat.list(CatalogueType::Films, "");
        assert_eq!(all_films.films.len(), 9);
        let all_hosts = cat.list(CatalogueType::Hosts, "  ");
        assert_eq!(all_hosts.hosts.len(), 1);
        let all_collections = cat.list(CatalogueType::Collections, "");
        assert_eq!(all_collections.collections.len(), 2);
        assert_eq!(all_collections.collections[1].number, 2);
        // Поиск по ведущему не находит фильм в полном списке фильмов.
        assert!(cat.list(CatalogueType::Films, "ануар").is_empty());
    }

    #[test]
    fn parses_and_encodes_query_and_type() {
        let parsed = CatalogueQuery::parse("?q=%D0%A1%D0%B5%D0%BC%D1%8C");
        assert_eq!(parsed.q.as_deref(), Some("Семь"));
        assert!(parsed.is_search());
        assert!(!parsed.is_showcase());
        let empty = CatalogueQuery::parse("?q=");
        assert_eq!(empty.q.as_deref(), Some(""));
        assert!(empty.is_search());
        let typed = CatalogueQuery::parse("?type=collections&q=%D0%9D%D0%BE%D1%87%D1%8C");
        assert_eq!(typed.kind, Some(CatalogueType::Collections));
        assert_eq!(typed.q.as_deref(), Some("Ночь"));
        assert!(typed.is_list());
        assert_eq!(
            CatalogueQuery::parse("?type=unknown"),
            CatalogueQuery {
                q: None,
                kind: None
            }
        );
        assert!(CatalogueQuery::parse("").is_showcase());

        assert_eq!(films_href(None, None), "/films");
        assert_eq!(
            films_href(Some(" Семь "), None),
            "/films?q=%D0%A1%D0%B5%D0%BC%D1%8C"
        );
        assert_eq!(
            films_href(None, Some(CatalogueType::Clubs)),
            "/films?type=clubs"
        );
        assert_eq!(
            films_href(Some("Семь"), Some(CatalogueType::Films)),
            "/films?type=films&q=%D0%A1%D0%B5%D0%BC%D1%8C"
        );
        assert_eq!(
            films_href(Some("  "), Some(CatalogueType::Films)),
            "/films?type=films"
        );
    }

    #[test]
    fn active_clubs_hide_when_no_active_screenings() {
        let mut data = initial_data();
        let active = active_clubs(&data);
        assert_eq!(active.len(), 1);
        assert_eq!(active[0].id, "anuar");
        assert!(active[0].has_active);

        for screening in &mut data.club_screenings {
            screening.status = ScreeningStatus::Archive;
        }
        assert!(active_clubs(&data).is_empty());
        let cat = Catalogue::new(&data);
        assert_eq!(cat.clubs.len(), 1);
        assert!(!cat.clubs[0].has_active);
        assert!(cat.clubs[0].deadline_label.is_none());
        assert_eq!(cat.clubs[0].status_label, "Нет активного показа");
    }

    #[test]
    fn deadline_label_pluralizes_days() {
        assert_eq!(
            deadline_label("2027-01-08T09:00:00Z", DEMO_NOW),
            "Осталось 14 дней"
        );
        assert_eq!(
            deadline_label("2026-12-26T09:00:00Z", DEMO_NOW),
            "Осталось 1 день"
        );
        assert_eq!(
            deadline_label("2026-12-27T09:00:00Z", DEMO_NOW),
            "Осталось 2 дня"
        );
        assert_eq!(
            deadline_label("2026-12-24T09:00:00Z", DEMO_NOW),
            "Срок истёк"
        );
    }
}
