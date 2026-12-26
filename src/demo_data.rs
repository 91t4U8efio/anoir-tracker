//! Начальные демо-данные по `PRODUCT.md`, раздел 7.3, и макетам из `design/screens/`.

use crate::demo::*;

/// Собирает начальный набор демо-данных.
pub fn initial_data() -> DemoData {
    DemoData {
        users: initial_users(),
        influencers: initial_influencers(),
        films: initial_films(),
        film_notes: initial_notes(),
        film_watches: initial_film_watches(),
        watchlist_items: initial_watchlist(),
        playlists: initial_playlists(),
        playlist_items: initial_playlist_items(),
        playlist_follows: initial_playlist_follows(),
        club_follows: initial_club_follows(),
        influencer_follows: initial_influencer_follows(),
        clubs: initial_clubs(),
        club_screenings: initial_screenings(),
        club_watches: initial_club_watches(),
        club_materials: initial_materials(),
        posts: initial_posts(),
        post_votes: initial_post_votes(),
        questions: initial_questions(),
        question_votes: initial_question_votes(),
    }
}

fn user(
    id: &str,
    telegram_id: i64,
    username: &str,
    display_name: &str,
    bio: &str,
    role: UserRole,
    created_at: &str,
) -> User {
    User {
        id: id.to_string(),
        telegram_id: Some(telegram_id),
        username: username.to_string(),
        display_name: display_name.to_string(),
        avatar_url: None,
        email: None,
        bio: bio.to_string(),
        role,
        is_banned: false,
        notification_settings: NotificationSettings::default(),
        pending_influencer_id: None,
        pending_ref_at: None,
        acquisition_influencer_id: None,
        acquisition_bound_at: None,
        created_at: created_at.to_string(),
        subscription: None,
    }
}

fn initial_users() -> Vec<User> {
    let created = demo_datetime(-120, "09:00:00");
    let mut maria = user(
        "maria",
        1001,
        "maria_k",
        "Мария К.",
        "Смотрю медленно, записываю мысли. Люблю тихое кино и разговоры после.",
        UserRole::User,
        &created,
    );
    maria.email = Some("maria@example.ru".to_string());
    maria.avatar_url = Some("М".to_string());
    maria.notification_settings = NotificationSettings {
        new_film: true,
        deadline: true,
        material: false,
        subscription_ending: true,
    };
    maria.subscription = Some(UserSubscription {
        active: true,
        until: demo_date(20),
    });

    let mut curator = user(
        "curator",
        1002,
        "curator",
        "Ануар Тлегенов",
        "Ведущий киноклуба. Подборки и показы.",
        UserRole::Host,
        &created,
    );
    curator.avatar_url = Some("demo-photos/curator.jpg".to_string());

    vec![
        maria,
        curator,
        user(
            "pavel",
            1003,
            "pavel",
            "Павел",
            "",
            UserRole::User,
            &created,
        ),
        user("anya", 1004, "anya", "Аня", "", UserRole::User, &created),
        user("igor", 1005, "igor", "Игорь", "", UserRole::User, &created),
        user("lena", 1006, "lena", "Лена", "", UserRole::User, &created),
        user(
            "anton",
            1007,
            "anton",
            "Антон",
            "",
            UserRole::User,
            &created,
        ),
    ]
}

fn initial_influencers() -> Vec<Influencer> {
    vec![Influencer {
        id: "curator".to_string(),
        user_id: "curator".to_string(),
        slug: "curator".to_string(),
        code: "CURATOR".to_string(),
        display_name: "Ануар Тлегенов".to_string(),
        is_active: true,
        created_at: demo_datetime(-120, "09:00:00"),
    }]
}

#[allow(clippy::too_many_arguments)]
fn film(
    id: &str,
    tmdb_id: Option<u64>,
    title_ru: &str,
    original_title: &str,
    year: u16,
    director: &str,
    synopsis: &str,
    poster: &str,
    genre: &str,
    screenwriters: &[&str],
    cast: &[&str],
    rating: f32,
    ratings_count: u32,
) -> Film {
    Film {
        id: id.to_string(),
        tmdb_id,
        title_ru: title_ru.to_string(),
        original_title: original_title.to_string(),
        year,
        director: director.to_string(),
        synopsis: synopsis.to_string(),
        poster_url: format!("demo-posters/{poster}"),
        updated_at: demo_datetime(-30, "09:00:00"),
        genre: genre.to_string(),
        screenwriters: screenwriters.iter().map(|s| s.to_string()).collect(),
        cast: cast.iter().map(|s| s.to_string()).collect(),
        rating,
        ratings_count,
    }
}

