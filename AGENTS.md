# ANOIR — инструкции репозитория

## Кто читает этот файл

- **Руководитель** (сессия в корне репозитория): сначала прочитай `LEAD.md`, затем `docs/plans/state.md` и `docs/plans/demo-frontend.md` (раздел 4 и карточку текущей задачи). Этот файл — короткая карта репозитория для исполнителей.
- **Исполнитель Machinist**: работай только по тексту своего issue и этому файлу. Не читай `LEAD.md`, `docs/plans/pipeline.md`, `docs/plans/demo-frontend.md` целиком и не загружай целиком `PRODUCT.md`, `TECH_SPEC.md`, `BUSINESS.md`. Нужные выдержки уже есть в issue.

## Проект

ANOIR — русскоязычный кинотрекер с киноклубом. Ближайшая работа — демо-фронтенд для презентации: Leptos в клиентском режиме, статическая сборка WASM, PWA, данные в коде или JSON, состояние в сигналах и `localStorage`. Бэкенда, Axum, базы и настоящих платежей в демо нет.

Цели: `PRODUCT.md`, раздел 8 и раздел 6. План задач: `docs/plans/demo-frontend.md`. Макеты: `design/screens/`, общий CSS: `design/screens/afisha-screens.css`, шрифты: `design/fonts/`. Решение владельца 25.12.2026: демо показывает только платного пользователя Марию К.; входа, гостя, бесплатного и ведущего в интерфейсе нет.

## Карта репозитория

Обновляй этот раздел тем же коммитом, в котором добавил модуль, изменил экспорт или общее правило. Строка на модуль: за что отвечает, что экспортирует, где лежит. Не переписывай описание системы целиком.

Сейчас в репозитории:

