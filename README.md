# ANOIR — демо-фронтенд кинотрекера с киноклубом

ANOIR — русскоязычный кинотрекер с киноклубом. В репозитории собрано демо-фронтенд на Leptos в клиентском режиме (CSR) и WebAssembly. Бэкенда, платежей и входа в демо нет. Все данные лежат в `localStorage`. В интерфейсе показан только платный пользователь Мария К.

Демо работает как устанавливаемое PWA. Все шрифты, постеры, иконки и скрипты локальные. Внешних запросов в интернет нет.

## Быстрый запуск локально

Нужны:

- Rust с целью `wasm32-unknown-unknown`;
- Trunk 0.22.3;
- Node 22+ для проверок и Playwright.

Запуск для разработки:

```bash
trunk serve
```

Сборка статики в `dist/`:

```bash
trunk build --release
```

Не открывайте `index.html` через `file://`. Для service worker и офлайн-режима нужен HTTP или HTTPS. Локальный адрес `http://localhost` или `http://127.0.0.1` подходит.

Данные демо хранятся в `localStorage` под ключом `anoir.demo.v1`. Черновики показа лежат под ключом `anoir.screening.drafts.v1`. Тема хранится под ключом `anoir.theme`. Сбросить данные можно кнопкой «Сбросить демо-данные» на экране `/demo`. После сброса возвращаются исходные демо-данные.

## Проверки

Полная проверка Rust, линтера, тестов и сборки:

```bash
tools/check.sh
```

Проверка интерфейса в Chromium через Playwright:

```bash
npm ci
npx playwright install chromium
node tools/ui-check.mjs / /feed /demo /films /films/seven /notes /notes/new /notes/note-sunrise/edit /watched /watchlist /playlists /playlists/new /playlists/vechernee-kino/edit /p/vechernee-kino /p/doroga-domoy /p/night-city /p/quiet-endings /u/curator /club/kino-club /club/kino-club/screenings/active /club/kino-club/screenings/seven /profile /settings
```

`node tools/ui-check.mjs` собирает проект, поднимает локальный сервер над `dist/`, проверяет маршруты в обеих темах на ширинах 360, 390 и 430 px, поведение экранов, PWA-манифест, иконки, service worker, установимость и офлайн-режим. Снимки 390×844 сохраняются в `docs/screens/`.

Проверка сборки под базовым путём GitHub Pages `/kino-tracker/`:

```bash
node tools/pages-check.mjs
```

Скрипт сам запускает `tools/build-pages.sh`, эмулирует project site GitHub Pages (сайт доступен только под `/kino-tracker/`, глубокие маршруты получают `404.html` со статусом 404), проверяет все 23 маршрута, клиентские переходы, `href` с базой, шрифты и изображения, ширины 360/390 px, обе темы, манифест, service worker, кэш и офлайн-режим под базой.

## Снимки

В `docs/screens/` лежит итоговый набор снимков 390×844 в светлой и тёмной темах. Имена без префиксов задач.

Базовые маршруты:

- `root-mobile.png`, `root-dark-mobile.png` — `/`;
- `feed-mobile.png`, `feed-dark-mobile.png` — `/feed`;
- `demo-mobile.png`, `demo-dark-mobile.png` — `/demo`;
- `films-mobile.png`, `films-dark-mobile.png` — `/films`;
- `films-seven-mobile.png`, `films-seven-dark-mobile.png` — `/films/seven`;
- `notes-mobile.png`, `notes-dark-mobile.png` — `/notes`;
- `notes-new-mobile.png`, `notes-new-dark-mobile.png` — `/notes/new`;
- `notes-note-sunrise-edit-mobile.png`, `notes-note-sunrise-edit-dark-mobile.png` — `/notes/note-sunrise/edit`;
- `watched-mobile.png`, `watched-dark-mobile.png` — `/watched`;
- `watchlist-mobile.png`, `watchlist-dark-mobile.png` — `/watchlist`;
- `playlists-mobile.png`, `playlists-dark-mobile.png` — `/playlists`;
- `playlists-new-mobile.png`, `playlists-new-dark-mobile.png` — `/playlists/new`;
- `playlists-vechernee-kino-edit-mobile.png`, `playlists-vechernee-kino-edit-dark-mobile.png` — `/playlists/vechernee-kino/edit`;
- `p-vechernee-kino-mobile.png`, `p-vechernee-kino-dark-mobile.png` — `/p/vechernee-kino`;
- `p-doroga-domoy-mobile.png`, `p-doroga-domoy-dark-mobile.png` — `/p/doroga-domoy`;
- `p-night-city-mobile.png`, `p-night-city-dark-mobile.png` — `/p/night-city`;
- `p-quiet-endings-mobile.png`, `p-quiet-endings-dark-mobile.png` — `/p/quiet-endings`;
- `u-curator-mobile.png`, `u-curator-dark-mobile.png` — `/u/curator`;
- `club-kino-club-mobile.png`, `club-kino-club-dark-mobile.png` — `/club/kino-club`;
- `club-kino-club-screenings-active-mobile.png`, `club-kino-club-screenings-active-dark-mobile.png` — `/club/kino-club/screenings/active`;
- `club-kino-club-screenings-seven-mobile.png`, `club-kino-club-screenings-seven-dark-mobile.png` — `/club/kino-club/screenings/seven`;
- `profile-mobile.png`, `profile-dark-mobile.png` — `/profile`;
- `settings-mobile.png`, `settings-dark-mobile.png` — `/settings`.

Ключевые состояния:

- `club-kino-club-screenings-active-posts-mobile.png`, `club-kino-club-screenings-active-posts-dark-mobile.png` — вкладка «Обсуждение»;
- `club-kino-club-screenings-active-questions-mobile.png`, `club-kino-club-screenings-active-questions-dark-mobile.png` — вкладка «Вопросы»;
- `club-kino-club-screenings-active-post-form-mobile.png`, `club-kino-club-screenings-active-post-form-dark-mobile.png` — форма нового поста;
- `club-kino-club-screenings-active-question-form-mobile.png`, `club-kino-club-screenings-active-question-form-dark-mobile.png` — форма нового вопроса;
- `profile-support-mobile.png`, `profile-support-dark-mobile.png` — лист поддержки на `/profile`;
- `settings-error-mobile.png`, `settings-error-dark-mobile.png` — ошибки формы настроек.

Пересоздать снимки можно той же командой `node tools/ui-check.mjs` с полным списком маршрутов из раздела «Проверки».

## Сценарий показа

Показ рассчитан на платного пользователя Марию К. Все изменения состояния сразу сохраняются в `localStorage`. Кнопка сброса на `/demo` возвращает исходные демо-данные.

1. `/` — «Моя полка». Покажите блоки заметок, фильмов, подборок, плейлистов и клубов. Отметьте метки новых фильмов и лимиты блоков.
2. `/feed` — «Лента». Переключите режимы «Моё» и «Платформа», затем фильтры «Всё · Клубы · Подборки · Отзывы». Покажите подгрузку карточек.
3. `/films` — «Картотека». Покажите витрины, поиск и полный список. Найдите фильм через поиск.
4. `/films/seven` — карточка фильма «Семь». Поставьте оценку, отметьте «Посмотрел» и «Хочу посмотреть», добавьте фильм в плейлист, покажите отзывы.
5. `/u/curator` — страница ведущего. Покажите профиль, подборки и переключите слежение.
6. `/club/kino-club` — клуб. Покажите активный показ, архив и слежение за клубом.
7. `/club/kino-club/screenings/active` — активный показ. Покажите шапку, кнопку «Добавить к себе», вкладки «От ведущего», «Обсуждение» и «Вопросы». В ленте покажите главный материал, голоса, ответы, сворачивание веток и форму нового поста или вопроса. Откройте архивный показ `/club/kino-club/screenings/seven` и покажите режим только для чтения.
8. `/p/night-city` — подборка. Покажите карточки фильмов, «Показать полностью» у длинного текста и подписку на подборку.
9. `/playlists` — «Мои плейлисты». Откройте редактор `/playlists/vechernee-kino/edit`: измените порядок фильмов, выберите обложку и переключите приватность.
10. `/notes` — заметки. Создайте заметку через `/notes/new`, затем откройте `/notes/note-sunrise/edit`. Покажите правку, публикацию и удаление через лист подтверждения.
11. `/watched` и `/watchlist` — списки просмотренного и желаемого. Покажите оценки, действия и переходы.
12. `/profile` — профиль. Покажите карточку пользователя и подписку, откройте «Поддержку»: в заглушке виден готовый текст обращения с `user_id`.
13. `/settings` — настройки. Покажите загрузку аватара JPG или PNG, поля имени, описания и email, переключатели уведомлений и кнопку «Сохранить». Продемонстрируйте ошибки полей и сохранение после перезагрузки.
14. `/demo` — переключите светлую и тёмную тему. Нажмите «Сбросить демо-данные», чтобы вернуть исходное состояние.