fn initial_films() -> Vec<Film> {
    vec![
        film(
            "seven",
            Some(807),
            "Семь",
            "Se7en",
            1995,
            "Дэвид Финчер",
            "Два детектива расследуют серию убийств, связанных с семью смертными грехами. Дело заканчивается развязкой, которую трудно забыть.",
            "se7en.jpg",
            "Триллер",
            &["Эндрю Кевин Уокер"],
            &["Брэд Питт", "Морган Фриман", "Гвинет Пэлтроу", "Кевин Спейси"],
            4.2,
            18,
        ),
        film(
            "sunrise",
            Some(76),
            "Перед рассветом",
            "Before Sunrise",
            1995,
            "Ричард Линклейтер",
            "Двое молодых людей знакомятся в поезде и проводят вместе ночь в Вене, разговаривая о жизни, любви и страхе потерь.",
            "before-sunrise.jpg",
            "Драма",
            &["Ричард Линклейтер", "Ким Кризан"],
            &["Итан Хоук", "Жюли Дельпи"],
            4.6,
            14,
        ),
        film(
            "sunset",
            Some(80),
            "Перед закатом",
            "Before Sunset",
            2004,
            "Ричард Линклейтер",
            "Спустя девять лет герои снова встречаются в Париже и проводят несколько часов в разговоре, который не успели закончить.",
            "before-sunset.jpg",
            "Драма",
            &["Ричард Линклейтер", "Жюли Дельпи", "Итан Хоук"],
            &["Итан Хоук", "Жюли Дельпи"],
            4.4,
            12,
        ),
        film(
            "before-midnight",
            Some(132344),
            "Перед полуночью",
            "Before Midnight",
            2013,
            "Ричард Линклейтер",
            "Спустя ещё девять лет герои проводят отпуск в Греции и проверяют, что осталось от прежних обещаний.",
            "before-midnight.jpg",
            "Драма",
            &["Ричард Линклейтер", "Жюли Дельпи", "Итан Хоук"],
            &["Итан Хоук", "Жюли Дельпи"],
            4.2,
            11,
        ),
        film(
            "after-midnight",
            None,
            "После полуночи",
            "After Midnight",
            1991,
            "Ноэль Харт",
            "Медленное кино о ночном городе и разговор о финале. История держит атмосферой и паузами сильнее, чем событиями.",
            "cycle-past-midnight.jpg",
            "Драма",
            &["Ноэль Харт"],
            &["Дэниел Роу", "Клэр Вуд", "Мартин Кейл"],
            4.1,
            16,
        ),
        film(
            "death",
            Some(9374),
            "Смерть ей к лицу",
            "Death Becomes Her",
            1992,
            "Роберт Земекис",
            "Две соперницы находят способ сохранить молодость и красоту. Расплата оказывается злой комедией о тщеславии.",
            "certified-copy.jpg",
            "Комедия",
            &["Дэвид Кепп", "Мартин Донован"],
            &["Мэрил Стрип", "Брюс Уиллис", "Голди Хоун"],
            3.8,
            9,
        ),
        film(
            "collateral",
            Some(1538),
            "Соучастник",
            "Collateral",
            2004,
            "Майкл Манн",
            "Таксист случайно становится водителем наёмного убийцы. Одна ночь в городе превращается в напряжённый разговор о выборе.",
            "collateral.jpg",
            "Триллер",
            &["Стюарт Битти"],
            &["Том Круз", "Джейми Фокс", "Джада Пинкетт-Смит"],
            4.0,
            10,
        ),
        film(
            "drive",
            Some(64690),
            "Драйв",
            "Drive",
            2011,
            "Николас Виндинг Рефн",
            "Каскадёр днём и водитель для грабежей ночью пытается помочь соседке и её сыну. Музыка и молчание героя здесь важнее слов.",
            "drive.jpg",
            "Криминал",
            &["Хуссейн Амини", "Хоссейн Амини"],
            &["Райан Гослинг", "Кэри Маллиган", "Брайан Крэнстон"],
            4.3,
            15,
        ),
        film(
            "zodiac",
            Some(1949),
            "Зодиак",
            "Zodiac",
            2007,
            "Дэвид Финчер",
            "Журналисты и детективы годами ищут серийного убийцу, который сам называет себя Зодиаком. Расследование становится испытанием времени.",
            "zodiac.jpg",
            "Детектив",
            &["Джеймс Вандербилт", "Роберт Грейсмит"],
            &["Джейк Джилленхол", "Марк Руффало", "Роберт Дауни-мл."],
            3.9,
            9,
        ),
    ]
}