- `PRODUCT.md`, `TECH_SPEC.md`, `BUSINESS.md` — цели проекта, не код.
- `docs/plans/demo-frontend.md` — план задач.
- `docs/plans/pipeline.md`, `docs/plans/state.md` — пайплайн и состояние работ.
- `design/` — макеты, снимки, CSS и шрифты. Файлы `*-edited.html` и `edits-log.md` не изменять: это история правок.
- `.pi/settings.json` — настройка Pi для репозитория: уровень размышления `low`. Не менять без указания руководителя.
- `LEAD.md` — контекст руководителя, исполнителю не нужен.
- `Cargo.toml`, `Cargo.lock`, `Trunk.toml`, `index.html` — Cargo-проект Leptos CSR и точка сборки Trunk.
- `src/main.rs` — точка входа WASM: `mount()` из `anoir::app`.
- `src/lib.rs` — экспортирует модули `app`, `catalogue`, `catalogue_page`, `demo`, `demo_data`, `film`, `film_page`, `list_page`, `note`, `notes_page`, `params`, `playlist_editor`, `playlist_editor_page`, `playlists_page`, `routes`, `shelf_page`, `store`, `theme` и публичные `DemoStore`, `DEMO_NOW`, `initial_data`, `initial_state`, `PersistedState`, `STORAGE_KEY`, `Catalogue`, `CatalogueQuery`, `CatalogueType`, `films_href`, `ShelfModel`, `shelf_model`, `films_count_label`, `new_films_label`, `foreign_playlist_meta`, `plural_films`, `plural_new_films`, `plural_playlists`, `playlists_count_label`.
- `src/app.rs` — `App`, `mount()`, `Shell`: оболочка с `.topbar` (бренд и кнопка профиля), `.actionbar` с «Назад» на `/films/<id>`, `/notes`, `/notes/new`, `/notes/<id>/edit`, `/watched`, `/watchlist`, `/playlists`, `/p/<id>` (история приложения `take_back_target`, при прямом открытии — `/films`, `/`, `/`, `/notes`, `/`, `/`, `/`, свой плейлист `/playlists` или чужой `/films`), классы `notes-page`/`note-edit-page`/`list-page` на `<body>` по маршруту, нижняя панель (у своего `/p/<id>` активна «Моя полка», у чужого — «Картотека»); экраны `ShelfPage` (`/`), `StubPage` на остальных будущих маршрутах, `DemoPage` (`/demo`: тема, сброс), `CataloguePage` (`/films`), `FilmPage` (`/films/:id`), `NotesPage`, `NoteNewPage`, `NoteEditPage`, `WatchedPage` (`/watched`), `WatchlistPage` (`/watchlist`), `PlaylistsPage` (`/playlists`), `PlaylistEditorPage` (`/playlists/new`, `/playlists/:id/edit`), `PlaylistPage` (`/p/:id`); `Actionbar(title, fallback, long)` с `.actionbar__title--long`; применение темы через контекст `RwSignal<Theme>`; создаёт `DemoStore`, черновик заметки `RwSignal<Option<NoteDraft>>`, черновик плейлиста `RwSignal<Option<PlaylistDraft>>` и подтверждение создания плейлиста `RwSignal<Option<String>>`; классы `editor-page` на `<body>`.
- `src/params.rs` — `percent_decode`, `percent_encode`, `query_param`: кодирование и разбор параметров строки запроса.
- `src/catalogue.rs` — `CatalogueType`, `CatalogueQuery`, `CatalogueResults`, `Catalogue`, `HostCardData`, `ClubCardData`, `CollectionCardData`, `PlaylistCardData`, `active_clubs`, `films_href`, `deadline_label`: чистые функции поиска/фильтрации картотеки (публичные плейлисты и подборки, порядок групп и витрин, активные клубы) и разбор/кодирование `q` и `type`.
- `src/catalogue_page.rs` — `CataloguePage` (`/films`: витрины, поиск `?q=`, полный список `?type=`, живой ввод; `/films?pick=note`: «Выбор фильма» с поиском по 9 фильмам и переходом на `/notes/new?film=<id>`; `/films?pick=playlist`: выбор фильма в черновик плейлиста и возврат в редактор), карточки фильма, ведущего, клуба, подборки и плейлиста.
- `src/film.rs` — `PlaylistAdd`, `next_rating`, `format_rating`, `poster_available`, `review_date_label`, `review_text`, `find_note`, `is_watched`, `is_in_watchlist`, `set_rating`, `toggle_watched`, `remove_from_watchlist`, `toggle_watchlist`, `add_film_to_playlist`, `published_reviews`: правила карточки фильма S-06 (оценка, отметки, плейлисты, отзывы).
- `src/list_page.rs` — `film_meta`, `WatchedAction`, `watched_action`, `personal_score`, `WatchedPage` (`/watched` S-12: компактные карточки `.film-entry--compact`, оценка, «Открыть заметку →»/«Добавить заметку», пустое состояние), `WatchlistPage` (`/watchlist` S-13: компактные карточки, «Убрать», пустое состояние).
- `src/film_page.rs` — `FilmPage` (`/films/<id>` S-06: шапка с постером/заглушкой, оценка, «О фильме», действия, лист «Добавить в плейлист», отзывы, `.notice[role="status"]` для добавления/создания плейлиста и пустое состояние).
- `src/note.rs` — `FEED_PAGE_SIZE`, `month_genitive`, `note_day_label`, `require_film`, `NoteDayGroup`, `group_notes_by_day`, `initial_feed_limit`, `load_more_limit`, `feed_slice`, `NoteDraft`, `save_note`, `update_note`, `set_note_published`, `delete_note`, `existing_rating`: даты, порции ленты, черновик и правила заметок S-15/S-16/S-17.
- `src/notes_page.rs` — `NotesPage` (`/notes` S-15: лента по дням, постеры/заглушки, оценки, статус публикации, FAB, пустое состояние, подгрузка по 5), `NoteNewPage` (`/notes/new` S-16: выбор фильма, карточка с оценкой, черновик, ошибка «Выберите фильм.», создание/обновление), `NoteEditPage` (`/notes/<id>/edit` S-17: правка, публикация, удаление листом, «Заметка не найдена»).
- `src/playlist_editor.rs` — `TITLE_ERROR`, `PlaylistDraft` (`add_film`, `effective_cover`), `effective_cover`, `validate_title`, `unique_playlist_id`, `create_playlist`, `update_playlist`, `set_playlist_visibility`, `move_film`, `is_editor_path`, `edit_id_from_path`: чистые правила S-14 (черновик, уникальные id, позиции, сохранение id/added_at, порядок и публичность).
- `src/playlist_editor_page.rs` — `PlaylistEditorPage` (`/playlists/new` S-14: название/описание, обложка из фильмов или подсказка, пустой список, `?film=<id>`, ошибка названия, сохранение с подтверждением из листа фильма; `/playlists/<id>/edit`: предзаполнение, личная и средняя оценка, ручка drag-and-drop и порядок, «Убрать», «＋ Добавить фильм», копирование ссылки, публичность без «Сохранить», удаление листом, чужой/несуществующий — «Плейлист не найден»).
- `src/playlists_page.rs` — `plural_playlists`, `playlists_count_label`, `COLLECTION_TEXT_LIMIT`, `collection_text_is_long`, `copy_to_clipboard`, `PlaylistsPage` (`/playlists` S-11: особые карточки «Просмотренные» и «Хочу посмотреть», список своих плейлистов с обложками/бейджами/карандашом, «＋ Создать», пустое состояние), `PlaylistPage` (`/p/<id>` S-10: для пользовательского плейлиста — шапка `.list-hero`, фильмы по порядку, действия владельца с копированием ссылки и листом удаления, подписка/отписка чужого публичного плейлиста с листом и счётчиком, отметка `last_seen_at`, пустой плейлист; для `PlaylistKind::Curated` — шапка `.list-hero--collection` с номером, автором, коллажем и замыслом, метка новых фильмов со сбросом при открытии, кнопка следования, карточки `.collection-film` с заметкой/рекомендацией и сворачиванием длинного текста; заглушки и «Плейлист не найден»).
- `src/shelf_page.rs` — `SHELF_NOTES_LIMIT`, `SHELF_FILMS_LIMIT`, `plural_films`, `films_count_label`, `plural_new_films`, `new_films_label`, `foreign_playlist_meta`, `ShelfNote`, `ShelfCollection`, `ShelfPlaylist`, `ShelfModel`, `shelf_model`, `ShelfPage` (`/` S-03 «Моя полка»: семь блоков в порядке макета, заметки до 3, фильмы до 5, только отслеживаемые подборки с номером, коллажем и меткой `new-mark` по `new_film_ids`, свои и чужие плейлисты, клубы, пустые состояния, заглушки постеров).
- `src/routes.rs` — `Page`, `Tab`, `title_for_path`, `tab_for_path`: заголовки экранов и активная вкладка по пути.
- `src/demo.rs` — `DEMO_NOW`, `demo_date`, `demo_datetime`, `UserRole`, `NotificationSettings`, `UserSubscription`, `User`, `Influencer`, `Film`, `FilmNote`, `FilmWatch`, `WatchlistItem`, `PlaylistKind`, `Visibility`, `Playlist`, `PlaylistItem`, `PlaylistFollow`, `Club`, `ScreeningStatus`, `ClubScreening`, `ClubWatch`, `ClubFollow`, `InfluencerFollow`, `MaterialKind`, `ClubMaterial`, `Post`, `PostVote`, `Question`, `QuestionVote`, `DemoData`, `PersistedState`: типы демо-данных и фиксированное время показа.
- `src/demo_data.rs` — `initial_data()`: начальные демо-данные по `PRODUCT.md`, раздел 7.3, и макетам, включая опубликованные отзывы других авторов из `film-*.html`.
- `src/store.rs` — `DemoStore`, `StorageBackend`, `BrowserStorage`, `Follows`, `CURRENT_USER_ID` (`maria`), `STATE_VERSION`, `STORAGE_KEY` (`anoir.demo.v1`), `initial_state`, `parse_state`, `serialize_state`: хранилище на сигналах Leptos с сохранением в `localStorage` для одного платного пользователя, сброс, производные выборки (`films`, `notes`, `watchlist`, `watched`, `own_playlists`, `collections`, `playlist_items`, `follows`, `new_film_ids`, `new_films`, `post_votes`, `question_votes`, `visible_posts`, `visible_questions`), методы карточки фильма (`note_for_film`, `film_reviews`, `rate_film`, `clear_film_rating`, `is_watched`, `is_in_watchlist`, `toggle_watched`, `remove_from_watchlist`, `toggle_watchlist`, `add_film_to_playlist`), заметок (`own_note`, `save_note`, `update_note`, `set_note_published`, `delete_note`) и плейлистов (`playlist`, `is_own_playlist`, `is_playlist_followed`, `follow_playlist`, `unfollow_playlist`, `mark_playlist_seen`, `create_playlist`, `update_playlist`, `set_playlist_visibility`, `delete_playlist`).
- `src/theme.rs` — `Theme`, `STORAGE_KEY`, `parse_query_theme`, `resolve_theme`, `stored_theme`, `store_theme`, `apply_theme`, `toggle_theme`: тема из `?theme=`, `localStorage` или светлая по умолчанию.
- `styles/app.css` — перенесённые из `design/screens/afisha-screens.css` токены тем, шрифты, оболочка и правила экранов.
- `public/fonts/` — локальные шрифты Oswald, Golos Text и JetBrains Mono (копии из `design/fonts/`).
- `public/demo-posters/` — 9 постеров фильмов, `public/demo-photos/curator.jpg` — фото ведущего (копии из `design/`); `index.html` копирует их в `dist/` через `data-trunk rel="copy-dir"`.
- `tools/check.sh` — `cargo fmt`, `cargo clippy`, `cargo test`, `trunk build --release`.
- `tools/ui-check.mjs` — проверка UI в Playwright Chromium: сборка, статический сервер с SPA-фолбэком, темы, ширины 360/390/430, заголовок `.actionbar__title, .page-head h1`, снимки 390×844 в `docs/screens/`; поведенческие проверки `/demo` (тема, сброс, только платный пользователь), картотеки `/films` (витрины, поиск, подсказки, полный список, живой ввод, переходы, приватные плейлисты), карточки фильма `/films/<id>` (9 маршрутов, «Назад», оценка, «Посмотрел», «Хочу посмотреть», лист плейлиста, отзывы, заглушка постера), заметок `/notes`, `/notes/new`, `/notes/<id>/edit` (группы дат, подгрузка, пустое состояние, выбор фильма, ошибка, черновик, создание/правка, публикация, удаление листом, прямой вход и «Назад», чужая заметка), списков `/watched`, `/watchlist` (порядок, оценки, действия и переходы, «Убрать» с сохранением, пустые состояния, заглушка постера, высота карточек, «Назад»), плейлистов `/playlists`, `/p/<id>` (особые карточки, список и пустое состояние, шапка, порядок фильмов, копирование ссылки, подписка/отписка и счётчик, сброс метки нового фильма, удаление через лист, пустой плейлист, «Плейлист не найден», «Назад» и вкладки; подборки `/p/night-city`, `/p/quiet-endings`: номер, автор, коллаж, замысел, метка новых и её сброс, карточки с заметкой/рекомендацией и раскрытием, отписка/подписка и полка), редактора плейлиста `/playlists/new`, `/playlists/<id>/edit` и `/films?pick=playlist` (пустое состояние, ошибка названия и черновик, выбор фильма через картотеку, обложка и её выбор, `?film=`, подтверждение из листа фильма, предзаполнение, личные оценки, «Убрать», добавление, drag-and-drop порядка, сохранение id/added_at, копирование ссылки, публичность без «Сохранить» и её сохранение, удаление листом с закрытиями, чужой и несуществующий плейлист, «Назад» при прямом входе), полки `/` (порядок семи блоков, карточки и метаданные, метки новых, подписи плейлистов, клуб, ссылки и переходы, лимиты 3/5, пустые блоки, заглушки постеров, сохранность `last_seen_at`).
- `package.json`, `package-lock.json` — devDependency `playwright` 1.57.0.
- `.github/workflows/ci.yml` — CI: Rust с wasm32, Trunk, Node, Chromium, обе проверки (`node tools/ui-check.mjs / /demo /films /films/seven /notes /notes/new /notes/note-sunrise/edit /watched /watchlist /playlists /playlists/new /playlists/vechernee-kino/edit /p/vechernee-kino /p/doroga-domoy /p/night-city /p/quiet-endings`).
- `docs/screens/` — снимки экранов, создаваемые `tools/ui-check.mjs` (`root-*`, `demo-*`, `films-*`, `films-seven-*`, `notes-*`, `notes-new-*`, `notes-note-sunrise-edit-*`, `watched-*`, `watchlist-*`, `playlists-*`, `playlists-new-*`, `playlists-vechernee-kino-edit-*`, `p-*`).

