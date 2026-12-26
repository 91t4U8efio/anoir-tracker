#!/usr/bin/env node
// Проверка сборки ANOIR под базовым путём GitHub Pages (/kino-tracker/):
// эмуляция project site, все маршруты, клиентские переходы, PWA и офлайн.
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import http from 'node:http';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const DIST = path.join(ROOT, 'dist-pages');
const BASE_PATH = '/kino-tracker/';
const BASE_PREFIX = '/kino-tracker';
const HEIGHT = 844;

const MIME = {
  '.html': 'text/html; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.wasm': 'application/wasm',
  '.json': 'application/json; charset=utf-8',
  '.webmanifest': 'application/manifest+json; charset=utf-8',
  '.woff2': 'font/woff2',
  '.woff': 'font/woff',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.jpeg': 'image/jpeg',
  '.webp': 'image/webp',
  '.ico': 'image/x-icon',
  '.txt': 'text/plain; charset=utf-8',
};

const ROUTES = [
  { path: '/', heading: 'Моя полка' },
  { path: '/feed', heading: 'Лента' },
  { path: '/demo', heading: 'Демо' },
  { path: '/films', heading: 'Картотека' },
  { path: '/films/seven', heading: 'Фильм' },
  { path: '/notes', heading: 'Заметки' },
  { path: '/notes/new', heading: 'Новая заметка' },
  { path: '/notes/note-sunrise/edit', heading: 'Заметка' },
  { path: '/watched', heading: 'Просмотренные' },
  { path: '/watchlist', heading: 'Хочу посмотреть' },
  { path: '/playlists', heading: 'Мои плейлисты' },
  { path: '/playlists/new', heading: 'Новый плейлист' },
  { path: '/playlists/vechernee-kino/edit', heading: 'Редактирование плейлиста' },
  { path: '/p/vechernee-kino', heading: 'Плейлист' },
  { path: '/p/doroga-domoy', heading: 'Плейлист' },
  { path: '/p/night-city', heading: 'Подборка' },
  { path: '/p/quiet-endings', heading: 'Подборка' },
  { path: '/u/curator', heading: 'Ануар Тлегенов' },
  { path: '/club/kino-club', heading: 'Киноклуб' },
  { path: '/club/kino-club/screenings/active?tab=posts&post=material-tips', heading: 'Показ' },
  { path: '/club/kino-club/screenings/seven', heading: 'Показ' },
  { path: '/profile', heading: 'Профиль' },
  { path: '/settings', heading: 'Настройки' },
];

const KEY_SCREENS = [
  '/films',
  '/films/seven',
  '/profile',
  '/settings',
  '/club/kino-club/screenings/active',
  '/p/night-city',
];

function buildPages() {
  console.log('• Сборка: tools/build-pages.sh');
  const result = spawnSync('bash', ['tools/build-pages.sh', BASE_PATH], {
    cwd: ROOT,
    stdio: 'inherit',
    env: process.env,
  });
  if (result.error) {
    console.error(`Не удалось запустить сборку: ${result.error.message}`);
    process.exit(1);
  }
  if (result.status !== 0) {
    console.error(`tools/build-pages.sh завершился с кодом ${result.status}`);
    process.exit(1);
  }
  for (const required of ['index.html', '404.html', '.nojekyll', 'manifest.json', 'sw.js', 'icons/icon-192.png']) {
    const full = path.join(DIST, required);
    if (!fs.existsSync(full)) {
      console.error(`В dist-pages нет ${required}`);
      process.exit(1);
    }
  }
  const index = fs.readFileSync(path.join(DIST, 'index.html'), 'utf8');
  if (!index.includes(`<base href="${BASE_PATH}">`)) {
    console.error(`В dist-pages/index.html нет <base href="${BASE_PATH}">`);
    process.exit(1);
  }
}