fn author_note(
    id: &str,
    user_id: &str,
    film_id: &str,
    offset_days: i32,
    rating: f32,
    text: &str,
    is_published: bool,
) -> FilmNote {
    let date = demo_date(offset_days);
    let created_at = demo_datetime(offset_days, "12:00:00");
    FilmNote {
        id: id.to_string(),
        user_id: user_id.to_string(),
        film_id: film_id.to_string(),
        watched_on: date,
        rating: Some(rating),
        is_rewatch: false,
        is_liked: false,
        text: text.to_string(),
        is_published,
        created_at: created_at.clone(),
        updated_at: created_at,
        deleted_at: None,
    }
}

fn note(
    id: &str,
    film_id: &str,
    offset_days: i32,
    rating: f32,
    text: &str,
    is_published: bool,
) -> FilmNote {
    author_note(
        id,
        "maria",
        film_id,
        offset_days,
        rating,
        text,
        is_published,
    )
}

fn initial_notes() -> Vec<FilmNote> {
    let mut notes = vec![
        note(
            "note-sunrise",
            "sunrise",
            -13,
            4.5,
            "Тихий разговор о том, что не сказано вслух.",
            true,
        ),
        note(
            "note-after-midnight",
            "after-midnight",
            -17,
            4.0,
            "Атмосфера держит, но финал хочется обсудить.",
            false,
        ),
        note(
            "note-drive",
            "drive",
            -22,
            5.0,
            "Музыка и молчание героя работают сильнее слов.",
            false,
        ),
        note(
            "note-seven",
            "seven",
            -27,
            4.0,
            "Жёсткий триллер, который держит до последней сцены.",
            false,
        ),
    ];

    // Опубликованные отзывы других авторов из макетов design/screens/film-*.html.
    notes.push(author_note(
        "note-seven-anya",
        "anya",
        "seven",
        -27,
        4.5,
        "Финальный поворот меняет отношение ко всему расследованию",
        true,
    ));
    notes.push(author_note(
        "note-seven-pavel",
        "pavel",
        "seven",
        -15,
        3.5,
        "Мрачно и точно. После просмотра хочется пересмотреть первые сцены",
        true,
    ));
    notes.push(author_note(
        "note-sunrise-pavel",
        "pavel",
        "sunrise",
        -15,
        4.0,
        "Тихая история, в которой почти ничего не происходит и всё важно",
        true,
    ));

    for film_id in [
        "sunset",
        "before-midnight",
        "after-midnight",
        "death",
        "collateral",
        "drive",
        "zodiac",
    ] {
        notes.push(author_note(
            &format!("note-{film_id}-pavel"),
            "pavel",
            film_id,
            -15,
            3.5,
            "Точно и по делу. После просмотра хочется вернуться к началу",
            true,
        ));
        notes.push(author_note(
            &format!("note-{film_id}-anya"),
            "anya",
            film_id,
            -17,
            4.0,
            "Здесь важны детали и паузы. Хорошо, что можно обсудить после",
            true,
        ));
    }

    notes
}

fn initial_film_watches() -> Vec<FilmWatch> {
    vec![FilmWatch {
        user_id: "maria".to_string(),
        film_id: "sunset".to_string(),
        watched_at: demo_datetime(-35, "18:00:00"),
    }]
}

