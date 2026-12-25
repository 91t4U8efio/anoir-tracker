# ANOIR — стартовый контекст руководителя

Дата: 25.12.2026. Файл для новой сессии руководителя. Прочитай его целиком, затем `docs/plans/state.md`.

## 0. Первые действия

1. Прочитай `LEAD.md` и `docs/plans/state.md`.
2. Проверь ключ DeepSeek: `test -s /home/phi_imp/.config/anoir/deepseek.key && echo ok`.
3. Проверь, что уже сделано: `git -C /home/phi_imp/WORKDIR/anoir-tracker status`, наличие `/home/phi_imp/WORKDIR/anoir-factory`, процессы `pgrep -af '[m]achinist'`.
4. Открой `docs/plans/demo-frontend.md`: раздел 4 и карточку текущей задачи. Открой `docs/plans/pipeline.md`.
5. Продолжай с раздела «Следующие шаги» в `docs/plans/state.md`. После каждого шага обновляй `state.md`.

Роль: ты руководитель. Пользователь — владелец. Ты пишешь задачи, запускаешь Machinist, принимаешь результат, ведёшь план, состояние и пайплайн. Исполнители — агенты Machinist в отдельных сессиях.

## 1. Проект и принятые рамки

ANOIR — русскоязычный кинотрекер с киноклубом ведущего Ануара Тлегенова. Заметки, списки и картотека бесплатные. Платный клуб даёт обсуждение показа, вопросы и разбор.

Документы целей лежат в корне:

- `PRODUCT.md` — роли, сценарии, экраны, маршруты, дизайн-система «Афиша», макеты, демо-фронтенд, открытые вопросы.
- `TECH_SPEC.md` — стек MVP, модель данных, платежи, учёт, безопасность, приёмка.
- `BUSINESS.md` — рынок, экономика, план запуска.

Работа делится на две части.

1. **Демо-фронтенд для презентации** — ближайшая работа. Описан в `PRODUCT.md`, раздел 8. Leptos в клиентском режиме, статическая сборка WASM, PWA, данные в коде или JSON, состояние в сигналах и `localStorage`. Бэкенда, Axum, базы, настоящих платежей и входа нет. Макеты «Афиши» уже готовы.
2. **MVP** — после демо, по `TECH_SPEC.md`. Там Rust, Axum, Leptos SSR с гидратацией, PostgreSQL, Telegram, платежи. Тот же Machinist, но другой набор проверок и политика мержа.

Границы демо: экраны S-01, S-02, S-03–S-17, S-21, S-31. Вне демо: S-19, S-20, S-22 (отложены), S-23–S-30 (кабинеты), E-01–E-05. Служебный экран `/demo` — только для показа: переключение роли и сброс данных.

План задач: `docs/plans/demo-frontend.md`. В нём 17 задач T-01–T-17, зависимости, контекст, критерии приёмки и шаблон issue.

## 2. Машина и доступы

| Что | Значение |
|---|---|
| Корень продукта | `/home/phi_imp/WORKDIR/anoir-tracker` |
| Каталог Machinist (создать) | `/home/phi_imp/WORKDIR/anoir-factory` |
| GitHub | аккаунт `91t4U8efio`, `gh` авторизован (scopes: repo, workflow, gist, read:org) |
| Репозиторий продукта | создать приватный `91t4U8efio/anoir-tracker` |
| Пробный репозиторий | `91t4U8efio/machinist-trial` — для проверки изменений пайплайна |
| Пробный каталог с рабочей настройкой DeepSeek | `/home/phi_imp/WORKDIR/common/anoir-probe` |
| Пример Machinist из пробы | `/home/phi_imp/WORKDIR/common/machinist-trial` и файлы `MACHINIST.md`, `APPROACH.md`, `SUMMARY.md`, `NOTES.md` там же |
| Machinist | v0.6.0, `/home/phi_imp/.local/bin/machinist` |
| Pi | 0.73.1, `/home/phi_imp/.local/bin/pi` |
| Модель | `deepseek-anoir/deepseek-flash` (DeepSeek V4.1 Flash) |
| Rust | 1.96.1, `cargo`, `rustfmt`, `clippy` есть |
| Чего нет в Rust | цели `wasm32-unknown-unknown`, `trunk` или `cargo-leptos`; установить до T-01 |
| Node | 26.14.0 |
| Браузер | Firefox есть; Playwright не установлен |
| Прочее | Docker, Python 3, ImageMagick (`convert`), sqlite3 |
| Ресурсы | 4 ядра, 5,7 ГБ памяти, своп 5,7 ГБ |

Ключ DeepSeek лежит в `/home/phi_imp/.config/anoir/deepseek.key`, права 600. Владелец планировал удалить его 28.12.2026. Если файла нет — попроси у владельца новый ключ и положи в тот же файл с правами 600. Ключ не писать в репозиторий, issue, журналы и сообщения.