function startServer() {
  const notFoundHtml = path.join(DIST, '404.html');
  const server = http.createServer((req, res) => {
    try {
      const url = new URL(req.url ?? '/', 'http://127.0.0.1');
      const pathname = decodeURIComponent(url.pathname);
      if (pathname === BASE_PREFIX) {
        res.writeHead(302, { Location: BASE_PATH + (url.search || '') });
        res.end();
        return;
      }
      if (!pathname.startsWith(BASE_PATH)) {
        res.writeHead(404, { 'Content-Type': 'text/plain; charset=utf-8' });
        res.end('Not found');
        return;
      }
      const relative = pathname.slice(BASE_PATH.length);
      const requested = relative === '' ? 'index.html' : relative;
      const filePath = path.resolve(DIST, `.${path.sep}${requested}`);
      if (!filePath.startsWith(DIST + path.sep)) {
        res.writeHead(403, { 'Content-Type': 'text/plain; charset=utf-8' });
        res.end('Forbidden');
        return;
      }
      if (fs.existsSync(filePath) && fs.statSync(filePath).isFile()) {
        const ext = path.extname(filePath).toLowerCase();
        res.writeHead(200, {
          'Content-Type': MIME[ext] ?? 'application/octet-stream',
          'Cache-Control': 'no-store',
        });
        fs.createReadStream(filePath).pipe(res);
        return;
      }
      if (!path.extname(requested)) {
        // GitHub Pages для клиентского маршрута отдаёт 404.html со статусом 404.
        res.writeHead(404, {
          'Content-Type': 'text/html; charset=utf-8',
          'Cache-Control': 'no-store',
        });
        fs.createReadStream(notFoundHtml).pipe(res);
        return;
      }
      res.writeHead(404, { 'Content-Type': 'text/plain; charset=utf-8' });
      res.end('Not found');
    } catch (error) {
      res.writeHead(500, { 'Content-Type': 'text/plain; charset=utf-8' });
      res.end(String(error));
    }
  });
  return new Promise((resolve, reject) => {
    server.once('error', reject);
    server.listen(0, '127.0.0.1', () => {
      const address = server.address();
      resolve({ server, port: address.port });
    });
  });
}

function check(condition, message) {
  if (!condition) throw new Error(message);
}

function attachDiagnostics(page, baseUrl) {
  const consoleErrors = [];
  const pageErrors = [];
  const assetErrors = [];
  const outsideRequests = [];
  const document404 = new Set();

  page.on('console', (msg) => {
    if (msg.type() !== 'error') return;
    const text = msg.text();
    const locationUrl = msg.location()?.url ?? '';
    if (text.includes('status of 404') && document404.has(locationUrl)) return;
    consoleErrors.push(`${text} @ ${locationUrl || page.url()}`);
  });
  page.on('pageerror', (err) => pageErrors.push(err.message));
  page.on('request', (req) => {
    const url = req.url();
    if (!url.startsWith('http://') && !url.startsWith('https://')) return;
    const parsed = new URL(url);
    if (parsed.hostname !== '127.0.0.1' && parsed.hostname !== 'localhost') {
      outsideRequests.push(`внешний запрос: ${url}`);
      return;
    }
    if (!parsed.pathname.startsWith(BASE_PATH)) {
      outsideRequests.push(`запрос вне ${BASE_PATH}: ${parsed.pathname}`);
    }
  });
  page.on('response', (res) => {
    if (res.status() < 400) return;
    const req = res.request();
    const url = res.url();
    if (res.status() === 404 && req.resourceType() === 'document' && new URL(url).pathname.startsWith(BASE_PATH)) {
      document404.add(url);
      return;
    }
    assetErrors.push(`HTTP ${res.status()} для ${url}`);
  });
  return {
    consoleErrors,
    pageErrors,
    assetErrors,
    outsideRequests,
    assertClean(where) {
      if (consoleErrors.length) throw new Error(`${where}: ошибки консоли: ${consoleErrors.join('; ')}`);
      if (pageErrors.length) throw new Error(`${where}: исключения JS: ${pageErrors.join('; ')}`);
      if (assetErrors.length) throw new Error(`${where}: ошибки загрузки ассетов: ${assetErrors.join('; ')}`);
      if (outsideRequests.length) {
        throw new Error(`${where}: запросы вне базового пути: ${outsideRequests.join('; ')}`);
      }
    },
  };
}