fn initial_watchlist() -> Vec<WatchlistItem> {
    vec![
        WatchlistItem {
            user_id: "maria".to_string(),
            film_id: "before-midnight".to_string(),
            created_at: demo_datetime(-5, "09:00:00"),
        },
        WatchlistItem {
            user_id: "maria".to_string(),
            film_id: "death".to_string(),
            created_at: demo_datetime(-6, "09:00:00"),
        },
        WatchlistItem {
            user_id: "maria".to_string(),
            film_id: "zodiac".to_string(),
            created_at: demo_datetime(-7, "09:00:00"),
        },
        WatchlistItem {
            user_id: "maria".to_string(),
            film_id: "collateral".to_string(),
            created_at: demo_datetime(-8, "09:00:00"),
        },
    ]
}

fn initial_playlists() -> Vec<Playlist> {
    let created = demo_datetime(-60, "09:00:00");
    vec![
        Playlist {
            id: "vechernee-kino".to_string(),
            owner_id: "maria".to_string(),
            kind: PlaylistKind::User,
            title: "Вечернее кино".to_string(),
            description: "Три разговора о том, что не сказано вслух: от рассвета до полуночи."
                .to_string(),
            canvas: None,
            visibility: Visibility::Private,
            cover_film_id: Some("sunrise".to_string()),
            created_at: created.clone(),
            updated_at: created.clone(),
            followers_count: 0,
        },
        Playlist {
            id: "poezdka-za-gorod".to_string(),
            owner_id: "maria".to_string(),
            kind: PlaylistKind::User,
            title: "Поездка за город".to_string(),
            description: "Четыре истории о дороге, после которых хочется пересмотреть маршрут."
                .to_string(),
            canvas: None,
            visibility: Visibility::Private,
            cover_film_id: Some("drive".to_string()),
            created_at: created.clone(),
            updated_at: created.clone(),
            followers_count: 0,
        },
        Playlist {
            id: "nochnye-goroda".to_string(),
            owner_id: "maria".to_string(),
            kind: PlaylistKind::User,
            title: "Ночные города".to_string(),
            description: "Четыре ночных города и четыре способа не вернуться домой.".to_string(),
            canvas: None,
            visibility: Visibility::Public,
            cover_film_id: Some("after-midnight".to_string()),
            created_at: created.clone(),
            updated_at: created.clone(),
            followers_count: 0,
        },
        Playlist {
            id: "doroga-domoy".to_string(),
            owner_id: "pavel".to_string(),
            kind: PlaylistKind::User,
            title: "Дорога домой".to_string(),
            description: "Четыре фильма о дороге, после которой возвращаться уже не хочется."
                .to_string(),
            canvas: None,
            visibility: Visibility::Public,
            cover_film_id: Some("drive".to_string()),
            created_at: created.clone(),
            updated_at: created.clone(),
            followers_count: 15,
        },
        Playlist {
            id: "night-city".to_string(),
            owner_id: "curator".to_string(),
            kind: PlaylistKind::Curated,
            title: "Ночь города".to_string(),
            description: "Один город, одна ночь и четыре способа не вернуться домой.".to_string(),
            canvas: Some(
                "Один город, одна ночь и четыре способа не вернуться домой. Фильмы идут от быстрой погони к медленному разговору: к финалу шум улиц стихает, и остаётся только то, что герои не сказали вслух."
                    .to_string(),
            ),
            visibility: Visibility::Public,
            cover_film_id: Some("drive".to_string()),
            created_at: created.clone(),
            updated_at: created.clone(),
            followers_count: 26,
        },
        Playlist {
            id: "quiet-endings".to_string(),
            owner_id: "curator".to_string(),
            kind: PlaylistKind::Curated,
            title: "Тихие финалы".to_string(),
            description: "Четыре разговора о времени, памяти и близости.".to_string(),
            canvas: Some(
                "Четыре разговора о времени, памяти и близости. Фильмы идут от ночной встречи к утреннему свету: к финалу шум города стихает, и остаётся только честный разговор."
                    .to_string(),
            ),
            visibility: Visibility::Public,
            cover_film_id: Some("before-midnight".to_string()),
            created_at: created.clone(),
            updated_at: created.clone(),
            followers_count: 18,
        },
    ]
}