## PWA и офлайн

Демо можно установить из Chrome или Chromium. Установка работает на HTTPS или на `localhost`. Манифест лежит в `public/manifest.json`, иконки — в `public/icons/`, service worker — в `public/sw.js`. После сборки они копируются в корень `dist/`.

После первого открытия service worker кэширует оболочку, шрифты, постеры, фото, иконки, JS, CSS и WASM. Приложение открывается без сети. Прямые заходы на клиентские маршруты, например `/films/seven`, получают закэшированную оболочку.

Чтобы обновить кэш, измените `sw.js` и увеличьте версию в `CACHE_NAME`. Старый кэш удаляется при активации нового service worker.

Ограничения демо: данные хранятся только в этом браузере на этом устройстве. Синхронизации между устройствами нет. Настоящего входа, платежей и сервера нет. После очистки данных сайта или нажатия «Сбросить демо-данные» на `/demo` изменения пропадают.

## Публикация на GitHub Pages

Демо публикуется как project site GitHub Pages:

- адрес: `https://91t4U8efio.github.io/kino-tracker/`;
- базовый путь: `/kino-tracker/`.

Обычная сборка `trunk build --release` и проверки `tools/check.sh` и `tools/ui-check.mjs` по-прежнему рассчитаны на корень `/`. Для Pages собирайте отдельно:

```bash
BASE_PATH=/kino-tracker/ tools/build-pages.sh
```

Результат лежит в `dist-pages/`: `index.html` с `<base href="/kino-tracker/">`, `404.html` (SPA-фолбэк GitHub Pages), `.nojekyll`, `manifest.json`, `sw.js`, иконки, шрифты, постеры, фото и хешированные JS/CSS/WASM. Можно передать базовый путь первым аргументом: `tools/build-pages.sh /kino-tracker/`; `BASE_PATH=/` даёт обычную корневую сборку.

Проверка под базовым путём перед публикацией:

```bash
node tools/pages-check.mjs
```

Публикация ветки `gh-pages` (собирает `dist-pages/` и принудительно отправляет её в `origin gh-pages`):

```bash
tools/publish-pages.sh
```

Безопасный предпросмотр без отправки:

```bash
PAGES_DRY_RUN=1 tools/publish-pages.sh
```

После первой публикации включите GitHub Pages в настройках репозитория: источник — ветка `gh-pages`, папка `/` (корень). У публичного репозитория на GitHub Free Pages работает; пока репозиторий публичный, владелец включает защиту ветки `main` с обязательным CI. После показа репозиторий снова становится приватным, и Pages и защита ветки на Free отключаются. Скрипт не использует секреты и не пишет токены: доступ к `origin` нужен уже настроенный в git.

Локальная проверка под базой: `node tools/pages-check.mjs` поднимает локальный сервер, эмулирующий `/kino-tracker/`, и проверяет маршруты, переходы, ассеты, PWA и офлайн. Ограничения те же, что и у демо: данные хранятся только в `localStorage` этого браузера, бэкенда и синхронизации между устройствами нет.