## Правила исполнителя

- Делай только своё issue. Не меняй `PRODUCT.md`, `TECH_SPEC.md`, `BUSINESS.md`, `docs/plans/`, `.machinist/merge-policy.md`, `.github/workflows/` и пайплайн. В `AGENTS.md` меняй только карту репозитория и правила, если задача этого требует.
- Сначала тест, потом код. Каждое изменение поведения получает тест.
- Коммить по ходу работы. Не делай push, pull request и merge: это делают следующие шаги.
- Каждая команда завершается сама. Долгие команды запускай с `timeout 1200` (например, `tools/check.sh` и сборки), остальные — с `timeout 300`. Не запускай серверы и наблюдатели без ограничения времени.
- Записывай `result.md` и `assumptions.md` в каталог `$MACHINIST_DIR`, не в корень репозитория.
- Никогда не говори, что проверка прошла, если ты её не запускал и не видел результата. Если не смог запустить, напиши в `assumptions.md`.
- Снимки и изображения, которые создал или изменил, открывай через `read` и рассматривай. Замеченный дефект вида подтверждай замером.
- После финального `ui-check` проверь `git status --short`: если повторный прогон изменил только PNG в `docs/screens/` на несколько байт, верни их (`git checkout -- docs/screens`), чтобы шум рендера не попал в коммит.
- Не подключай внешние шрифты, картинки и скрипты из интернета. Всё берётся из `design/` или репозитория.
- Секреты, ключи и токены в репозиторий не писать.