#[allow(clippy::too_many_arguments)]
fn item(
    playlist_id: &str,
    film_id: &str,
    position: u32,
    note: &str,
    recommendation: &str,
    added_days: i32,
) -> PlaylistItem {
    PlaylistItem {
        id: format!("{playlist_id}-{position}"),
        playlist_id: playlist_id.to_string(),
        film_id: film_id.to_string(),
        position,
        note: note.to_string(),
        recommendation: recommendation.to_string(),
        added_at: demo_datetime(added_days, "09:00:00"),
    }
}

fn initial_playlist_items() -> Vec<PlaylistItem> {
    vec![
        item("vechernee-kino", "sunrise", 1, "", "", -50),
        item("vechernee-kino", "sunset", 2, "", "", -50),
        item("vechernee-kino", "before-midnight", 3, "", "", -50),
        item("poezdka-za-gorod", "drive", 1, "", "", -50),
        item("poezdka-za-gorod", "collateral", 2, "", "", -50),
        item("poezdka-za-gorod", "seven", 3, "", "", -50),
        item("poezdka-za-gorod", "zodiac", 4, "", "", -50),
        item("nochnye-goroda", "after-midnight", 1, "", "", -50),
        item("nochnye-goroda", "drive", 2, "", "", -50),
        item("nochnye-goroda", "collateral", 3, "", "", -50),
        item("nochnye-goroda", "zodiac", 4, "", "", -50),
        item("doroga-domoy", "drive", 1, "", "", -10),
        item("doroga-domoy", "sunset", 2, "", "", -50),
        item("doroga-domoy", "collateral", 3, "", "", -50),
        item("doroga-domoy", "after-midnight", 4, "", "", -50),
        item(
            "night-city",
            "drive",
            1,
            "Погоня без музыки и почти без слов: город здесь важнее героя. В первых сценах почти нет диалогов, и шум двигателя работает как продолжение разговора. Обратите внимание, как камера держит лицо героя в отражениях стёкол: к финалу эти отражения станут важнее слов.",
            "Смотрите первым: эта картина задаёт темп всей подборке и сразу задаёт правило — меньше объяснений, больше внимания к деталям. Если после первого фильма захочется сделать паузу, она здесь уместна.",
            -50,
        ),
        item(
            "night-city",
            "collateral",
            2,
            "Двое в такси за одну ночь успевают поговорить о работе, одиночестве и выборе.",
            "Второй фильм: после скорости — разговор.",
            -10,
        ),
        item(
            "night-city",
            "seven",
            3,
            "Дождь, сырость и финал, после которого трудно сразу встать с кресла.",
            "Третий фильм: город становится по-настоящему враждебным.",
            -50,
        ),
        item(
            "night-city",
            "zodiac",
            4,
            "Не погоня, а ожидание: город живёт своей жизнью, пока герои ищут ответ.",
            "Финал подборки: шум стихает, остаётся разговор.",
            -9,
        ),
        item(
            "quiet-endings",
            "before-midnight",
            1,
            "Спор в отпуске, где каждое слово бьёт по старой обиде.",
            "Смотрите первым: здесь уже есть напряжение, которое держит всю подборку.",
            -50,
        ),
        item(
            "quiet-endings",
            "sunrise",
            2,
            "Случайная встреча в поезде и ночь, в которой можно говорить обо всём.",
            "Второй фильм: после ссор — возвращение к началу.",
            -50,
        ),
        item(
            "quiet-endings",
            "sunset",
            3,
            "Встреча через девять лет и разговор, который невозможно закончить.",
            "Третий фильм: герои учатся слушать друг друга заново.",
            -50,
        ),
        item(
            "quiet-endings",
            "death",
            4,
            "Единственная комедия в подборке: о том, как тщеславие доводит до абсурда.",
            "Финал подборки: лёгкая интонация после серьёзного разговора.",
            -50,
        ),
    ]
}