async function waitHeading(page, expected) {
  await page.waitForSelector('.actionbar__title, .page-head h1, .profile-head__name', { timeout: 10000 });
  const heading = (await page.locator('.actionbar__title, .page-head h1, .profile-head__name').first().textContent())?.trim();
  check(heading === expected, `заголовок «${heading}», ожидался «${expected}»`);
}

async function assertFonts(page, where) {
  const ok = await page.evaluate(async () => {
    await document.fonts.ready;
    return document.fonts.check('15px "Golos Text"');
  });
  check(ok, `${where}: шрифт Golos Text не загружен`);
}

async function assertImagesLoaded(page, where) {
  await page.waitForFunction(
    () => [...document.querySelectorAll('img')].every((img) => img.complete && img.naturalWidth > 0),
    null,
    { timeout: 10000 },
  ).catch(async () => {
    const broken = await page.evaluate(() =>
      [...document.querySelectorAll('img')]
        .filter((img) => !img.complete || img.naturalWidth === 0)
        .map((img) => img.getAttribute('src') || img.currentSrc),
    );
    throw new Error(`${where}: изображения не загрузились: ${broken.join(', ')}`);
  });
}

async function assertNoHorizontalScroll(page, where) {
  const size = await page.evaluate(() => ({
    scroll: Math.max(document.documentElement.scrollWidth, document.body.scrollWidth),
    inner: window.innerWidth,
  }));
  check(size.scroll <= size.inner + 1, `${where}: горизонтальная прокрутка ${size.scroll} > ${size.inner}`);
}

async function assertInternalHrefs(page, where) {
  const bad = await page.evaluate((base) => {
    const result = [];
    for (const anchor of document.querySelectorAll('a[href]')) {
      const href = anchor.getAttribute('href') || '';
      if (!href.startsWith('/') || href.startsWith('//')) continue;
      if (href !== base.slice(0, -1) && !href.startsWith(base)) result.push(href);
    }
    return result;
  }, BASE_PATH);
  check(bad.length === 0, `${where}: внутренние ссылки без базового пути: ${bad.slice(0, 5).join(', ')}`);
}

async function checkDirectRoutes(browser, baseUrl, violations) {
  const context = await browser.newContext({ viewport: { width: 390, height: HEIGHT } });
  try {
    for (const route of ROUTES) {
      const page = await context.newPage();
      const diagnostics = attachDiagnostics(page, baseUrl);
      const where = `маршрут ${route.path}`;
      try {
        const response = await page.goto(`${baseUrl}${BASE_PATH.slice(0, -1)}${route.path}`, {
          waitUntil: 'networkidle',
          timeout: 30000,
        });
        if (response) {
          check(
            response.status() === 200 || response.status() === 404,
            `${where}: неожиданный HTTP ${response.status()}`,
          );
        }
        await page.waitForSelector('.actionbar__title, .page-head h1, .profile-head__name', { timeout: 10000 });
        await waitHeading(page, route.heading);
        await assertInternalHrefs(page, where);
        await page.evaluate(() => document.fonts.ready);
        diagnostics.assertClean(where);
      } catch (error) {
        violations.push(`[${where}] ${error instanceof Error ? error.message : String(error)}`);
      } finally {
        await page.close();
      }
    }
  } finally {
    await context.close();
  }
}

async function checkFirstScreen(browser, baseUrl, violations) {
  const context = await browser.newContext({ viewport: { width: 390, height: HEIGHT } });
  const page = await context.newPage();
  const diagnostics = attachDiagnostics(page, baseUrl);
  try {
    await page.goto(`${baseUrl}${BASE_PATH}`, { waitUntil: 'networkidle', timeout: 30000 });
    const baseHref = await page.evaluate(() => document.querySelector('base')?.getAttribute('href') ?? null);
    check(baseHref === BASE_PATH, `<base href> не ${BASE_PATH}: ${baseHref}`);
    await waitHeading(page, 'Моя полка');
    await assertFonts(page, 'первый экран');
    await assertImagesLoaded(page, 'первый экран');
    await assertInternalHrefs(page, 'первый экран');

    // CDP: манифест и установимость без ошибок.
    const cdp = await context.newCDPSession(page);
    const appManifest = await cdp.send('Page.getAppManifest');
    check(
      appManifest.url && new URL(appManifest.url).pathname === `${BASE_PREFIX}/manifest.json`,
      `CDP не увидел manifest.json под базой: ${appManifest.url}`,
    );
    check(Array.isArray(appManifest.errors) && appManifest.errors.length === 0, `CDP manifest errors: ${JSON.stringify(appManifest.errors)}`);
    const installability = await cdp.send('Page.getInstallabilityErrors');
    const installabilityErrors = installability.installabilityErrors ?? [];
    check(installabilityErrors.length === 0, `CDP installability errors: ${JSON.stringify(installabilityErrors)}`);

    diagnostics.assertClean('первый экран');
  } catch (error) {
    violations.push(`[первый экран] ${error instanceof Error ? error.message : String(error)}`);
  } finally {
    await context.close();
  }
}