## Правила вида для UI-задач

- Эталон — указанные в issue макеты `design/screens/*.html` и `design/screens/afisha-screens.css`. Разметку, классы и правила брать из макетов. Новые стили вводить только при отсутствии подходящего класса.
- Две темы: `theme-light` и `theme-dark`. Обе проверяются.
- Основной экран 390×844. Ширины 360, 390, 430 px: горизонтальной прокрутки нет.
- Зоны нажатия не меньше 44 px. Служебные подписи не меньше 10 px. Основной текст не меньше 15 px, пояснения не меньше 13 px.
- Контраст текста не ниже 4,5:1, знаков не ниже 3:1.
- Нижняя панель не перекрывает последний элемент и поля.
- Данные берутся из хранилища демо, а не копируются в компоненты экрана.
- Обязательные состояния: пусто, ошибка, нет постера, нет прав, фокус, нажатие.

## Проверки

- `tools/check.sh` — `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `trunk build --release`; запускается из корня репозитория и завершается сам.
- `node tools/ui-check.mjs <маршруты>` (например, `node tools/ui-check.mjs /`) — собирает проект, поднимает локальный сервер над `dist/`, проверяет обе темы на ширинах 360, 390 и 430 px в Chromium через Playwright и сохраняет снимки 390×844 в `docs/screens/`.
- Перед первым запуском UI-проверки: `npm ci` и `npx playwright install chromium` (локально Chromium уже в кеше).
- Те же проверки запускает GitHub Actions (`.github/workflows/ci.yml`).