fn initial_playlist_follows() -> Vec<PlaylistFollow> {
    let followed_at = demo_datetime(-12, "09:00:00");
    vec![
        PlaylistFollow {
            user_id: "maria".to_string(),
            playlist_id: "doroga-domoy".to_string(),
            created_at: followed_at.clone(),
            last_seen_at: followed_at.clone(),
        },
        PlaylistFollow {
            user_id: "maria".to_string(),
            playlist_id: "night-city".to_string(),
            created_at: followed_at.clone(),
            last_seen_at: followed_at.clone(),
        },
        PlaylistFollow {
            user_id: "maria".to_string(),
            playlist_id: "quiet-endings".to_string(),
            created_at: followed_at.clone(),
            last_seen_at: followed_at,
        },
    ]
}

fn initial_club_follows() -> Vec<ClubFollow> {
    vec![ClubFollow {
        club_id: "kino-club".to_string(),
        user_id: "maria".to_string(),
        created_at: demo_datetime(-40, "09:00:00"),
    }]
}

fn initial_influencer_follows() -> Vec<InfluencerFollow> {
    vec![InfluencerFollow {
        user_id: "maria".to_string(),
        influencer_id: "curator".to_string(),
        created_at: demo_datetime(-40, "09:00:00"),
    }]
}

fn initial_clubs() -> Vec<Club> {
    vec![Club {
        id: "kino-club".to_string(),
        slug: "kino-club".to_string(),
        title: "Киноклуб".to_string(),
        description: "Показы, разборы и разговоры о кино.".to_string(),
        host_id: "curator".to_string(),
        bg_preset: "night".to_string(),
        bg_seed: 128,
        bg_version: 1,
        created_at: demo_datetime(-100, "09:00:00"),
    }]
}

fn initial_screenings() -> Vec<ClubScreening> {
    vec![
        ClubScreening {
            id: "active".to_string(),
            club_id: "kino-club".to_string(),
            film_id: "after-midnight".to_string(),
            host_note: "Медленное кино о ночном городе и разговор о финале.".to_string(),
            announced_at: demo_datetime(-7, "09:00:00"),
            deadline_at: demo_datetime(14, "09:00:00"),
            status: ScreeningStatus::Active,
            created_at: demo_datetime(-7, "09:00:00"),
            watchers_count: 128,
        },
        ClubScreening {
            id: "seven".to_string(),
            club_id: "kino-club".to_string(),
            film_id: "seven".to_string(),
            host_note: "Финальный поворот здесь работает как замок: всё, что казалось деталью, вдруг становится уликой."
                .to_string(),
            announced_at: demo_datetime(-45, "09:00:00"),
            deadline_at: demo_datetime(-32, "09:00:00"),
            status: ScreeningStatus::Archive,
            created_at: demo_datetime(-45, "09:00:00"),
            watchers_count: 164,
        },
        ClubScreening {
            id: "drive".to_string(),
            club_id: "kino-club".to_string(),
            film_id: "drive".to_string(),
            host_note: "История о дороге, скорости и молчании, где город важнее героя.".to_string(),
            announced_at: demo_datetime(-59, "09:00:00"),
            deadline_at: demo_datetime(-46, "09:00:00"),
            status: ScreeningStatus::Archive,
            created_at: demo_datetime(-59, "09:00:00"),
            watchers_count: 0,
        },
        ClubScreening {
            id: "zodiac".to_string(),
            club_id: "kino-club".to_string(),
            film_id: "zodiac".to_string(),
            host_note: "Расследование, которое растягивается на годы и меняет всех, кто его ведёт."
                .to_string(),
            announced_at: demo_datetime(-73, "09:00:00"),
            deadline_at: demo_datetime(-60, "09:00:00"),
            status: ScreeningStatus::Archive,
            created_at: demo_datetime(-73, "09:00:00"),
            watchers_count: 0,
        },
    ]
}

fn initial_club_watches() -> Vec<ClubWatch> {
    vec![ClubWatch {
        screening_id: "active".to_string(),
        user_id: "maria".to_string(),
        watched_at: demo_datetime(-17, "14:20:00"),
    }]
}