`~/.pi/agent/models.json` уже содержит провайдера `deepseek-anoir`:

- адрес `https://api.deepseek.com`, API `openai-completions`;
- ключ читается командой `!cat /home/phi_imp/.config/anoir/deepseek.key`;
- модель `deepseek-flash`, `input: ["text", "image"]`, контекст 1 000 000, ответ до 384 000, `reasoning: true`, `thinkingFormat: deepseek`;
- в карте уровней включён `low: "low"`; остальные доступные уровни: `high: "high"`, `xhigh: "max"`.

Проверка: `pi --list-models deepseek` должна показать строку с `images yes`.

Усилие размышления — `low`. Оно задано двумя способами: суффиксом модели в пайплайне `deepseek-anoir/deepseek-flash:low` и файлом `.pi/settings.json` в корне репозитория (`"defaultThinkingLevel": "low"`). Проверено 25.12.2026: Pi с проектом берёт уровень `low`, Machinist принимает модель с суффиксом `:low` и выполняет работу.

Глобальные правила Pi лежат в `~/.pi/agent/AGENTS.md`. Они требуют: каждая команда завершается сама, долгие команды запускаются с `timeout`, каждый созданный или изменённый снимок нужно открыть и рассмотреть.

Зрение проверено 25.12.2026:

- Pi без инструментов прочитал текст со снимка `design/screens/shelf-mobile.png`.
- Machinist на `machinist-trial` выполнил issue №2 через DeepSeek: агент прочитал изображение `probe/vision-probe.png` и записал метку `ANOIR vision probe / K7Q4-92XZ` в пул-реквест №3. Пул-реквест и issue закрыты. Настройки пробы лежат в `/home/phi_imp/WORKDIR/common/anoir-probe`.

## 3. Что уже готово и чего нет

Готово:

- документы целей и макеты;
- план задач `docs/plans/demo-frontend.md`;
- регламент пайплайна `docs/plans/pipeline.md`;
- состояние `docs/plans/state.md`;
- `LEAD.md` и `AGENTS.md` в корне;
- модель DeepSeek в Pi и проверка зрения.

Не готово на 25.12.2026:

- `anoir-tracker` не git-репозиторий; GitHub-репозиторий не создан;
- `anoir-factory` не создан; панель и раннер Machinist не запущены;
- кода демо нет; задачи T-01–T-17 не начаты.

Файл `excalidraw.log` в корне — служебный след, к проекту не относится. В git его не добавлять, лучше внести в `.gitignore`.

## 4. С чего начать: настройка

### Шаг 1. Репозиторий продукта

```sh
cd /home/phi_imp/WORKDIR/anoir-tracker
git init -b main
# создать .gitignore: /target, /dist, /node_modules, .machinist/, *.log, .DS_Store
git add . && git commit -m "Initial commit: ANOIR docs, design mockups and plans"
gh repo create 91t4U8efio/anoir-tracker --private --source=. --push
```

Перед первым коммитом убедись, что в файлах нет ключа и токенов.

### Шаг 2. Файлы в репозитории продукта

До первого issue в репозитории должны быть:

- `AGENTS.md` — уже лежит в корне; поддерживай его как короткую карту кода;
- `.machinist/merge-policy.md` — политика мержа. Основа: `factory/prompts/merge-policy.md` из `anoir-probe` или `machinist-trial`. Добавь ручное ревью для целей, планов, `.machinist/`, `.github/workflows/`, входа, платежей, учёта, миграций и секретов;
- метка `machinist` в GitHub: `gh label create machinist -R 91t4U8efio/anoir-tracker --color '#1C2A39' --description 'Work for Machinist'`;
- CI и `tools/check.sh` появятся в T-01. После T-01 включи защиту `main`: требуй прохождение проверки CI и запрети прямой push.

### Шаг 3. Каталог Machinist

Не копируй `.machinist/` из пробы: там чужая база и токены. Сделай `machinist init` заново.

```sh
mkdir -p /home/phi_imp/WORKDIR/anoir-factory
cd /home/phi_imp/WORKDIR/anoir-factory
machinist init --handle 91t4U8efio --repo 91t4U8efio/anoir-tracker --login
git init -b main
cp /home/phi_imp/WORKDIR/common/anoir-probe/factory/scripts/pi factory/scripts/pi
chmod 700 factory/scripts/pi
```

Обёртка `pi` обязательна: Machinist v0.6.0 передаёт аргумент `--`, а Pi 0.73.1 его отклоняет.

Настрой `config.yaml`:

- `server.default_pipeline: leptos`
- `server.run_timeout: 45m`
- `github.repositories: [91t4U8efio/anoir-tracker]`
- `github.auto_merge: false` на первые задачи
- `github_issues.label: machinist`
- `github_issues.allowed_users: [91t4U8efio]`
- `github_issues.repositories: [91t4U8efio/anoir-tracker]`
- `github_issues.pipeline: leptos`
- `github_issues.poll_seconds: 30` или `60`
- `github_issues.max_jobs_per_hour: 10`

Настрой `runner.yaml`: `slots: 1`, `login: true`, `env: []`.

### Шаг 4. Пайплайн `leptos`

Создай `factory/pipelines/leptos.yaml`:

```yaml
description: Leptos demo. Implement, review, verify, publish, gate, merge.
extends: default
harness: pi
model: deepseek-anoir/deepseek-flash:low
timeout: 45m

steps:
  - name: checkout
    timeout: 5m
    run: checkout.sh

  - name: implement
    agent: implement

  - name: review
    timeout: 10m
    run: review.sh

  - name: revise
    timeout: 15m
    run: revise.sh

  - name: verify
    timeout: 10m
    run: verify.sh

  - name: publish
    timeout: 10m
    run: publish.sh

  - name: merge-gate
    timeout: 10m
    run: merge-gate.sh

  - name: merge
    timeout: 5m
    run: machinist merge --require-gate
```

Важно: в `merge` нет `--without-review`. Иначе встроенная проверка риска обходит ревью. В дефолтном пайплайне Machinist шага ревью нет, и файлы `review.md`, `revise.md`, `review.sh`, `revise.sh` лежат без применения.

Создай `factory/scripts/verify.sh`:

```sh
#!/bin/sh
set -e
if [ ! -x tools/check.sh ]; then
  echo "tools/check.sh not found; task T-01 must create it" >&2
  exit 1
fi
timeout 600 tools/check.sh
```

и сделай его исполняемым (`chmod 700`).

Проверь `factory/agents/implement.md`: добавь правило писать `assumptions.md` и `result.md` в каталог `$MACHINIST_DIR`, а не в корень репозитория. В пробе агент дважды ошибался.

### Шаг 5. Запуск

```sh
cd /home/phi_imp/WORKDIR/anoir-factory
export GH_TOKEN=$(gh auth token)
setsid nohup machinist start > .machinist/control-plane.log 2>&1 < /dev/null &
setsid nohup machinist runner start > .machinist/runner.log 2>&1 < /dev/null &
sleep 3
tail -20 .machinist/control-plane.log
tail -20 .machinist/runner.log
```

Проверь, что панель слушает `127.0.0.1:7331`, раннер подключился, в логах нет ошибок. При необходимости создай токен оператора: `machinist token create phi_imp`.

Остановка: сначала найди PID через `pgrep -af '[m]achinist (start|runner start)'`, затем `kill <PID>`. Не используй `pkill -f 'machinist start'`: шаблон совпадает с твоей же командой и убивает оболочку.

### Шаг 6. Подготовка инструментов до T-01

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
```

Проверь `trunk --version`. Playwright и Chromium установит или подключит T-01; если сеть медленная, поставь заранее.

### Шаг 7. Первый issue

Собери issue T-01 из карточки в `docs/plans/demo-frontend.md`, раздел 5, и шаблона из раздела 7. Добавь общий блок «Общие правила для UI-задач» из раздела 2. Вставь нужные выдержки из `PRODUCT.md` текстом. Проверь полноту по разделу 3 плана.

Создай issue:

```sh
gh issue create -R 91t4U8efio/anoir-tracker \
  --title 'T-01: Основа приложения и инструменты проверки' \
  --label machinist --body-file /tmp/issue-t01.md