async function checkKeyScreensAndThemes(browser, baseUrl, violations) {
  const context = await browser.newContext({ viewport: { width: 390, height: HEIGHT } });
  try {
    for (const route of KEY_SCREENS) {
      for (const width of [390, 360]) {
        const page = await context.newPage();
        await page.setViewportSize({ width, height: HEIGHT });
        const diagnostics = attachDiagnostics(page, baseUrl);
        const where = `${route} · ${width}px`;
        try {
          await page.goto(`${baseUrl}${BASE_PREFIX}${route}`, { waitUntil: 'networkidle', timeout: 30000 });
          await page.waitForSelector('.actionbar__title, .page-head h1, .profile-head__name', { timeout: 10000 });
          await assertFonts(page, where);
          await assertImagesLoaded(page, where);
          await assertNoHorizontalScroll(page, where);
          diagnostics.assertClean(where);
        } catch (error) {
          violations.push(`[${where}] ${error instanceof Error ? error.message : String(error)}`);
        } finally {
          await page.close();
        }
      }
    }
    for (const route of ['/films', '/profile']) {
      const page = await context.newPage();
      const diagnostics = attachDiagnostics(page, baseUrl);
      const where = `${route} · theme=dark`;
      try {
        await page.goto(`${baseUrl}${BASE_PREFIX}${route}?theme=dark`, { waitUntil: 'networkidle', timeout: 30000 });
        await page.waitForSelector('.actionbar__title, .page-head h1, .profile-head__name', { timeout: 10000 });
        const bodyClass = await page.evaluate(() => document.body.className);
        check(bodyClass.includes('theme-dark'), `тёмная тема не применилась: ${bodyClass}`);
        await assertFonts(page, where);
        await assertNoHorizontalScroll(page, where);
        diagnostics.assertClean(where);
      } catch (error) {
        violations.push(`[${where}] ${error instanceof Error ? error.message : String(error)}`);
      } finally {
        await page.close();
      }
    }
  } finally {
    await context.close();
  }
}