#[allow(clippy::too_many_arguments)]
fn material(
    id: &str,
    kind: MaterialKind,
    title: &str,
    body: &str,
    url: Option<&str>,
    is_main: bool,
    is_pinned: bool,
    pin_order: Option<u32>,
    published_days: i32,
) -> ClubMaterial {
    ClubMaterial {
        id: id.to_string(),
        screening_id: "active".to_string(),
        kind,
        title: title.to_string(),
        body: body.to_string(),
        url: url.map(|s| s.to_string()),
        is_main,
        is_pinned,
        pin_order,
        published_at: demo_datetime(published_days, "09:00:00"),
    }
}

fn initial_materials() -> Vec<ClubMaterial> {
    vec![
        material(
            "material-main",
            MaterialKind::Stream,
            "Финальное обсуждение на Twitch",
            "Стрим после окончания показа: разберём финал и ответим на вопросы.",
            Some("https://www.twitch.tv/anoir"),
            true,
            false,
            None,
            -1,
        ),
        material(
            "material-tips",
            MaterialKind::Post,
            "С чего начать: три подсказки перед просмотром",
            "Не ищите сюжетных поворотов: здесь важнее настроение и паузы. Смотрите в тишине и не перематывайте медленные сцены.",
            None,
            false,
            true,
            Some(1),
            -14,
        ),
        material(
            "material-city",
            MaterialKind::Article,
            "Город, который не спит: разбор «После полуночи»",
            "Финальный разбор: как устроен финал, зачем в кадре часы и почему город здесь важнее героя.",
            Some("#"),
            false,
            true,
            Some(2),
            -12,
        ),
        material(
            "material-pool",
            MaterialKind::VideoEssay,
            "Как снимали сцену в бассейне",
            "Видеоразбор: свет, монтаж и склейки в одной сцене.",
            Some("#"),
            false,
            true,
            Some(3),
            -10,
        ),
        material(
            "material-light",
            MaterialKind::Post,
            "Почему в первой сцене так мало света",
            "Так задаётся тон: до полуночи герой ещё не видит город целиком. Сравните эту сцену с финальной.",
            None,
            false,
            false,
            None,
            -8,
        ),
        material(
            "material-slow",
            MaterialKind::Post,
            "Смотрим медленно",
            "В этом фильме тишина — часть диалога. Если сцена кажется пустой, дайте ей время: она работает на контекст следующей.",
            None,
            false,
            false,
            None,
            -6,
        ),
    ]
}

#[allow(clippy::too_many_arguments)]
fn post(
    id: &str,
    user_id: &str,
    parent_id: Option<&str>,
    depth: u8,
    body: &str,
    offset_days: i32,
    time: &str,
    votes_count: u32,
) -> Post {
    Post {
        id: id.to_string(),
        screening_id: "active".to_string(),
        user_id: user_id.to_string(),
        parent_id: parent_id.map(|s| s.to_string()),
        depth,
        body: body.to_string(),
        created_at: demo_datetime(offset_days, time),
        deleted_at: None,
        deleted_by_id: None,
        votes_count,
    }
}