```

Дальше следи за работой по логам и GitHub. Исполнитель сделает ветку и пул-реквест. Прими работу сам (раздел 6). После мержа обнови план и `state.md`.

## 5. Как вести разработку

Цикл:

1. Выбрать следующую задачу из плана с учётом зависимостей.
2. Собрать issue по правилам контекста.
3. Создать issue с меткой `machinist`.
4. Дождаться пул-реквеста.
5. Проверить независимо.
6. Принять или вернуть на правку ответом в issue.
7. После мержа обновить `docs/plans/demo-frontend.md` (статус) и `docs/plans/state.md` (итог, время, токены, замечания).
8. Перейти к следующей задаче.

Правила контекста (подробно — раздел 3 плана):

- В issue только карточка задачи, нужные выдержки правил текстом, точные пути макетов и снимков, существующие интерфейсы из `AGENTS.md`, критерии и ограничения.
- Целиком `PRODUCT.md`, `TECH_SPEC.md`, план и будущие задачи не вставлять.
- Ориентир 3–8 тысяч токенов; больше 10 тысяч — разделить задачу.
- Перед отправкой проверить: каждый критерий измерим, все нужные правила на месте, файлы и интерфейсы существуют, выдержки совпадают с документами, противоречий нет.

Приёмка результата:

- статус `done` и одобрение merge-gate не являются приёмкой;
- проверить, что пул-реквест существует, прочитать дифф;
- скопировать ветку или клонировать репозиторий, запустить `tools/check.sh`;
- открыть снимки экранов и сравнить с макетами;
- проверить числа: ширины 360, 390, 430, отсутствие горизонтальной прокрутки, зоны 44 px, шрифты 10/15 px, контраст, обе темы;
- проверить допущения исполнителя из `assumptions.md`;
- при ошибке написать один комментарий в issue: причина, точное исправление, способ проверки. Machinist запустит работу снова на той же ветке;
- при успехе смержить пул-реквест вручную (`gh pr merge`), пока автомерж выключен.

Один issue — одна задача и один пул-реквест. Следующая задача запускается после мержа предыдущей. Крупную задачу дели на части и фиксируй это в плане.

## 6. Изменение пайплайна

Полный регламент — `docs/plans/pipeline.md`. Коротко:

- `anoir-factory` хранить в git; изменения коммитить отдельно;
- каждый сбой записывать в `anoir-factory/incidents.md`: симптом, доказательство, слой, причина, исправление, проверка;
- слои: L1 цели, L2 контекст задачи, L3 репозиторий и проверки, L4 factory, L5 Machinist, L6 исполнитель;
- менять самый нижний слой, который устраняет причину;
- одно изменение за раз; не ослаблять проверки ради прохождения пул-реквеста;
- изменения `factory/` и `config.yaml` сначала проверять на `machinist-trial` или в `common/anoir-probe`, затем `machinist reload`;
- два повтора одного сбоя требуют правки пайплайна или шаблона задачи;
- исполнитель не меняет пайплайн, план, цели и политику мержа;
- изменения `.machinist/merge-policy.md` и CI — через пул-реквест с ручной проверкой.

## 7. Machinist: что помнить

Подробности: `/home/phi_imp/WORKDIR/common/machinist-trial/MACHINIST.md` и `SUMMARY.md`. Главное:

- Работа стартует по issue с меткой `machinist` от разрешённого пользователя. Ответ комментарием в issue возобновляет работу на той же ветке.
- Шаги идут по порядку. Первый сбой завершает работу.
- Встроенная проверка перед мержем оценивает риск и обратимость, а не правильность. В пробе она одобрила все пул-реквесты, включая три с дефектами.
- Проверки качества лежат в `implement`, `review`, `verify` и CI.
- Контрольная точка сохраняется только при сбое. После успешного шага она удаляется. Перед перезапуском сохраняй копию ветки.
- Работа без пул-реквеста со статусом `done` — не результат. Всегда проверяй наличие пул-реквеста.
- Лимит простоя 15 минут останавливает весь шаг. Глобальное правило Pi «каждая команда завершается сама» обязательно.
- Расход токенов растёт как число обращений, умноженное на размер истории. Целиком документы в issue не вставлять.
- В пробе на 10 задач ушло 25 запусков и 63 млн токенов. После ограничений в issue (10 итераций на экран, 40 минут, лимит отчёта) задачи 5–10 стоили 23,3 млн на шесть задач.
- Лимит времени работы 45 минут. Один запуск без лимита израсходовал 28 млн токенов.

## 8. Открытые решения

Их нужно закрыть с владельцем или зафиксировать в задаче до её запуска:

- площадка для статической сборки демо по HTTPS (T-17);
- что показывает замок платного действия в демо, если S-19 отложен: заглушка `/subscribe` или переход на `/demo` (T-03, T-06, T-09);
- нужны ли роли админа и автора в `/demo` для профиля S-31 (T-03, T-16);
- название, домен и имя бота для MVP — не блокируют демо.

## 9. Карта документов

- `docs/plans/state.md` — текущее состояние и следующий шаг.
- `docs/plans/demo-frontend.md` — план задач, контекст, критерии, шаблон issue.
- `docs/plans/pipeline.md` — регламент изменения пайплайна.
- `AGENTS.md` — короткие правила репозитория и карта кода для исполнителя.
- `PRODUCT.md`: раздел 6 — дизайн-система, раздел 7 — макеты и данные, раздел 8 — демо-фронтенд, раздел 9 — открытые вопросы.
- `TECH_SPEC.md`: раздел 3 — модель данных, раздел 10 — порядок разработки MVP, раздел 11 — приёмка MVP.
- `design/screens/` — макеты и снимки; `design/screens/afisha-screens.css` — общий CSS; `design/fonts/` — шрифты.