async function checkTransitions(browser, baseUrl, violations) {
  const context = await browser.newContext({ viewport: { width: 390, height: HEIGHT } });
  const page = await context.newPage();
  const diagnostics = attachDiagnostics(page, baseUrl);
  try {
    await page.goto(`${baseUrl}${BASE_PATH}`, { waitUntil: 'networkidle', timeout: 30000 });
    await waitHeading(page, 'Моя полка');

    // Вкладка «Картотека» → карточка фильма → «Назад».
    await page.locator('.tabbar .tab', { hasText: 'Картотека' }).click();
    await page.waitForURL((url) => url.pathname === `${BASE_PREFIX}/films` && url.search === '' && url.hash === '', { timeout: 10000 });
    await waitHeading(page, 'Картотека');
    await page.locator('.film-list__item').first().click();
    await page.waitForURL((url) => url.pathname.startsWith(`${BASE_PREFIX}/films/`) && url.pathname !== `${BASE_PREFIX}/films`, { timeout: 10000 });
    await page.waitForSelector('.film-hero__title', { timeout: 10000 });
    await page.locator('.actionbar .back').click();
    await page.waitForURL((url) => url.pathname === `${BASE_PREFIX}/films`, { timeout: 10000 });
    await waitHeading(page, 'Картотека');
    await assertInternalHrefs(page, 'переходы: картотека');

    // Профиль → Настройки → Назад.
    await page.locator('.topbar .iconbtn[aria-label="Профиль"]').click();
    await page.waitForURL((url) => url.pathname === `${BASE_PREFIX}/profile`, { timeout: 10000 });
    await waitHeading(page, 'Профиль');
    await page.locator('a.list-row', { hasText: 'Настройки' }).click();
    await page.waitForURL((url) => url.pathname === `${BASE_PREFIX}/settings`, { timeout: 10000 });
    await waitHeading(page, 'Настройки');
    await page.locator('.actionbar .back').click();
    await page.waitForURL((url) => url.pathname === `${BASE_PREFIX}/profile`, { timeout: 10000 });
    await waitHeading(page, 'Профиль');

    // Клуб → показ → «Обсудить» с query.
    await page.goto(`${baseUrl}${BASE_PREFIX}/club/kino-club`, { waitUntil: 'networkidle', timeout: 30000 });
    await waitHeading(page, 'Киноклуб');
    await page.locator('.hero-card a.btn--primary').click();
    await page.waitForURL((url) => url.pathname === `${BASE_PREFIX}/club/kino-club/screenings/active`, { timeout: 10000 });
    await waitHeading(page, 'Показ');
    await page.locator('.host-post__actions a', { hasText: 'Обсудить' }).first().click();
    await page.waitForURL(
      (url) => url.pathname === `${BASE_PREFIX}/club/kino-club/screenings/active` && url.searchParams.get('tab') === 'posts',
      { timeout: 10000 },
    );
    const discussionUrl = new URL(page.url());
    check(Boolean(discussionUrl.searchParams.get('post')), `ссылка «Обсудить» потеряла параметр post: ${page.url()}`);
    await page.waitForSelector('.thread-root', { timeout: 10000 });
    await assertInternalHrefs(page, 'переходы: показ');

    // ?q= и ?tab= работают.
    await page.goto(`${baseUrl}${BASE_PREFIX}/films?q=семь`, { waitUntil: 'networkidle', timeout: 30000 });
    await waitHeading(page, 'Картотека');
    check((await page.locator('#catalogue-search').inputValue()) === 'семь', '?q= не попал в поле поиска');
    check((await page.locator('.film-list__item').filter({ hasText: 'Семь' }).count()) >= 1, '?q=семь не нашёл фильм «Семь»');
    await page.goto(`${baseUrl}${BASE_PREFIX}/club/kino-club/screenings/active?tab=posts`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.post-list > .post', { timeout: 10000 });
    check(
      (await page.locator('.tabs__btn[aria-current="page"]').textContent()).trim() === 'Обсуждение',
      '?tab=posts не открыл «Обсуждение»',
    );

    // Показываемая и копируемая ссылка на плейлист учитывает базу.
    await page.goto(`${baseUrl}${BASE_PREFIX}/p/vechernee-kino`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.link-copy__url', { timeout: 10000 });
    check(
      (await page.locator('.link-copy__url').first().textContent()).trim() === `${BASE_PREFIX}/p/vechernee-kino`,
      `ссылка на плейлист без базового пути: ${(await page.locator('.link-copy__url').first().textContent()).trim()}`,
    );
    await page.goto(`${baseUrl}${BASE_PREFIX}/playlists/vechernee-kino/edit`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.link-copy__url', { timeout: 10000 });
    check(
      (await page.locator('.link-copy__url').first().textContent()).trim() === `${BASE_PREFIX}/p/vechernee-kino`,
      `ссылка в редакторе плейлиста без базового пути: ${(await page.locator('.link-copy__url').first().textContent()).trim()}`,
    );

    // Сброс на /demo.
    await page.goto(`${baseUrl}${BASE_PREFIX}/films/seven`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.film-hero__title', { timeout: 10000 });
    await page.getByRole('button', { name: 'Хочу посмотреть' }).click();
    await page.waitForFunction(() => localStorage.getItem('anoir.demo.v1') !== null, null, { timeout: 5000 });
    await page.evaluate(() => {
      const key = 'anoir.demo.v1';
      const state = JSON.parse(localStorage.getItem(key));
      state.data.users.find((user) => user.id === 'maria').display_name = 'Проверка';
      localStorage.setItem(key, JSON.stringify(state));
    });
    await page.goto(`${baseUrl}${BASE_PREFIX}/demo`, { waitUntil: 'networkidle', timeout: 30000 });
    await waitHeading(page, 'Демо');
    await page.getByRole('button', { name: 'Сбросить демо-данные' }).click();
    await page.waitForFunction(() => {
      const raw = localStorage.getItem('anoir.demo.v1');
      if (!raw) return false;
      const state = JSON.parse(raw);
      return state.data.users.some((user) => user.id === 'maria' && user.display_name === 'Мария К.');
    }, null, { timeout: 5000 });

    diagnostics.assertClean('клиентские переходы');
  } catch (error) {
    violations.push(`[клиентские переходы] ${error instanceof Error ? error.message : String(error)}`);
  } finally {
    await context.close();
  }
}

async function checkPwa(browser, baseUrl, port, violations) {
  const context = await browser.newContext({ viewport: { width: 390, height: HEIGHT } });
  const page = await context.newPage();
  const diagnostics = attachDiagnostics(page, baseUrl);
  let offline = false;
  try {
    // Манифест и иконки по HTTP под базой.
    const manifestUrl = `${baseUrl}${BASE_PREFIX}/manifest.json`;
    const manifestResponse = await fetch(manifestUrl);
    check(manifestResponse.status === 200, `manifest.json вернул HTTP ${manifestResponse.status}`);
    const manifest = await manifestResponse.json();
    check(Array.isArray(manifest.icons) && manifest.icons.length >= 3, 'в манифесте нет иконок');
    for (const icon of manifest.icons) {
      const iconUrl = new URL(icon.src, manifestUrl);
      check(iconUrl.pathname.startsWith(`${BASE_PREFIX}/icons/`), `иконка не под базой: ${iconUrl.pathname}`);
      const iconResponse = await fetch(iconUrl);
      check(iconResponse.status === 200, `иконка ${iconUrl.pathname} вернула HTTP ${iconResponse.status}`);
      check((iconResponse.headers.get('content-type') ?? '').startsWith('image/png'), `иконка ${iconUrl.pathname} не image/png`);
    }

    await page.goto(`${baseUrl}${BASE_PATH}`, { waitUntil: 'networkidle', timeout: 30000 });
    await waitHeading(page, 'Моя полка');
    await page.evaluate(async () => {
      await navigator.serviceWorker.ready;
    });
    const registration = await page.evaluate(async () => {
      const reg = await navigator.serviceWorker.ready;
      const worker = reg.active || reg.waiting || reg.installing;
      return {
        active: Boolean(reg.active),
        scope: reg.scope,
        scriptURL: worker ? worker.scriptURL : '',
        controlled: Boolean(navigator.serviceWorker.controller),
      };
    });
    check(registration.active, 'service worker не активен');
    check(registration.scope === `${baseUrl}${BASE_PATH}`, `scope service worker не ${baseUrl}${BASE_PATH}: ${registration.scope}`);
    check(
      registration.scriptURL.endsWith(`${BASE_PATH}sw.js`),
      `scriptURL service worker не оканчивается на ${BASE_PATH}sw.js: ${registration.scriptURL}`,
    );
    if (!registration.controlled) {
      await page.reload({ waitUntil: 'networkidle', timeout: 30000 });
      await waitHeading(page, 'Моя полка');
    }
    check(await page.evaluate(() => Boolean(navigator.serviceWorker.controller)), 'страница не управляется service worker');

    // Кэш service worker.
    const cacheInfo = await page.evaluate(async () => {
      const names = await caches.keys();
      const urls = [];
      for (const name of names) {
        const cache = await caches.open(name);
        for (const request of await cache.keys()) urls.push(request.url);
      }
      return { names, urls };
    });
    check(cacheInfo.names.includes('anoir-demo-v2'), `нет кэша anoir-demo-v2: ${JSON.stringify(cacheInfo.names)}`);
    const cached = new Set(cacheInfo.urls);
    const shellUrl = `${baseUrl}${BASE_PATH}`;
    check(cached.has(shellUrl), `в кэше нет оболочки ${shellUrl}`);
    const hasSuffix = (suffix) => cacheInfo.urls.some((url) => url.endsWith(suffix));
    for (const suffix of [
      `${BASE_PATH}manifest.json`,
      `${BASE_PATH}icons/icon.svg`,
      `${BASE_PATH}icons/icon-192.png`,
      `${BASE_PATH}icons/icon-512.png`,
      `${BASE_PATH}icons/icon-maskable-512.png`,
      `${BASE_PATH}icons/apple-touch-icon.png`,
      `${BASE_PATH}fonts/oswald-latin-700-normal.woff2`,
      `${BASE_PATH}fonts/golos-text-400-cyrillic.woff2`,
      `${BASE_PATH}demo-posters/se7en.jpg`,
      `${BASE_PATH}demo-photos/curator.jpg`,
    ]) {
      check(hasSuffix(suffix), `в кэше нет ${suffix}`);
    }
    check(cacheInfo.urls.some((url) => new RegExp(`^${baseUrl}${BASE_PREFIX}/.*\\.m?js(?:\\?.*)?$`).test(url)), 'в кэше нет JS под базой');
    check(cacheInfo.urls.some((url) => new RegExp(`^${baseUrl}${BASE_PREFIX}/.*\\.css(?:\\?.*)?$`).test(url)), 'в кэше нет CSS под базой');
    check(cacheInfo.urls.some((url) => new RegExp(`^${baseUrl}${BASE_PREFIX}/.*\\.wasm(?:\\?.*)?$`).test(url)), 'в кэше нет WASM под базой');
    check(
      cacheInfo.urls.every((url) => url.startsWith(`${baseUrl}${BASE_PATH}`)),
      `в кэше есть файлы вне базового пути: ${cacheInfo.urls.filter((url) => !url.startsWith(`${baseUrl}${BASE_PATH}`)).join(', ')}`,
    );

    // Офлайн: оболочка и прямой глубокий маршрут.
    await context.setOffline(true);
    offline = true;
    await page.reload({ waitUntil: 'domcontentloaded', timeout: 30000 });
    await waitHeading(page, 'Моя полка');
    const shelf = await page.evaluate(() => ({
      notes: document.querySelectorAll('.note-card').length,
      films: document.querySelectorAll('.film-list__item').length,
    }));
    check(shelf.notes > 0, 'офлайн на полке нет заметок');
    check(shelf.films > 0, 'офлайн на полке нет фильмов');
    await page.goto(`${baseUrl}${BASE_PREFIX}/films/seven`, { waitUntil: 'domcontentloaded', timeout: 30000 });
    await page.waitForSelector('.film-hero__title', { timeout: 10000 });
    check((await page.locator('.film-hero__title').textContent()).trim() === 'Семь', 'офлайн прямой заход на films/seven не открыл «Семь»');
    await assertImagesLoaded(page, 'офлайн films/seven');
    await assertFonts(page, 'офлайн films/seven');
    await assertInternalHrefs(page, 'офлайн films/seven');

    await context.setOffline(false);
    offline = false;
    diagnostics.assertClean('PWA');
  } catch (error) {
    violations.push(`[PWA] ${error instanceof Error ? error.message : String(error)}`);
  } finally {
    if (offline) {
      try {
        await context.setOffline(false);
      } catch {
        // ignore
      }
    }
    await context.close();
  }
}

async function main() {
  buildPages();
  const { server, port } = await startServer();
  const baseUrl = `http://127.0.0.1:${port}`;
  const browser = await chromium.launch({ headless: true });
  const violations = [];

  try {
    await checkFirstScreen(browser, baseUrl, violations);
    await checkDirectRoutes(browser, baseUrl, violations);
    await checkKeyScreensAndThemes(browser, baseUrl, violations);
    await checkTransitions(browser, baseUrl, violations);
    await checkPwa(browser, baseUrl, port, violations);
  } finally {
    await browser.close();
    await new Promise((resolve) => server.close(resolve));
  }

  if (violations.length > 0) {
    console.error(`\nНайдено проблем: ${violations.length}`);
    for (const violation of violations) console.error(`  ✗ ${violation}`);
    process.exit(1);
  }
  console.log(`\n✓ Проверено маршрутов: ${ROUTES.length}`);
  console.log('✓ Проблем: 0');
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