fn initial_posts() -> Vec<Post> {
    let mut deleted = post(
        "post-deleted",
        "pavel",
        Some("post-igor-root"),
        1,
        "Удалённый комментарий",
        -14,
        "10:00:00",
        0,
    );
    deleted.deleted_at = Some(demo_datetime(-14, "10:30:00"));
    deleted.deleted_by_id = Some("curator".to_string());

    vec![
        post(
            "post-host-root",
            "curator",
            None,
            0,
            "С чего начать: три подсказки перед просмотром",
            -14,
            "18:00:00",
            0,
        ),
        post(
            "post-maria-host-reply",
            "maria",
            Some("post-host-root"),
            1,
            "Спасибо за подсказку про паузы. На первом просмотре хотелось ускорить, теперь попробую иначе.",
            -13,
            "11:20:00",
            4,
        ),
        post(
            "post-pavel-host-reply-1",
            "pavel",
            Some("post-host-root"),
            1,
            "А часы в кадре — это часть того же настроения или отдельная загадка?",
            -13,
            "11:32:00",
            3,
        ),
        post(
            "post-pavel-host-reply-2",
            "pavel",
            Some("post-maria-host-reply"),
            2,
            "Согласен: паузы здесь важнее действия. Особенно в сцене на мосту.",
            -13,
            "11:45:00",
            2,
        ),
        post(
            "post-anya-host-reply",
            "anya",
            Some("post-host-root"),
            1,
            "После подсказки про тишину пересмотрела первую сцену. Совсем другое впечатление.",
            -13,
            "12:05:00",
            2,
        ),
        post(
            "post-maria-root",
            "maria",
            None,
            0,
            "Финал сработал только на втором просмотре: город так и не отпускает героя. Кто ещё заметил, что часы в кадре идут назад?",
            -13,
            "11:20:00",
            6,
        ),
        post(
            "post-pavel-maria-reply",
            "pavel",
            Some("post-maria-root"),
            1,
            "Заметил то же самое. И свет в окнах гаснет ровно по секундам.",
            -13,
            "12:05:00",
            3,
        ),
        post(
            "post-maria-nested-reply",
            "maria",
            Some("post-pavel-maria-reply"),
            2,
            "Тогда сцена на мосту — это обратный отсчёт.",
            -13,
            "12:22:00",
            1,
        ),
        post(
            "post-igor-root",
            "igor",
            None,
            0,
            "Посмотрел ночью — атмосфера держит, но середина провисает. К финалу город становится главным героем.",
            -14,
            "18:40:00",
            4,
        ),
        deleted,
        post(
            "post-lena-igor-reply",
            "lena",
            Some("post-igor-root"),
            1,
            "Согласна про середину, но финал всё вытягивает.",
            -14,
            "19:10:00",
            2,
        ),
        post(
            "post-anton-igor-reply",
            "anton",
            Some("post-igor-root"),
            1,
            "И музыка почти не замолкает — как будто ночь и есть саундтрек.",
            -14,
            "21:05:00",
            1,
        ),
        post(
            "post-anya-root",
            "anya",
            None,
            0,
            "После этого фильма хочется пересмотреть первую сцену. Столько деталей в начале я пропустила.",
            -15,
            "16:12:00",
            2,
        ),
    ]
}

fn initial_post_votes() -> Vec<PostVote> {
    vec![
        PostVote {
            post_id: "post-maria-host-reply".to_string(),
            user_id: "maria".to_string(),
            created_at: demo_datetime(-13, "11:25:00"),
        },
        PostVote {
            post_id: "post-maria-root".to_string(),
            user_id: "maria".to_string(),
            created_at: demo_datetime(-13, "11:25:00"),
        },
    ]
}

fn initial_questions() -> Vec<Question> {
    vec![
        Question {
            id: "question-bridge".to_string(),
            screening_id: "active".to_string(),
            user_id: "pavel".to_string(),
            body: "Почему в финале герой возвращается именно на мост? Это кольцо с первой сценой?"
                .to_string(),
            created_at: demo_datetime(-14, "06:40:00"),
            deleted_at: None,
            votes_count: 9,
        },
        Question {
            id: "question-clock".to_string(),
            screening_id: "active".to_string(),
            user_id: "anya".to_string(),
            body: "Часы в кадре показывают разное время. Это ошибка или задумка?".to_string(),
            created_at: demo_datetime(-15, "15:05:00"),
            deleted_at: None,
            votes_count: 7,
        },
        Question {
            id: "question-pool".to_string(),
            screening_id: "active".to_string(),
            user_id: "igor".to_string(),
            body: "Как снимали сцену в бассейне? Она правда без монтажа?".to_string(),
            created_at: demo_datetime(-16, "20:15:00"),
            deleted_at: None,
            votes_count: 5,
        },
        Question {
            id: "question-title".to_string(),
            screening_id: "active".to_string(),
            user_id: "lena".to_string(),
            body: "Почему фильм называется «После полуночи», если герой почти не спит?".to_string(),
            created_at: demo_datetime(-17, "09:30:00"),
            deleted_at: None,
            votes_count: 3,
        },
    ]
}

fn initial_question_votes() -> Vec<QuestionVote> {
    vec![QuestionVote {
        question_id: "question-bridge".to_string(),
        user_id: "maria".to_string(),
        created_at: demo_datetime(-13, "10:00:00"),
    }]
}
