#!/usr/bin/env node
// Проверка интерфейса ANOIR в Playwright Chromium: сборка, статический сервер,
// ширины 360/390/430, обе темы, доступность и снимки 390×844.
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import http from 'node:http';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const DIST = path.join(ROOT, 'dist');
const SCREENS_DIR = path.join(ROOT, 'docs', 'screens');
const WIDTHS = [360, 390, 430];
const HEIGHT = 844;
const THEMES = ['light', 'dark'];

const routes = process.argv.slice(2);
if (routes.length === 0) routes.push('/');

const MIME = {
  '.html': 'text/html; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.wasm': 'application/wasm',
  '.json': 'application/json; charset=utf-8',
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

function build() {
  console.log('• Сборка: trunk build --release');
  const result = spawnSync('trunk', ['build', '--release'], {
    cwd: ROOT,
    stdio: 'inherit',
    env: process.env,
  });
  if (result.error) {
    console.error(`Не удалось запустить trunk: ${result.error.message}`);
    process.exit(1);
  }
  if (result.status !== 0) {
    console.error(`trunk build завершился с кодом ${result.status}`);
    process.exit(1);
  }
}

function startServer() {
  const server = http.createServer((req, res) => {
    try {
      const url = new URL(req.url ?? '/', 'http://127.0.0.1');
      const pathname = decodeURIComponent(url.pathname);
      let filePath = path.resolve(DIST, `.${pathname}`);
      if (!filePath.startsWith(DIST + path.sep) && filePath !== DIST) {
        res.writeHead(403);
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
      if (path.extname(pathname)) {
        res.writeHead(404, { 'Content-Type': 'text/plain; charset=utf-8' });
        res.end('Not found');
        return;
      }
      // Клиентский маршрут: возвращаем index.html.
      const index = path.join(DIST, 'index.html');
      res.writeHead(200, {
        'Content-Type': 'text/html; charset=utf-8',
        'Cache-Control': 'no-store',
      });
      fs.createReadStream(index).pipe(res);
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

function withTheme(route, theme) {
  const hashIndex = route.indexOf('#');
  const hash = hashIndex >= 0 ? route.slice(hashIndex) : '';
  const base = hashIndex >= 0 ? route.slice(0, hashIndex) : route;
  const sep = base.includes('?') ? '&' : '?';
  return `${base}${sep}theme=${theme}${hash}`;
}

function screenshotName(route, theme) {
  const pathOnly = route.split(/[?#]/)[0];
  const slug =
    pathOnly
      .replace(/^\/+|\/+$/g, '')
      .replace(/[^a-zA-Z0-9а-яА-Я_-]+/g, '-') || 'root';
  return `${slug}${theme === 'dark' ? '-dark' : ''}-mobile.png`;
}

function isLocalHost(hostname) {
  return (
    hostname === '127.0.0.1' ||
    hostname === 'localhost' ||
    hostname === '::1' ||
    hostname === '[::1]'
  );
}

async function auditPage(page) {
  return page.evaluate(() => {
    const violations = [];
    const visible = (el) => {
      const style = getComputedStyle(el);
      if (style.display === 'none' || style.visibility === 'hidden') return false;
      if (parseFloat(style.opacity || '1') === 0) return false;
      const rect = el.getBoundingClientRect();
      return rect.width > 0 && rect.height > 0;
    };

    // Горизонтальная прокрутка.
    const doc = document.documentElement;
    const maxScroll = Math.max(doc.scrollWidth, document.body.scrollWidth);
    if (maxScroll > window.innerWidth + 1) {
      violations.push(
        `горизонтальная прокрутка: scrollWidth=${maxScroll}, ширина=${window.innerWidth}`,
      );
    }

    // Зоны нажатия (с учётом расширения псевдоэлементами).
    const tapTargets = document.querySelectorAll(
      'a[href], button, [role="button"], input, select, textarea, summary',
    );
    for (const el of tapTargets) {
      if (!visible(el)) continue;
      const rect = el.getBoundingClientRect();
      let left = rect.left;
      let top = rect.top;
      let right = rect.right;
      let bottom = rect.bottom;
      for (const pseudo of ['::before', '::after']) {
        const cs = getComputedStyle(el, pseudo);
        if (!cs.content || cs.content === 'none' || cs.position !== 'absolute') continue;
        const t = parseFloat(cs.top);
        const r = parseFloat(cs.right);
        const b = parseFloat(cs.bottom);
        const l = parseFloat(cs.left);
        if (Number.isFinite(t) && t < 0) top = Math.min(top, rect.top + t);
        if (Number.isFinite(b) && b < 0) bottom = Math.max(bottom, rect.bottom - b);
        if (Number.isFinite(l) && l < 0) left = Math.min(left, rect.left + l);
        if (Number.isFinite(r) && r < 0) right = Math.max(right, rect.right - r);
      }
      const width = right - left;
      const height = bottom - top;
      if (width < 43.5 || height < 43.5) {
        const label =
          (el.getAttribute('aria-label') || el.textContent || el.tagName)
            .replace(/\s+/g, ' ')
            .trim()
            .slice(0, 40);
        violations.push(
          `зона нажатия меньше 44 px: <${el.tagName.toLowerCase()}> «${label}» ${width.toFixed(1)}×${height.toFixed(1)}`,
        );
      }
    }

    // Минимальный размер шрифта видимого текста.
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    const checked = new Set();
    let node;
    while ((node = walker.nextNode())) {
      const text = (node.textContent || '').trim();
      if (!text) continue;
      const el = node.parentElement;
      if (!el || checked.has(el) || !visible(el)) continue;
      checked.add(el);
      const style = getComputedStyle(el);
      const size = parseFloat(style.fontSize);
      const family = style.fontFamily || '';
      const cls =
        typeof el.className === 'string'
          ? el.className
          : el.getAttribute('class') || '';
      if (size < 9.95) {
        violations.push(
          `шрифт меньше 10 px: <${el.tagName.toLowerCase()} class="${cls}"> «${text.slice(0, 30)}» ${size}px`,
        );
      } else if (
        size < 12.95 &&
        family.includes('Golos') &&
        !el.closest('.tab') &&
        !/(meta|eyebrow|badge|hint|label|count|note|date|role|waiting__text)/i.test(cls)
      ) {
        violations.push(
          `пояснение меньше 13 px: <${el.tagName.toLowerCase()} class="${cls}"> «${text.slice(0, 30)}» ${size}px`,
        );
      }
    }

    // Основной текст на странице не должен быть меньше 15 px.
    const bodySize = parseFloat(getComputedStyle(document.body).fontSize);
    if (bodySize < 14.95) {
      violations.push(`основной текст body меньше 15 px: ${bodySize}px`);
    }

    // Последний элемент не должен быть перекрыт нижней панелью.
    const tabbar = document.querySelector('.tabbar');
    const main = document.querySelector('main');
    if (tabbar && main) {
      const page = document.querySelector('.phone') || document.body;
      const last = main.lastElementChild || main;
      if (last) {
        // Проверяем в конце прокрутки: контент можно поднять выше панели.
        window.scrollTo(0, document.documentElement.scrollHeight);
        const lastRect = last.getBoundingClientRect();
        const barRect = tabbar.getBoundingClientRect();
        if (lastRect.bottom > barRect.top + 1) {
          violations.push(
            `нижняя панель перекрывает последний элемент: низ=${lastRect.bottom.toFixed(1)}, верх панели=${barRect.top.toFixed(1)}`,
          );
        }
        window.scrollTo(0, 0);
      }
      if (page === document.body) {
        // Ничего: у страницы всегда есть .phone.
      }
    }

    return violations;
  });
}


function check(condition, message) {
  if (!condition) throw new Error(message);
}

async function runBehavior(browser, baseUrl, allViolations, name, body) {
  const context = await browser.newContext({ viewport: { width: 390, height: HEIGHT } });
  const page = await context.newPage();
  try {
    await body(page);
  } catch (error) {
    allViolations.push(
      `[поведение ${name}] ${error instanceof Error ? error.message : String(error)}`,
    );
  } finally {
    await context.close();
  }
}

async function pwaChecks(browser, baseUrl, allViolations) {
  const distFiles = [
    'manifest.json',
    'sw.js',
    'icons/icon.svg',
    'icons/icon-192.png',
    'icons/icon-512.png',
    'icons/icon-maskable-512.png',
    'icons/apple-touch-icon.png',
  ];
  try {
    for (const file of distFiles) {
      const full = path.join(DIST, file);
      check(fs.existsSync(full) && fs.statSync(full).size > 0, `в dist/ нет ${file}`);
    }
  } catch (error) {
    allViolations.push(`[PWA] ${error instanceof Error ? error.message : String(error)}`);
    return;
  }

  const context = await browser.newContext({ viewport: { width: 390, height: HEIGHT } });
  const page = await context.newPage();
  const consoleErrors = [];
  page.on('console', (msg) => {
    if (msg.type() === 'error') consoleErrors.push(msg.text());
  });
  page.on('pageerror', (err) => consoleErrors.push(err.message));
  let offline = false;

  try {
    await page.goto(`${baseUrl}/`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.page-head h1', { timeout: 10000 });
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
    check(registration.active, 'service worker не активен после navigator.serviceWorker.ready');
    check(registration.scope === `${baseUrl}/`, `scope service worker не корень: ${registration.scope}`);
    check(registration.scriptURL.endsWith('/sw.js'), `scriptURL service worker не оканчивается на /sw.js: ${registration.scriptURL}`);
    if (!registration.controlled) {
      await page.reload({ waitUntil: 'networkidle', timeout: 30000 });
      await page.waitForSelector('.page-head h1', { timeout: 10000 });
    }
    check(await page.evaluate(() => Boolean(navigator.serviceWorker.controller)), 'страница не управляется service worker');

    // Манифест, иконки и мета-теги.
    const manifestInfo = await page.evaluate(async () => {
      const link = document.querySelector('link[rel="manifest"]');
      const base = document.querySelector('base');
      const themeColor = document.querySelector('meta[name="theme-color"]')?.getAttribute('content') ?? '';
      const appleLink = document.querySelector('link[rel="apple-touch-icon"]');
      const result = {
        hasManifest: Boolean(link),
        baseHref: base ? base.getAttribute('href') : null,
        themeColor,
        appleHref: appleLink ? appleLink.href : null,
        manifestUrl: link ? link.href : null,
        manifest: null,
        manifestStatus: 0,
        icons: [],
        apple: null,
      };
      if (!link) return result;
      try {
        result.manifestUrl = new URL(link.getAttribute('href'), document.baseURI).href;
      } catch (error) {
        return result;
      }
      const response = await fetch(result.manifestUrl);
      result.manifestStatus = response.status;
      try {
        result.manifest = await response.json();
      } catch (error) {
        result.manifest = null;
      }
      if (result.manifest && Array.isArray(result.manifest.icons)) {
        for (const icon of result.manifest.icons) {
          const iconUrl = new URL(icon.src, result.manifestUrl).href;
          const iconResponse = await fetch(iconUrl);
          const buffer = await iconResponse.arrayBuffer();
          const bytes = new Uint8Array(buffer);
          const signature = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]
            .every((value, index) => bytes[index] === value);
          let width = 0;
          let height = 0;
          if (signature && bytes.length >= 24) {
            const view = new DataView(buffer);
            width = view.getUint32(16);
            height = view.getUint32(20);
          }
          result.icons.push({
            src: icon.src,
            sizes: icon.sizes,
            type: icon.type,
            purpose: icon.purpose,
            url: iconUrl,
            status: iconResponse.status,
            contentType: iconResponse.headers.get('content-type') ?? '',
            signature,
            width,
            height,
          });
        }
      }
      if (result.appleHref) {
        const appleResponse = await fetch(result.appleHref);
        const buffer = await appleResponse.arrayBuffer();
        const bytes = new Uint8Array(buffer);
        const signature = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]
          .every((value, index) => bytes[index] === value);
        let width = 0;
        let height = 0;
        if (signature && bytes.length >= 24) {
          const view = new DataView(buffer);
          width = view.getUint32(16);
          height = view.getUint32(20);
        }
        result.apple = {
          status: appleResponse.status,
          contentType: appleResponse.headers.get('content-type') ?? '',
          signature,
          width,
          height,
        };
      }
      return result;
    });

    check(manifestInfo.hasManifest, 'нет <link rel="manifest">');
    check(manifestInfo.baseHref === '/', `<base href> не "/": ${manifestInfo.baseHref}`);
    check(manifestInfo.themeColor === '#2A4860', `meta theme-color не #2A4860: ${manifestInfo.themeColor}`);
    check(manifestInfo.manifestStatus === 200, `манифест вернул HTTP ${manifestInfo.manifestStatus}`);
    const manifest = manifestInfo.manifest;
    check(manifest && typeof manifest === 'object', 'манифест не валидный JSON');
    check(manifest.name === 'ANOIR — Киноклуб', `неверное name манифеста: ${manifest.name}`);
    check(manifest.short_name === 'ANOIR', `неверное short_name: ${manifest.short_name}`);
    check(typeof manifest.description === 'string' && manifest.description.length > 0, 'нет description манифеста');
    check(manifest.lang === 'ru' && manifest.dir === 'ltr', 'неверные lang/dir манифеста');
    check(manifest.start_url === '.' || manifest.start_url === './', `start_url не относительный: ${manifest.start_url}`);
    check(manifest.scope === '.' || manifest.scope === './', `scope не относительный: ${manifest.scope}`);
    check(manifest.display === 'standalone', `display не standalone: ${manifest.display}`);
    check(manifest.orientation === 'portrait', `orientation не portrait: ${manifest.orientation}`);
    check(manifest.background_color === '#F4E8D1', `background_color: ${manifest.background_color}`);
    check(manifest.theme_color === '#2A4860', `theme_color: ${manifest.theme_color}`);
    check(Array.isArray(manifest.icons) && manifest.icons.length >= 3, 'в манифесте нет массива icons');
    check(manifestInfo.icons.length === manifest.icons.length, 'не все иконки манифеста проверены');
    for (const icon of manifestInfo.icons) {
      check(!icon.src.startsWith('/'), `путь иконки абсолютный: ${icon.src}`);
      check(icon.status === 200, `иконка ${icon.src} вернула HTTP ${icon.status}`);
      check(icon.contentType.startsWith('image/png'), `иконка ${icon.src} не image/png: ${icon.contentType}`);
      check(icon.signature, `иконка ${icon.src} не PNG`);
      const [declaredWidth, declaredHeight] = String(icon.sizes).split('x').map(Number);
      check(
        icon.width === declaredWidth && icon.height === declaredHeight,
        `размер ${icon.src}: ${icon.width}×${icon.height}, заявлено ${icon.sizes}`,
      );
    }
    const hasIcon = (size, purpose) =>
      manifestInfo.icons.some((icon) => icon.width === size && icon.height === size && icon.purpose === purpose);
    check(hasIcon(192, 'any'), 'нет иконки 192×192 purpose=any');
    check(hasIcon(512, 'any'), 'нет иконки 512×512 purpose=any');
    check(hasIcon(512, 'maskable'), 'нет maskable-иконки 512×512');
    check(manifestInfo.apple, 'нет <link rel="apple-touch-icon">');
    check(manifestInfo.apple.status === 200, `apple-touch-icon вернул HTTP ${manifestInfo.apple.status}`);
    check(manifestInfo.apple.signature && manifestInfo.apple.width === 180 && manifestInfo.apple.height === 180, 'apple-touch-icon не PNG 180×180');

    // Установимость через CDP.
    const cdp = await context.newCDPSession(page);
    const appManifest = await cdp.send('Page.getAppManifest');
    check(
      appManifest.url && new URL(appManifest.url).pathname === '/manifest.json',
      `CDP не увидел manifest.json: ${appManifest.url}`,
    );
    check(Array.isArray(appManifest.errors) && appManifest.errors.length === 0, `CDP manifest errors: ${JSON.stringify(appManifest.errors)}`);
    const installability = await cdp.send('Page.getInstallabilityErrors');
    const installabilityErrors = installability.installabilityErrors ?? [];
    check(installabilityErrors.length === 0, `CDP installability errors: ${JSON.stringify(installabilityErrors)}`);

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
    const shellUrl = new URL('./', `${baseUrl}/`).href;
    check(cached.has(shellUrl), `в кэше нет оболочки ${shellUrl}`);
    const hasSuffix = (suffix) => cacheInfo.urls.some((url) => url.endsWith(suffix));
    for (const suffix of [
      '/manifest.json',
      '/icons/icon.svg',
      '/icons/icon-192.png',
      '/icons/icon-512.png',
      '/icons/icon-maskable-512.png',
      '/icons/apple-touch-icon.png',
      '/fonts/oswald-latin-700-normal.woff2',
      '/demo-posters/se7en.jpg',
      '/demo-photos/curator.jpg',
    ]) {
      check(hasSuffix(suffix), `в кэше нет ${suffix}`);
    }
    check(cacheInfo.urls.some((url) => /\.m?js(?:\?.*)?$/.test(url)), 'в кэше нет JS');
    check(cacheInfo.urls.some((url) => /\.css(?:\?.*)?$/.test(url)), 'в кэше нет CSS');
    check(cacheInfo.urls.some((url) => /\.wasm(?:\?.*)?$/.test(url)), 'в кэше нет WASM');

    // Офлайн: оболочка, картотека с постерами и прямая карточка фильма.
    await context.setOffline(true);
    offline = true;
    await page.reload({ waitUntil: 'domcontentloaded', timeout: 30000 });
    await page.waitForSelector('.page-head h1', { timeout: 10000 });
    check((await page.locator('.page-head h1').textContent()).trim() === 'Моя полка', 'офлайн не открылась «Моя полка»');
    const offlineShelf = await page.evaluate(() => ({
      notes: document.querySelectorAll('.note-card').length,
      films: document.querySelectorAll('.film-list__item').length,
    }));
    check(offlineShelf.notes > 0, 'офлайн на полке нет заметок');
    check(offlineShelf.films > 0, 'офлайн на полке нет фильмов');

    await page.locator('.tabbar .tab', { hasText: 'Картотека' }).click();
    await page.waitForURL((url) => url.pathname === '/films', { timeout: 10000 });
    await page.waitForSelector('.page-head h1', { timeout: 10000 });
    check((await page.locator('.page-head h1').textContent()).trim() === 'Картотека', 'офлайн не открылась «Картотека»');
    await page.waitForFunction(
      () => {
        const imgs = [...document.querySelectorAll('main img.film-list__poster')];
        return imgs.length > 0 && imgs.every((img) => img.complete && img.naturalWidth > 0);
      },
      null,
      { timeout: 10000 },
    );
    const fontsOk = await page.evaluate(async () => {
      await document.fonts.ready;
      return document.fonts.check('15px "Golos Text"');
    });
    check(fontsOk, 'офлайн не доступен шрифт Golos Text');

    await page.goto(`${baseUrl}/films/seven`, { waitUntil: 'domcontentloaded', timeout: 30000 });
    await page.waitForSelector('.film-hero__title', { timeout: 10000 });
    check((await page.locator('.film-hero__title').textContent()).trim() === 'Семь', 'офлайн прямой заход на /films/seven не открыл «Семь»');
    await page.waitForFunction(
      () => {
        const img = document.querySelector('.film-hero img.film-hero__poster');
        return Boolean(img && img.complete && img.naturalWidth > 0);
      },
      null,
      { timeout: 10000 },
    );

    check(consoleErrors.length === 0, `ошибки консоли/страницы: ${consoleErrors.join('; ')}`);
  } catch (error) {
    allViolations.push(`[PWA] ${error instanceof Error ? error.message : String(error)}`);
    if (consoleErrors.length > 0) {
      allViolations.push(`[PWA] ошибки консоли/страницы: ${consoleErrors.join('; ')}`);
    }
  } finally {
    if (offline) {
      try {
        await context.setOffline(false);
      } catch (error) {
        // Контекст всё равно закрывается.
      }
    }
    await context.close();
  }
}

async function behaviorChecks(browser, baseUrl, allViolations) {
  await pwaChecks(browser, baseUrl, allViolations);
  const demoData = (page) =>
    page.evaluate(() => {
      const raw = localStorage.getItem('anoir.demo.v1');
      return raw ? JSON.parse(raw).data : null;
    });
  const resetDemo = async (page) => {
    await page.goto(`${baseUrl}/demo`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.page-head h1', { timeout: 10000 });
    await page.getByRole('button', { name: 'Сбросить демо-данные' }).click();
  };

  await runBehavior(browser, baseUrl, allViolations, 'экран /demo', async (page) => {
    await page.goto(`${baseUrl}/demo`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.page-head h1', { timeout: 10000 });
    check(
      (await page.locator('.page-head h1').first().textContent())?.trim() === 'Демо',
      'на /demo нет заголовка «Демо»',
    );
    check((await page.locator('.tab.is-active').count()) === 0, 'на /demo активна вкладка');
    check((await page.locator('.topbar .brand').count()) === 1, 'на /demo нет верхней панели');
    check(
      (await page.locator('.topbar .iconbtn[aria-label="Профиль"]').count()) === 1,
      'на /demo нет кнопки профиля платного пользователя',
    );
    check((await page.locator('.topbar .login').count()) === 0, 'на /demo осталась кнопка «Войти»');
    check((await page.locator('.demo-option').count()) === 0, 'на /demo осталось переключение ролей');
    check(
      (await page.locator('main').textContent()).includes('Демо'),
      'на /demo пустой экран',
    );
    check((await page.locator('.tabbar .tab').count()) === 3, 'на /demo нет нижней панели');

    await page.getByRole('button', { name: 'Тёмная' }).click();
    await page.waitForFunction(() => document.body.classList.contains('theme-dark'), null, {
      timeout: 5000,
    });
    const storedTheme = await page.evaluate(() => localStorage.getItem('anoir.theme'));
    check(storedTheme === 'dark', `тема не сохранена: ${storedTheme}`);
    await page.reload({ waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.page-head h1', { timeout: 10000 });
    await page.waitForFunction(() => document.body.classList.contains('theme-dark'), null, {
      timeout: 5000,
    });

    await page.getByRole('button', { name: 'Сбросить демо-данные' }).click();
    await page.evaluate(() => {
      const state = JSON.parse(localStorage.getItem('anoir.demo.v1'));
      state.data.film_notes.push({ id: 'test-marker' });
      localStorage.setItem('anoir.demo.v1', JSON.stringify(state));
    });
    await page.reload({ waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.page-head h1', { timeout: 10000 });
    await page.getByRole('button', { name: 'Сбросить демо-данные' }).click();
    const hasMarker = await page.evaluate(() => {
      const state = JSON.parse(localStorage.getItem('anoir.demo.v1'));
      return state.data.film_notes.some((note) => note.id === 'test-marker');
    });
    check(!hasMarker, 'сброс не очистил демо-данные');
    check(
      (await page.locator('.topbar .iconbtn[aria-label="Профиль"]').count()) === 1,
      'после сброса нет кнопки профиля',
    );
    check(
      await page.evaluate(() => document.body.classList.contains('theme-dark')),
      'сброс данных сбросил тему',
    );
    await page.reload({ waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.page-head h1', { timeout: 10000 });
    await page.waitForFunction(() => document.body.classList.contains('theme-dark'), null, {
      timeout: 5000,
    });
  });

  await runBehavior(browser, baseUrl, allViolations, 'картотека: витрины', async (page) => {
    await page.goto(`${baseUrl}/films`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.page-head h1', { timeout: 10000 });
    check(
      (await page.locator('.page-head h1').first().textContent())?.trim() === 'Картотека',
      'на /films нет заголовка «Картотека»',
    );
    const sectionTitles = (
      await page.locator('main .shelf .section-title').allTextContents()
    ).map((text) => text.trim());
    check(
      JSON.stringify(sectionTitles) ===
        JSON.stringify(['Фильмы', 'Ведущие', 'Клубы', 'Подборки', 'Плейлисты']),
      `неверный порядок лент: ${JSON.stringify(sectionTitles)}`,
    );
    const filmTitles = (
      await page.locator('.shelf[aria-labelledby="films-title"] .film-list__title').allTextContents()
    ).map((text) => text.trim());
    check(
      JSON.stringify(filmTitles) === JSON.stringify(['После полуночи', 'Семь']),
      `неверный состав ленты фильмов: ${JSON.stringify(filmTitles)}`,
    );
    check((await page.locator('.shelf[aria-labelledby="leaders-title"] .leader-card').count()) === 1, 'в ленте ведущих не 1 карточка');
    check((await page.locator('.shelf[aria-labelledby="clubs-title"] .club-card').count()) === 1, 'в ленте клубов не 1 карточка');
    check((await page.locator('.shelf[aria-labelledby="collections-title"] .mini').count()) === 2, 'в ленте подборок не 2 карточки');
    check((await page.locator('.shelf[aria-labelledby="playlists-title"] .playlist-tile').count()) === 2, 'в ленте плейлистов не 2 карточки');
    const moreHrefs = await page.locator('main .shelf .link-more').evaluateAll((els) =>
      els.map((el) => el.getAttribute('href')),
    );
    check(
      JSON.stringify(moreHrefs) ===
        JSON.stringify([
          '/films?type=films',
          '/films?type=hosts',
          '/films?type=clubs',
          '/films?type=collections',
          '/films?type=playlists',
        ]),
      `неверные ссылки «Все →»: ${JSON.stringify(moreHrefs)}`,
    );
    const bodyText = await page.locator('main').textContent();
    for (const hidden of ['Вечернее кино', 'Поездка за город']) {
      check(!bodyText.includes(hidden), `приватный плейлист «${hidden}» виден в витринах`);
    }
    check((await page.locator('.tab.is-active').textContent()).trim() === 'Картотека', 'на /films не активна вкладка «Картотека»');
    check((await page.locator('.search input[name="q"]').getAttribute('placeholder')) === 'Фильмы, ведущие, плейлисты, подборки, клубы', 'неверный плейсхолдер поиска');
  });

  await runBehavior(browser, baseUrl, allViolations, 'картотека: поиск и подсказки', async (page) => {
    await page.goto(`${baseUrl}/films?q=${encodeURIComponent('Семь')}`, {
      waitUntil: 'networkidle',
      timeout: 30000,
    });
    await page.waitForSelector('.page-head h1', { timeout: 10000 });
    check(
      (await page.locator('.search input[name="q"]').inputValue()) === 'Семь',
      'запрос из адреса не попал в поле поиска',
    );
    check((await page.locator('.film-list__item .film-list__title').allTextContents()).some((t) => t.trim() === 'Семь'), '?q=Семь не нашёл фильм «Семь»');
    const groupTitle = (await page.locator('main .shelf .section-title').first().textContent())?.trim();
    check(groupTitle === 'Фильмы · 1', `неверный счётчик группы: ${groupTitle}`);

    await page.goto(`${baseUrl}/films?q=${encodeURIComponent('Иван')}`, {
      waitUntil: 'networkidle',
      timeout: 30000,
    });
    await page.waitForSelector('.empty-state', { timeout: 10000 });
    check((await page.locator('.empty-state__title').textContent()).trim() === 'Ничего не найдено', 'нет сообщения «Ничего не найдено»');
    const returnLink = page.locator('.empty-state a[href="/films"]');
    check((await returnLink.count()) === 1, 'нет возврата к витринам /films');
    await returnLink.click();
    await page.waitForSelector('.shelf[aria-labelledby="films-title"]', { timeout: 5000 });

    await page.goto(`${baseUrl}/films?q=`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.empty-state', { timeout: 10000 });
    const hintText = await page.locator('.empty-state').textContent();
    check(
      hintText.includes('Введите название фильма, ведущего, клуба, подборки или плейлиста'),
      `нет подсказки пустого запроса: ${hintText}`,
    );
    check((await page.locator('.empty-state a[href="/films"]').count()) === 1, 'из подсказки нет возврата к витринам');
  });

  await runBehavior(browser, baseUrl, allViolations, 'картотека: полный список и живой ввод', async (page) => {
    await page.goto(`${baseUrl}/films?type=collections`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.page-head h1', { timeout: 10000 });
    check((await page.locator('.page-head h1').textContent()).trim() === 'Подборки', 'в полном списке подборок неверный заголовок');
    check((await page.locator('.mini').count()) === 2, 'полный список подборок показывает не все подборки');
    check((await page.locator('a[href="/films"].link-more').count()) === 1, 'нет ссылки «← Картотека»');
    await page.locator('.search input[name="q"]').fill('Тихие');
    await page.waitForFunction(() => document.querySelectorAll('.mini').length === 1, null, { timeout: 5000 });
    check((await page.locator('.mini__title').textContent()).includes('Тихие финалы'), 'живой ввод в полном списке не фильтрует');
    await page.locator('.search input[name="q"]').fill('Иван');
    await page.waitForSelector('.empty-state', { timeout: 5000 });
    const clearHref = await page.locator('.empty-state a').getAttribute('href');
    check(clearHref === '/films?type=collections', `очистка полного списка ведёт не туда: ${clearHref}`);

    await page.goto(`${baseUrl}/films?type=playlists`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.page-head h1', { timeout: 10000 });
    const playlistsText = await page.locator('main').textContent();
    for (const hidden of ['Вечернее кино', 'Поездка за город']) {
      check(!playlistsText.includes(hidden), `приватный плейлист «${hidden}» виден в полном списке`);
    }
    await page.goto(`${baseUrl}/films?q=${encodeURIComponent('Вечернее кино')}`, {
      waitUntil: 'networkidle',
      timeout: 30000,
    });
    await page.waitForSelector('.empty-state', { timeout: 10000 });
    check((await page.locator('.empty-state__title').textContent()).trim() === 'Ничего не найдено', 'приватный плейлист найден поиском');

    await page.goto(`${baseUrl}/films`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.shelf[aria-labelledby="films-title"]', { timeout: 10000 });
    const input = page.locator('.search input[name="q"]');
    await input.fill('Семь');
    await page.waitForFunction(
      () => {
        const shelves = document.querySelectorAll('main .shelf .section-title');
        return shelves.length === 1 && shelves[0].textContent.trim() === 'Фильмы';
      },
      null,
      { timeout: 5000 },
    );
    check((await page.locator('.film-list__item').count()) === 1, 'живой ввод не заменил ленту фильмов результатами');
    await input.fill('Иван');
    await page.waitForSelector('.empty-state', { timeout: 5000 });
    const clearButton = page.locator('.empty-state button', { hasText: 'Очистить' });
    check((await clearButton.count()) === 1, 'при отсутствии совпадений нет действия «Очистить»');
    await clearButton.click();
    await page.waitForSelector('.shelf[aria-labelledby="playlists-title"]', { timeout: 5000 });
    check((await input.inputValue()) === '', 'очистка не очистила поле');
    await input.fill('Семь');
    await page.getByRole('button', { name: 'Найти' }).click();
    await page.waitForURL((url) => url.pathname === '/films' && url.searchParams.get('q') === 'Семь', { timeout: 5000 });
  });

  await runBehavior(browser, baseUrl, allViolations, 'картотека: переходы по карточкам', async (page) => {
    const cases = [
      ['.film-list__item', 'После полуночи', '/films/after-midnight'],
      ['.leader-card', 'Ведущий клуба', '/u/curator'],
      ['.club-card', 'Киноклуб', '/club/kino-club'],
      ['.mini', 'Ночь города', '/p/night-city'],
      ['.playlist-tile', 'Ночные города', '/p/nochnye-goroda'],
    ];
    for (const [selector, text, expected] of cases) {
      await page.goto(`${baseUrl}/films`, { waitUntil: 'networkidle', timeout: 30000 });
      await page.waitForSelector(selector, { timeout: 10000 });
      const card = page.locator(selector).filter({ hasText: text }).first();
      await card.click();
      await page.waitForURL((url) => url.pathname === expected, { timeout: 5000 });
      check(new URL(page.url()).pathname === expected, `карточка «${text}» ведёт не на ${expected}`);
    }
  });

  await runBehavior(browser, baseUrl, allViolations, 'карточка фильма: все маршруты, заголовок и «Назад»', async (page) => {
    const films = [
      ['seven', 'Семь'],
      ['sunrise', 'Перед рассветом'],
      ['sunset', 'Перед закатом'],
      ['before-midnight', 'Перед полуночью'],
      ['after-midnight', 'После полуночи'],
      ['death', 'Смерть ей к лицу'],
      ['collateral', 'Соучастник'],
      ['drive', 'Драйв'],
      ['zodiac', 'Зодиак'],
    ];
    for (const [id, title] of films) {
      await page.goto(`${baseUrl}/films/${id}`, { waitUntil: 'networkidle', timeout: 30000 });
      await page.waitForSelector('.film-hero__title', { timeout: 10000 });
      check(
        (await page.locator('.film-hero__title').textContent()).trim() === title,
        `/films/${id} показывает не «${title}»`,
      );
      check((await page.locator('.topbar').count()) === 0, `на /films/${id} осталась .topbar`);
      check(
        (await page.locator('.actionbar__title').textContent()).trim() === 'Фильм',
        `на /films/${id} нет заголовка «Фильм» в .actionbar__title`,
      );
      check(
        (await page.locator('.tab.is-active').textContent()).trim() === 'Картотека',
        `на /films/${id} не активна вкладка «Картотека»`,
      );
      check(
        (await page.locator('.rate-row .rating__star').count()) === 5,
        `на /films/${id} нет пяти звёзд своей оценки`,
      );
    }

    // Прямое открытие: «Назад» ведёт на /films.
    await page.goto(`${baseUrl}/films/seven`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.film-hero__title', { timeout: 10000 });
    await page.locator('.back').click();
    await page.waitForURL((url) => url.pathname === '/films', { timeout: 5000 });

    // Из картотеки: «Назад» возвращает на /films по истории приложения.
    await page.waitForSelector('.film-list__item', { timeout: 10000 });
    await page.locator('.film-list__item').filter({ hasText: 'Семь' }).first().click();
    await page.waitForURL((url) => url.pathname === '/films/seven', { timeout: 5000 });
    await page.waitForSelector('.film-hero__title', { timeout: 10000 });
    await page.locator('.back').click();
    await page.waitForURL((url) => url.pathname === '/films', { timeout: 5000 });

    await page.goto(`${baseUrl}/films/unknown-film`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.empty-state', { timeout: 10000 });
    check(
      (await page.locator('.empty-state__title').textContent()).trim() === 'Фильм не найден',
      'неизвестный фильм не показывает «Фильм не найден»',
    );
    check(
      (await page.locator('.empty-state a[href="/films"]').textContent()).trim() === 'В картотеку',
      'в пустом состоянии нет ссылки «В картотеку» на /films',
    );
  });

  await runBehavior(browser, baseUrl, allViolations, 'карточка фильма: «Посмотрел»', async (page) => {
    await page.goto(`${baseUrl}/films/before-midnight`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.film-hero__title', { timeout: 10000 });
    const wantButton = page.locator('.film-actions__pair button').first();
    check((await wantButton.textContent()).trim() === 'В списке', 'before-midnight не в «Хочу посмотреть» до проверки');
    await page.getByRole('button', { name: 'Посмотрел' }).click();
    await page.waitForFunction(
      () => document.querySelector('.film-actions__pair button:last-child')?.getAttribute('aria-pressed') === 'true',
      null,
      { timeout: 5000 },
    );
    check((await wantButton.textContent()).trim() === 'Хочу посмотреть', '«Посмотрел» не убрал фильм из «Хочу посмотреть»');
    let data = await demoData(page);
    check(data.film_watches.some((w) => w.user_id === 'maria' && w.film_id === 'before-midnight'), '«Посмотрел» не записал film_watches');
    check(!data.watchlist_items.some((w) => w.user_id === 'maria' && w.film_id === 'before-midnight'), '«Посмотрел» не убрал из watchlist_items');
    check(!data.film_notes.some((n) => n.user_id === 'maria' && n.film_id === 'before-midnight'), '«Посмотрел» создал заметку');

    await page.getByRole('button', { name: 'Посмотрел' }).click();
    await page.waitForFunction(
      () => document.querySelector('.film-actions__pair button:last-child')?.getAttribute('aria-pressed') === 'false',
      null,
      { timeout: 5000 },
    );
    data = await demoData(page);
    check(!data.film_watches.some((w) => w.user_id === 'maria' && w.film_id === 'before-midnight'), 'повторное нажатие не сняло film_watches');
    check(!data.film_notes.some((n) => n.user_id === 'maria' && n.film_id === 'before-midnight'), 'снятие отметки создало заметку');
    await resetDemo(page);
  });

  await runBehavior(browser, baseUrl, allViolations, 'карточка фильма: «Хочу посмотреть»', async (page) => {
    await page.goto(`${baseUrl}/films/sunrise`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.film-hero__title', { timeout: 10000 });
    const wantButton = page.locator('.film-actions__pair button').first();
    check((await wantButton.textContent()).trim() === 'Хочу посмотреть', 'на sunrise не исходное «Хочу посмотреть»');
    await wantButton.click();
    await page.waitForFunction(
      () => document.querySelector('.film-actions__pair button')?.textContent.trim() === 'В списке',
      null,
      { timeout: 5000 },
    );
    check((await wantButton.getAttribute('aria-pressed')) === 'true', '«В списке» без aria-pressed=true');
    check((await wantButton.getAttribute('class')).includes('btn--secondary'), '«В списке» без .btn--secondary');
    check(
      ((await wantButton.getAttribute('aria-label')) || '').includes('Убрать из «Хочу посмотреть»') ||
        ((await wantButton.getAttribute('title')) || '').includes('Убрать из «Хочу посмотреть»'),
      'у «В списке» нет доступного имени/подсказки «Убрать из «Хочу посмотреть»»',
    );
    let data = await demoData(page);
    check(data.watchlist_items.some((w) => w.user_id === 'maria' && w.film_id === 'sunrise'), '«Хочу посмотреть» не добавил в watchlist_items');
    await wantButton.click();
    await page.waitForFunction(
      () => document.querySelector('.film-actions__pair button')?.textContent.trim() === 'Хочу посмотреть',
      null,
      { timeout: 5000 },
    );
    check((await wantButton.getAttribute('aria-pressed')) === 'false', 'снятие «Хочу посмотреть» оставило aria-pressed=true');
    check((await wantButton.getAttribute('class')).includes('btn--line'), 'снятие «Хочу посмотреть» не вернуло .btn--line');
    data = await demoData(page);
    check(!data.watchlist_items.some((w) => w.user_id === 'maria' && w.film_id === 'sunrise'), 'повторный клик не убрал из watchlist_items');
    await resetDemo(page);
  });

  await runBehavior(browser, baseUrl, allViolations, 'карточка фильма: своя оценка', async (page) => {
    await page.goto(`${baseUrl}/films/before-midnight`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.film-hero__title', { timeout: 10000 });
    check((await page.locator('.rating__value').count()) === 0, 'до оценки показано значение оценки');
    check((await page.locator('.rating__star.is-on, .rating__star.is-half').count()) === 0, 'до оценки звёзды не пустые');

    // Первая оценка создаёт заметку и убирает фильм из «Хочу посмотреть».
    await page.getByRole('button', { name: 'Оценка 4' }).click();
    await page.waitForSelector('.rating__value', { timeout: 5000 });
    check((await page.locator('.rating__value').textContent()).trim() === '4,0', 'оценка 4 не показана как 4,0');
    check((await page.locator('.rating__star.is-on').count()) === 4, 'оценка 4 не дала 4 целых звезды');
    let data = await demoData(page);
    const created = data.film_notes.find((n) => n.user_id === 'maria' && n.film_id === 'before-midnight');
    check(Boolean(created), 'первая оценка не создала заметку');
    check(created.watched_on === '2026-12-25', `дата просмотра новой заметки: ${created.watched_on}`);
    check(created.rating === 4, `оценка в заметке: ${created.rating}`);
    check(created.text === '' && created.is_published === false, 'новая заметка не пустая/не черновик');
    check(!data.watchlist_items.some((w) => w.user_id === 'maria' && w.film_id === 'before-midnight'), 'оценка не убрала фильм из watchlist_items');
    const noteHref = await page.locator('.film-actions a.btn--primary').getAttribute('href');
    check(noteHref === `/notes/${created.id}/edit`, `кнопка заметки после создания ведёт не на редактирование: ${noteHref}`);

    // Повторный клик по той же звезде — половина, ещё один — снятие пустой заметки.
    await page.getByRole('button', { name: 'Оценка 4' }).click();
    await page.waitForFunction(() => document.querySelector('.rating__value')?.textContent.trim() === '3,5', null, { timeout: 5000 });
    check((await page.locator('.rating__star.is-half').count()) === 1, 'оценка 3,5 не дала одну полузвезду');
    await page.getByRole('button', { name: 'Оценка 4' }).click();
    await page.waitForFunction(() => !document.querySelector('.rating__value'), null, { timeout: 5000 });
    data = await demoData(page);
    check(!data.film_notes.some((n) => n.user_id === 'maria' && n.film_id === 'before-midnight'), 'снятие оценки не удалило пустую заметку');
    check(!data.film_watches.some((w) => w.user_id === 'maria' && w.film_id === 'before-midnight'), 'снятие оценки создало film_watches');
    check(
      (await page.locator('.film-actions a.btn--primary').getAttribute('href')) === '/notes/new?film=before-midnight',
      'после удаления заметки кнопка заметки ведёт не на /notes/new?film=before-midnight',
    );

    // У заметки с текстом снятие оценки сохраняет заметку.
    await page.goto(`${baseUrl}/films/seven`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.film-hero__title', { timeout: 10000 });
    check((await page.locator('.rating__value').textContent()).trim() === '4,0', 'у seven не исходная оценка 4,0');
    await page.getByRole('button', { name: 'Оценка 4' }).click();
    await page.waitForFunction(() => document.querySelector('.rating__value')?.textContent.trim() === '3,5', null, { timeout: 5000 });
    await page.getByRole('button', { name: 'Оценка 4' }).click();
    await page.waitForFunction(() => !document.querySelector('.rating__value'), null, { timeout: 5000 });
    data = await demoData(page);
    const sevenNote = data.film_notes.find((n) => n.id === 'note-seven');
    check(Boolean(sevenNote), 'снятие оценки удалило заметку с текстом');
    check(sevenNote.rating === null, 'у заметки с текстом не снята оценка');
    check(sevenNote.text.length > 0, 'у сохранённой заметки пропал текст');
    await resetDemo(page);
  });

  await runBehavior(browser, baseUrl, allViolations, 'карточка фильма: лист плейлиста', async (page) => {
    await page.goto(`${baseUrl}/films/drive`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.film-hero__title', { timeout: 10000 });
    const openSheet = async () => {
      await page.getByRole('button', { name: '＋ Добавить в плейлист' }).click();
      await page.waitForSelector('.sheet[role="dialog"][aria-modal="true"]', { timeout: 5000 });
    };
    await openSheet();
    check((await page.locator('.sheet__title').textContent()).trim() === 'Добавить в плейлист', 'неверный заголовок листа');
    check((await page.locator('.sheet-item').count()) === 3, 'в листе не 3 своих плейлиста');
    const titles = (await page.locator('.sheet-item__title').allTextContents()).map((t) => t.trim());
    check(
      JSON.stringify(titles) === JSON.stringify(['Вечернее кино', 'Поездка за город', 'Ночные города']),
      `неверные плейлисты в листе: ${JSON.stringify(titles)}`,
    );
    const vechernee = page.locator('.sheet-item').filter({ hasText: 'Вечернее кино' });
    check((await vechernee.locator('.sheet-item__meta').textContent()).trim() === '3 фильма · приватный', 'неверный счётчик у «Вечернее кино»');
    check((await page.locator('.sheet-item img.film-list__poster').count()) === 3, 'у плейлистов в листе нет обложек');

    await vechernee.click();
    await page.waitForSelector('.sheet', { state: 'detached', timeout: 5000 });
    check((await page.locator('.notice[role="status"]').count()) === 1, 'после добавления нет подтверждения на странице');
    let data = await demoData(page);
    let items = data.playlist_items.filter((item) => item.playlist_id === 'vechernee-kino');
    check(items.length === 4, `после добавления в «Вечернее кино» не 4 фильма: ${items.length}`);
    const last = items.reduce((a, b) => (a.position > b.position ? a : b));
    check(last.film_id === 'drive' && last.position === 4, `фильм добавлен не в конец: ${JSON.stringify(last)}`);

    await openSheet();
    check(
      (await page.locator('.sheet-item').filter({ hasText: 'Вечернее кино' }).locator('.sheet-item__meta').textContent()).trim() ===
        '4 фильма · приватный',
      'счётчик плейлиста не обновился после добавления',
    );
    await page.locator('.sheet-item').filter({ hasText: 'Вечернее кино' }).click();
    await page.waitForSelector('.sheet', { state: 'detached', timeout: 5000 });
    data = await demoData(page);
    items = data.playlist_items.filter((item) => item.playlist_id === 'vechernee-kino');
    check(items.length === 4, 'повторное добавление продублировало фильм в плейлисте');
    check(items.filter((item) => item.film_id === 'drive').length === 1, 'фильм «Драйв» продублирован в плейлисте');

    // Закрытие листа: ×, клик по фону и Escape.
    await openSheet();
    await page.locator('.sheet__close').click();
    await page.waitForSelector('.sheet', { state: 'detached', timeout: 5000 });
    await openSheet();
    await page.locator('.sheet-scrim').click({ position: { x: 10, y: 10 } });
    await page.waitForSelector('.sheet', { state: 'detached', timeout: 5000 });
    await openSheet();
    await page.keyboard.press('Escape');
    await page.waitForSelector('.sheet', { state: 'detached', timeout: 5000 });
    await resetDemo(page);
  });

  await runBehavior(browser, baseUrl, allViolations, 'карточка фильма: отзывы и пустое состояние', async (page) => {
    await page.goto(`${baseUrl}/films/sunrise`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.review', { timeout: 10000 });
    check((await page.locator('.review').count()) === 2, 'на sunrise не 2 отзыва');
    check((await page.locator('.review--own').count()) === 1, 'на sunrise нет своей карточки .review--own');
    const own = page.locator('.review--own');
    check((await own.textContent()).includes('Мария К.'), 'своя карточка без имени автора');
    check((await own.textContent()).includes('12 дек'), 'своя карточка без даты 12 дек');
    check((await own.textContent()).includes('4,5'), 'своя карточка без оценки 4,5');
    const ownLink = own.locator('a.review__edit');
    check((await ownLink.count()) === 1, 'у своего отзыва нет ссылки редактирования');
    check((await ownLink.getAttribute('href')) === '/notes/note-sunrise/edit', 'свой отзыв ведёт не на /notes/note-sunrise/edit');
    check(
      (await own.locator('.review__text').textContent()).trim() === '«Тихий разговор о том, что не сказано вслух».',
      'текст своего отзыва оформлен не по макету',
    );
    const other = page.locator('.review:not(.review--own)');
    check((await other.textContent()).includes('Павел'), 'чужой отзыв без имени автора');
    check((await other.locator('a').count()) === 0, 'у чужого отзыва есть переход');
    await ownLink.click();
    await page.waitForURL((url) => url.pathname === '/notes/note-sunrise/edit', { timeout: 5000 });

    // Пустое состояние блока отзывов.
    await resetDemo(page);
    await page.evaluate(() => {
      const state = JSON.parse(localStorage.getItem('anoir.demo.v1'));
      for (const note of state.data.film_notes) {
        if (note.film_id === 'before-midnight') note.is_published = false;
      }
      localStorage.setItem('anoir.demo.v1', JSON.stringify(state));
    });
    await page.goto(`${baseUrl}/films/before-midnight`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.empty-state', { timeout: 10000 });
    check((await page.locator('.empty-state__title').textContent()).trim() === 'Пока нет отзывов', 'нет пустого состояния отзывов');
    check(
      (await page.locator('.empty-state__text').textContent()).includes('Здесь появятся опубликованные отзывы.'),
      'нет пояснения пустого состояния отзывов',
    );
    await resetDemo(page);
  });

  await runBehavior(browser, baseUrl, allViolations, 'карточка фильма: заглушка постера', async (page) => {
    await resetDemo(page);
    const setPoster = async (url) => {
      await page.evaluate((nextUrl) => {
        const state = JSON.parse(localStorage.getItem('anoir.demo.v1'));
        state.data.films.find((film) => film.id === 'seven').poster_url = nextUrl;
        localStorage.setItem('anoir.demo.v1', JSON.stringify(state));
      }, url);
      await page.goto(`${baseUrl}/films/seven`, { waitUntil: 'networkidle', timeout: 30000 });
      await page.waitForSelector('.film-hero__title', { timeout: 10000 });
    };
    await setPoster('');
    check((await page.locator('.film-hero .poster-fallback').count()) === 1, 'пустой poster_url не показал .poster-fallback');
    check((await page.locator('.film-hero img.film-hero__poster').count()) === 0, 'при пустом poster_url остался img постера');

    await setPoster('/demo-posters/missing-file.jpg');
    await page.waitForSelector('.film-hero .poster-fallback', { timeout: 5000 });
    check((await page.locator('.film-hero .poster-fallback').count()) === 1, 'незагрузившийся постер не показал .poster-fallback');
    await resetDemo(page);
  });

  await runBehavior(browser, baseUrl, allViolations, 'заметки: лента, группы дат и подгрузка', async (page) => {
    await resetDemo(page);
    await page.goto(`${baseUrl}/notes`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.note-entry', { timeout: 10000 });
    check((await page.locator('.topbar').count()) === 0, 'на /notes осталась .topbar');
    check(
      (await page.locator('.actionbar__title').textContent()).trim() === 'Заметки',
      'на /notes нет заголовка «Заметки» в .actionbar__title',
    );
    check(
      (await page.locator('.tab.is-active').textContent()).trim() === 'Моя полка',
      'на /notes не активна вкладка «Моя полка»',
    );
    check(
      await page.evaluate(() => document.body.classList.contains('notes-page')),
      'на <body> нет класса notes-page',
    );
    check((await page.locator('.note-entry').count()) === 4, 'в ленте заметок не 4 записи');
    const dayTitles = (await page.locator('.note-day__title').allTextContents()).map((t) => t.trim());
    check(
      JSON.stringify(dayTitles) === JSON.stringify(['12 декабря', '8 декабря', '3 декабря', '28 ноября']),
      `неверные группы дат: ${JSON.stringify(dayTitles)}`,
    );
    const entryHrefs = await page.locator('.note-entry').evaluateAll((els) =>
      els.map((el) => el.getAttribute('href')),
    );
    check(
      entryHrefs.every((href) => /^\/notes\/[^/]+\/edit$/.test(href || '')),
      `ссылки записей ведут не на редактирование: ${JSON.stringify(entryHrefs)}`,
    );
    check(entryHrefs[0] === '/notes/note-sunrise/edit', `первая запись ведёт не на note-sunrise: ${entryHrefs[0]}`);
    const firstEntry = page.locator('.note-entry').first();
    check((await firstEntry.locator('.note-entry__head h3').textContent()).trim() === 'Перед рассветом', 'первая запись не «Перед рассветом»');
    check((await firstEntry.locator('.review__score').textContent()).replace(/\s+/g, ' ').trim() === '★ 4,5', 'оценка первой записи не «★ 4,5»');
    check((await firstEntry.locator('.note-card__status').textContent()).trim() === 'Опубликовано как отзыв', 'у опубликованной заметки нет статуса');
    check((await page.locator('button, a').filter({ hasText: 'Показать ещё' }).count()) === 0, 'есть кнопка «Показать ещё»');
    const fab = page.locator('.fab');
    check((await fab.getAttribute('href')) === '/notes/new', 'FAB ведёт не на /notes/new');
    check((await fab.getAttribute('aria-label')) === 'Новая заметка', 'у FAB неверный aria-label');
    await fab.click();
    await page.waitForURL((url) => url.pathname === '/notes/new', { timeout: 5000 });

    // Пустое состояние.
    await resetDemo(page);
    await page.evaluate(() => {
      const state = JSON.parse(localStorage.getItem('anoir.demo.v1'));
      state.data.film_notes = state.data.film_notes.filter((note) => note.user_id !== 'maria');
      localStorage.setItem('anoir.demo.v1', JSON.stringify(state));
    });
    await page.goto(`${baseUrl}/notes`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.empty-state', { timeout: 10000 });
    check((await page.locator('.empty-state__title').textContent()).trim() === 'Пока пусто', 'нет заголовка пустой ленты');
    check(
      (await page.locator('.empty-state__text').textContent()).includes('Здесь появятся ваши заметки о просмотрах.'),
      'нет пояснения пустой ленты',
    );
    check((await page.locator('.fab').count()) === 1, 'в пустой ленте нет FAB');
    const emptyAction = page.locator('.empty-state a');
    check((await emptyAction.getAttribute('href')) === '/notes/new', 'кнопка пустой ленты ведёт не на /notes/new');
    check((await emptyAction.textContent()).trim() === '＋ Новая заметка', 'неверный текст кнопки пустой ленты');

    // Подгрузка: 10 заметок, сначала 5, после прокрутки все 10.
    await resetDemo(page);
    await page.evaluate(() => {
      const state = JSON.parse(localStorage.getItem('anoir.demo.v1'));
      const template = state.data.film_notes.find((note) => note.id === 'note-sunrise');
      for (let i = 1; i <= 6; i += 1) {
        state.data.film_notes.push({
          ...template,
          id: `note-extra-${i}`,
          film_id: i % 2 === 0 ? 'sunrise' : 'drive',
          watched_on: '2026-12-25',
          text: `Дополнительная заметка ${i}`,
          is_published: false,
        });
      }
      localStorage.setItem('anoir.demo.v1', JSON.stringify(state));
    });
    await page.goto(`${baseUrl}/notes`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.note-entry', { timeout: 10000 });
    check((await page.locator('.note-entry').count()) === 5, 'начальная порция ленты не 5 записей');
    await page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight));
    await page.waitForFunction(() => document.querySelectorAll('.note-entry').length === 10, null, { timeout: 5000 });
    check((await page.locator('.note-entry').count()) === 10, 'прокрутка не догрузила остальные заметки');
    await resetDemo(page);
  });

  await runBehavior(browser, baseUrl, allViolations, 'новая заметка: ошибка, выбор фильма, черновик и сохранение', async (page) => {
    await resetDemo(page);
    await page.goto(`${baseUrl}/notes/new`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.actionbar__title', { timeout: 10000 });
    check((await page.locator('.actionbar__title').textContent()).trim() === 'Новая заметка', 'на /notes/new нет заголовка «Новая заметка»');
    check((await page.locator('.topbar').count()) === 0, 'на /notes/new осталась .topbar');
    check(
      (await page.locator('.tab.is-active').textContent()).trim() === 'Моя полка',
      'на /notes/new не активна вкладка «Моя полка»',
    );
    check((await page.locator('a.btn--line.btn--block', { hasText: 'Выбрать фильм' }).count()) === 1, 'нет кнопки «Выбрать фильм»');
    const textarea = page.locator('.textarea--note');
    await textarea.fill('Черновик заметки о поездке');
    await page.getByRole('button', { name: 'Сохранить' }).click();
    await page.waitForSelector('.field-error', { timeout: 5000 });
    check((await page.locator('.field-error').textContent()).trim() === 'Выберите фильм.', 'неверная ошибка без фильма');
    check((await textarea.inputValue()) === 'Черновик заметки о поездке', 'ошибка без фильма потеряла текст');
    check((await demoData(page)).film_notes.filter((note) => note.user_id === 'maria').length === 4, 'сохранение без фильма создало заметку');

    await page.locator('a.btn--line.btn--block', { hasText: 'Выбрать фильм' }).click();
    await page.waitForURL((url) => url.pathname === '/films' && url.searchParams.get('pick') === 'note', { timeout: 5000 });
    await page.waitForSelector('.page-head h1', { timeout: 10000 });
    check((await page.locator('.page-head h1').textContent()).trim() === 'Выбор фильма', 'на /films?pick=note нет заголовка «Выбор фильма»');
    check((await page.locator('.film-list__item').count()) === 9, 'в выборе фильма не 9 фильмов');
    check((await page.locator('.tab.is-active').textContent()).trim() === 'Картотека', 'в выборе фильма не активна «Картотека»');
    const pickSearch = page.locator('.search input[name="q"]');
    await pickSearch.fill('Семь');
    await page.waitForFunction(() => document.querySelectorAll('.film-list__item').length === 1, null, { timeout: 5000 });
    await page.locator('.search__clear').click();
    await page.waitForFunction(() => document.querySelectorAll('.film-list__item').length === 9, null, { timeout: 5000 });
    await page.locator('.film-list__item').filter({ hasText: 'Зодиак' }).click();
    await page.waitForURL(
      (url) => url.pathname === '/notes/new' && url.searchParams.get('film') === 'zodiac',
      { timeout: 5000 },
    );
    await page.waitForSelector('.note-film__card', { timeout: 5000 });
    check((await page.locator('.textarea--note').inputValue()) === 'Черновик заметки о поездке', 'черновик текста не восстановлен после выбора фильма');
    check((await page.locator('.note-film__title').textContent()).trim() === 'Зодиак', 'выбран не тот фильм');
    await page.getByRole('button', { name: 'Оценка 4' }).click();
    await page.waitForSelector('.rating__value', { timeout: 5000 });
    check((await page.locator('.rating__value').textContent()).trim() === '4,0', 'оценка в форме не 4,0');
    await page.getByRole('button', { name: 'Сохранить' }).click();
    await page.waitForURL((url) => url.pathname === '/', { timeout: 5000 });
    let data = await demoData(page);
    const created = data.film_notes.find((note) => note.user_id === 'maria' && note.film_id === 'zodiac');
    check(Boolean(created), 'заметка не создана');
    check(created.watched_on === '2026-12-25', `дата новой заметки: ${created.watched_on}`);
    check(created.text === 'Черновик заметки о поездке', `текст заметки: ${created.text}`);
    check(created.rating === 4 && created.is_published === false, 'оценка или публикация новой заметки неверны');
    check(!data.watchlist_items.some((item) => item.user_id === 'maria' && item.film_id === 'zodiac'), 'фильм остался в «Хочу посмотреть»');
    await page.goto(`${baseUrl}/notes`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.note-entry', { timeout: 10000 });
    check((await page.locator('.note-entry').first().textContent()).includes('Зодиак'), 'новая заметка не появилась первой в ленте');
    check((await page.locator('.note-entry').first().textContent()).includes('Черновик заметки о поездке'), 'новая заметка без текста в ленте');
    await resetDemo(page);
  });

  await runBehavior(browser, baseUrl, allViolations, 'заметка: правка, публикация и удаление', async (page) => {
    await resetDemo(page);
    await page.goto(`${baseUrl}/notes/note-sunrise/edit`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.note-film__card', { timeout: 10000 });
    check((await page.locator('.actionbar__title').textContent()).trim() === 'Заметка', 'на /notes/<id>/edit нет заголовка «Заметка»');
    check((await page.locator('.topbar').count()) === 0, 'на /notes/<id>/edit осталась .topbar');
    check(
      await page.evaluate(() => document.body.classList.contains('note-edit-page')),
      'на <body> нет класса note-edit-page',
    );
    check((await page.locator('.note-film__change').count()) === 0, 'в редактировании есть кнопка «Изменить»');
    check((await page.locator('.note-film__title-link').getAttribute('href')) === '/films/sunrise', 'название в карточке ведёт не на /films/sunrise');
    check((await page.locator('.note-film__poster-link').getAttribute('href')) === '/films/sunrise', 'постер в карточке ведёт не на /films/sunrise');
    check((await page.locator('.note-delete').count()) === 1, 'нет ссылки удаления заметки');
    const textarea = page.locator('.textarea--note');
    await textarea.fill('Новый текст для отзыва');
    await page.getByRole('button', { name: 'Оценка 4' }).click();
    await page.waitForFunction(() => document.querySelector('.rating__value')?.textContent.trim() === '4,0', null, { timeout: 5000 });
    await page.getByRole('button', { name: 'Сохранить' }).click();
    await page.waitForURL((url) => url.pathname === '/notes', { timeout: 5000 });
    let data = await demoData(page);
    let note = data.film_notes.find((item) => item.id === 'note-sunrise');
    check(note.text === 'Новый текст для отзыва' && note.rating === 4, 'правка заметки не сохранилась');
    check(note.watched_on === '2026-12-12', `дата просмотра изменилась при правке: ${note.watched_on}`);

    await page.goto(`${baseUrl}/notes/note-sunrise/edit`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.note-publish', { timeout: 10000 });
    let publish = page.locator('.note-publish');
    check((await publish.getAttribute('aria-pressed')) === 'true', 'опубликованная заметка без aria-pressed=true');
    check((await publish.getAttribute('class')).includes('is-on'), 'опубликованная заметка без .is-on');
    check((await publish.textContent()).trim() === 'Опубликовано', 'текст опубликованной кнопки не «Опубликовано»');
    await publish.click();
    await page.waitForFunction(
      () => document.querySelector('.note-publish')?.getAttribute('aria-pressed') === 'false',
      null,
      { timeout: 5000 },
    );
    publish = page.locator('.note-publish');
    check((await publish.textContent()).trim() === 'Опубликовать', 'текст снятой публикации не «Опубликовать»');
    check(!(await publish.getAttribute('class')).includes('is-on'), 'снятая публикация оставила .is-on');
    data = await demoData(page);
    note = data.film_notes.find((item) => item.id === 'note-sunrise');
    check(note.is_published === false, 'снятие публикации не сохранилось');
    await page.goto(`${baseUrl}/films/sunrise`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.review', { timeout: 10000 });
    check((await page.locator('.review').count()) === 1, 'снятая с публикации заметка осталась в отзывах');
    await page.goto(`${baseUrl}/notes/note-sunrise/edit`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.note-publish', { timeout: 10000 });
    await page.locator('.note-publish').click();
    await page.waitForFunction(
      () => document.querySelector('.note-publish')?.getAttribute('aria-pressed') === 'true',
      null,
      { timeout: 5000 },
    );
    await page.goto(`${baseUrl}/films/sunrise`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.review', { timeout: 10000 });
    check((await page.locator('.review').count()) === 2, 'опубликованная заметка не появилась в отзывах');
    const ownReview = page.locator('.review--own');
    check((await ownReview.textContent()).includes('Новый текст для отзыва'), 'опубликованный отзыв не обновился');
    check((await ownReview.textContent()).includes('4,0'), 'оценка отзыва не обновилась');

    await page.goto(`${baseUrl}/notes/note-sunrise/edit`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.note-delete', { timeout: 10000 });
    const openDelete = async () => {
      await page.locator('.note-delete').click();
      await page.waitForSelector('.sheet[role="dialog"][aria-modal="true"]', { timeout: 5000 });
    };
    await openDelete();
    check((await page.locator('.sheet__title').textContent()).trim() === 'Удалить заметку?', 'неверный заголовок подтверждения удаления');
    check(
      (await page.locator('.sheet .page-lead').textContent()).trim() ===
        'Заметка и отзыв исчезнут из списков, профиля и страницы фильма. Это действие нельзя отменить.',
      'неверный текст подтверждения удаления',
    );
    check((await page.locator('.sheet .btn--secondary').textContent()).trim() === 'Удалить', 'нет кнопки «Удалить»');
    check((await page.locator('.sheet .btn--line').textContent()).trim() === 'Отмена', 'нет кнопки «Отмена»');
    await page.locator('.sheet__close').click();
    await page.waitForSelector('.sheet', { state: 'detached', timeout: 5000 });
    await openDelete();
    await page.locator('.sheet-scrim').click({ position: { x: 10, y: 10 } });
    await page.waitForSelector('.sheet', { state: 'detached', timeout: 5000 });
    await openDelete();
    await page.keyboard.press('Escape');
    await page.waitForSelector('.sheet', { state: 'detached', timeout: 5000 });
    await openDelete();
    await page.locator('.sheet .btn--line').click();
    await page.waitForSelector('.sheet', { state: 'detached', timeout: 5000 });
    await openDelete();
    await page.locator('.sheet .btn--secondary').click();
    await page.waitForURL((url) => url.pathname === '/notes', { timeout: 5000 });
    data = await demoData(page);
    note = data.film_notes.find((item) => item.id === 'note-sunrise');
    check(!note || Boolean(note.deleted_at), 'удалённая заметка осталась активной');
    await page.waitForSelector('.note-entry', { timeout: 5000 });
    const feedText = await page.locator('main').textContent();
    check(!feedText.includes('Перед рассветом'), 'удалённая заметка осталась в ленте');
    await page.goto(`${baseUrl}/films/sunrise`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.review', { timeout: 10000 });
    check((await page.locator('.review').count()) === 1, 'отзыв удалённой заметки остался на странице фильма');
    check((await page.locator('.review--own').count()) === 0, 'осталась своя карточка отзыва после удаления');
    await resetDemo(page);
  });

  await runBehavior(browser, baseUrl, allViolations, 'заметки: прямой вход, «Назад» и чужая заметка', async (page) => {
    await page.goto(`${baseUrl}/notes`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.note-entry', { timeout: 10000 });
    await page.locator('.back').click();
    await page.waitForURL((url) => url.pathname === '/', { timeout: 5000 });

    await page.goto(`${baseUrl}/notes/new`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.actionbar__title', { timeout: 10000 });
    await page.locator('.back').click();
    await page.waitForURL((url) => url.pathname === '/', { timeout: 5000 });

    await page.goto(`${baseUrl}/notes/note-sunrise/edit`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.note-film__card', { timeout: 10000 });
    await page.locator('.back').click();
    await page.waitForURL((url) => url.pathname === '/notes', { timeout: 5000 });

    await page.goto(`${baseUrl}/notes/note-seven-anya/edit`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.empty-state', { timeout: 10000 });
    check((await page.locator('.empty-state__title').textContent()).trim() === 'Заметка не найдена', 'чужая заметка не показывает «Заметка не найдена»');
    check((await page.locator('.empty-state a').getAttribute('href')) === '/notes', 'нет ссылки «К заметкам» на /notes');
    check((await page.locator('.empty-state a').textContent()).trim() === 'К заметкам', 'неверный текст ссылки «К заметкам»');
  });

  await runBehavior(browser, baseUrl, allViolations, 'просмотренные: список, действия и переходы', async (page) => {
    await resetDemo(page);
    await page.goto(`${baseUrl}/watched`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.film-entry--compact', { timeout: 10000 });
    check((await page.locator('.topbar').count()) === 0, 'на /watched осталась .topbar');
    check(
      (await page.locator('.actionbar__title').textContent()).trim() === 'Просмотренные',
      'на /watched нет заголовка «Просмотренные»',
    );
    check(
      (await page.locator('.tab.is-active').textContent()).trim() === 'Моя полка',
      'на /watched не активна вкладка «Моя полка»',
    );
    const watchedTitles = (await page.locator('.film-entry__title').allTextContents()).map((t) => t.trim());
    check(
      JSON.stringify(watchedTitles) ===
        JSON.stringify(['Перед рассветом', 'После полуночи', 'Драйв', 'Семь', 'Перед закатом']),
      `неверный порядок просмотренных: ${JSON.stringify(watchedTitles)}`,
    );
    const watchedCards = page.locator('.film-entry--compact');
    check((await watchedCards.count()) === 5, 'на /watched не 5 карточек');
    const noteCases = [
      ['note-sunrise', '★ 4,5'],
      ['note-after-midnight', '★ 4,0'],
      ['note-drive', '★ 5,0'],
      ['note-seven', '★ 4,0'],
    ];
    for (let i = 0; i < noteCases.length; i += 1) {
      const [noteId, score] = noteCases[i];
      const card = watchedCards.nth(i);
      const link = card.locator('.film-entry__link');
      check((await link.count()) === 1, `у карточки ${i} нет ссылки «Открыть заметку»`);
      check((await link.textContent()).trim() === 'Открыть заметку →', `неверный текст ссылки заметки у карточки ${i}`);
      check(
        (await link.getAttribute('href')) === `/notes/${noteId}/edit`,
        `ссылка заметки у карточки ${i} ведёт не на /notes/${noteId}/edit`,
      );
      const scoreText = (await card.locator('.review__score').textContent()).replace(/\s+/g, ' ').trim();
      check(scoreText === score, `личная оценка карточки ${i}: «${scoreText}», ожидалось «${score}»`);
      check((await card.locator('.btn--line.btn--sm').count()) === 0, `у карточки с заметкой ${i} есть «Добавить заметку»`);
    }
    const sunsetCard = watchedCards.nth(4);
    check((await sunsetCard.locator('.review__score').count()) === 0, 'у «Перед закатом» показана личная оценка');
    check((await sunsetCard.locator('.film-entry__link').count()) === 0, 'у «Перед закатом» есть ссылка заметки');
    const addNote = sunsetCard.locator('.btn--line.btn--sm');
    check((await addNote.count()) === 1, 'у «Перед закатом» нет «Добавить заметку»');
    check((await addNote.textContent()).trim() === 'Добавить заметку', 'неверный текст «Добавить заметку»');
    check(
      (await addNote.getAttribute('href')) === '/notes/new?film=sunset',
      `«Добавить заметку» ведёт не на /notes/new?film=sunset: ${await addNote.getAttribute('href')}`,
    );
    const metas = (await page.locator('.film-entry__meta').allTextContents()).map((t) => t.trim());
    check(metas[0] === '1995 · драма · ★ 4,6', `мета первой карточки: ${metas[0]}`);
    check(metas[4] === '2004 · драма · ★ 4,4', `мета пятой карточки: ${metas[4]}`);
    const watchedHeights = await watchedCards.evaluateAll((cards) =>
      cards.map((card) => {
        const height = card.getBoundingClientRect().height;
        const foot = card.querySelector('.film-entry__foot');
        const prev = foot.style.display;
        foot.style.display = 'none';
        const withoutFoot = card.getBoundingClientRect().height;
        foot.style.display = prev;
        return { height, withoutFoot };
      }),
    );
    for (const { height, withoutFoot } of watchedHeights) {
      check(height <= 95, `высота карточки /watched больше 95 px: ${height}`);
      check(
        Math.abs(height - withoutFoot) < 0.5,
        `действие увеличивает высоту карточки /watched: ${height} против ${withoutFoot}`,
      );
    }

    await watchedCards.nth(0).locator('.film-entry__link').click();
    await page.waitForURL((url) => url.pathname === '/notes/note-sunrise/edit', { timeout: 5000 });
    await page.goto(`${baseUrl}/watched`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.film-entry--compact', { timeout: 10000 });
    await page.locator('.btn--line.btn--sm', { hasText: 'Добавить заметку' }).click();
    await page.waitForURL(
      (url) => url.pathname === '/notes/new' && url.searchParams.get('film') === 'sunset',
      { timeout: 5000 },
    );
    await page.goto(`${baseUrl}/watched`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.film-entry--compact', { timeout: 10000 });
    await page.locator('.film-entry__main').first().click();
    await page.waitForURL((url) => url.pathname === '/films/sunrise', { timeout: 5000 });
    await resetDemo(page);
  });

  await runBehavior(browser, baseUrl, allViolations, 'хочу посмотреть: список, «Убрать» и пустое состояние', async (page) => {
    await resetDemo(page);
    await page.goto(`${baseUrl}/watchlist`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.film-entry--compact', { timeout: 10000 });
    check((await page.locator('.topbar').count()) === 0, 'на /watchlist осталась .topbar');
    check(
      (await page.locator('.actionbar__title').textContent()).trim() === 'Хочу посмотреть',
      'на /watchlist нет заголовка «Хочу посмотреть»',
    );
    check(
      (await page.locator('.tab.is-active').textContent()).trim() === 'Моя полка',
      'на /watchlist не активна вкладка «Моя полка»',
    );
    const watchlistTitles = (await page.locator('.film-entry__title').allTextContents()).map((t) => t.trim());
    check(
      JSON.stringify(watchlistTitles) ===
        JSON.stringify(['Перед полуночью', 'Смерть ей к лицу', 'Зодиак', 'Соучастник']),
      `неверный порядок «Хочу посмотреть»: ${JSON.stringify(watchlistTitles)}`,
    );
    const watchCards = page.locator('.film-entry--compact');
    check((await watchCards.count()) === 4, 'на /watchlist не 4 карточки');
    check((await page.locator('.text-action').count()) === 4, 'на /watchlist не у каждой карточки есть «Убрать»');
    const removeTexts = (await page.locator('.text-action').allTextContents()).map((t) => t.trim());
    check(removeTexts.every((t) => t === 'Убрать'), `неверные подписи удаления: ${JSON.stringify(removeTexts)}`);
    const watchMetas = (await page.locator('.film-entry__meta').allTextContents()).map((t) => t.trim());
    check(watchMetas[0] === '2013 · драма · ★ 4,2', `мета первой карточки списка: ${watchMetas[0]}`);
    check(watchMetas[1] === '1992 · комедия · ★ 3,8', `мета второй карточки списка: ${watchMetas[1]}`);
    const watchHeights = await watchCards.evaluateAll((cards) =>
      cards.map((card) => {
        const height = card.getBoundingClientRect().height;
        const foot = card.querySelector('.film-entry__foot');
        const prev = foot.style.display;
        foot.style.display = 'none';
        const withoutFoot = card.getBoundingClientRect().height;
        foot.style.display = prev;
        return { height, withoutFoot };
      }),
    );
    for (const { height, withoutFoot } of watchHeights) {
      check(height <= 95, `высота карточки /watchlist больше 95 px: ${height}`);
      check(
        Math.abs(height - withoutFoot) < 0.5,
        `действие увеличивает высоту карточки /watchlist: ${height} против ${withoutFoot}`,
      );
    }

    await watchCards.nth(0).locator('.text-action').click();
    await page.waitForFunction(() => document.querySelectorAll('.film-entry--compact').length === 3, null, {
      timeout: 5000,
    });
    let data = await demoData(page);
    check(
      !data.watchlist_items.some((w) => w.user_id === 'maria' && w.film_id === 'before-midnight'),
      '«Убрать» не удалил запись из watchlist_items',
    );
    await page.reload({ waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.film-entry--compact', { timeout: 10000 });
    const afterReload = (await page.locator('.film-entry__title').allTextContents()).map((t) => t.trim());
    check(
      JSON.stringify(afterReload) === JSON.stringify(['Смерть ей к лицу', 'Зодиак', 'Соучастник']),
      `удаление не сохранилось после перезагрузки: ${JSON.stringify(afterReload)}`,
    );
    for (const remaining of [3, 2, 1]) {
      await page.locator('.text-action').first().click();
      await page.waitForFunction(
        (count) => document.querySelectorAll('.film-entry--compact').length === count,
        remaining - 1,
        { timeout: 5000 },
      );
    }
    await page.waitForSelector('.empty-state', { timeout: 5000 });
    check((await page.locator('.empty-state__title').textContent()).trim() === 'Пока пусто', 'нет заголовка пустого watchlist');
    check(
      (await page.locator('.empty-state__text').textContent()).includes(
        'Отложите фильм, чтобы вернуться к нему позже. Он появится в этом списке.',
      ),
      'нет пояснения пустого watchlist',
    );
    const emptyLink = page.locator('.empty-state a');
    check((await emptyLink.getAttribute('href')) === '/films', 'ссылка пустого watchlist ведёт не на /films');
    check((await emptyLink.textContent()).trim() === 'Найти фильм', 'неверный текст ссылки пустого watchlist');
    await emptyLink.click();
    await page.waitForURL((url) => url.pathname === '/films', { timeout: 5000 });
    await resetDemo(page);
  });

  await runBehavior(browser, baseUrl, allViolations, 'просмотренные: пустое состояние, заглушка постера, «Назад» и переходы', async (page) => {
    await resetDemo(page);
    await page.evaluate(() => {
      const state = JSON.parse(localStorage.getItem('anoir.demo.v1'));
      state.data.film_notes = state.data.film_notes.filter((note) => note.user_id !== 'maria');
      state.data.film_watches = state.data.film_watches.filter((watch) => watch.user_id !== 'maria');
      state.data.club_watches = state.data.club_watches.filter((watch) => watch.user_id !== 'maria');
      localStorage.setItem('anoir.demo.v1', JSON.stringify(state));
    });
    await page.goto(`${baseUrl}/watched`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.empty-state', { timeout: 10000 });
    check((await page.locator('.empty-state__title').textContent()).trim() === 'Пока пусто', 'нет заголовка пустых просмотренных');
    check(
      (await page.locator('.empty-state__text').textContent()).includes(
        'Здесь появятся фильмы, о которых вы написали заметку или отметили просмотр в клубе.',
      ),
      'нет пояснения пустых просмотренных',
    );
    const emptyWatchedLink = page.locator('.empty-state a');
    check((await emptyWatchedLink.getAttribute('href')) === '/films', 'ссылка пустых просмотренных ведёт не на /films');
    check((await emptyWatchedLink.textContent()).trim() === 'Найти фильм', 'неверный текст ссылки пустых просмотренных');

    await resetDemo(page);
    await page.evaluate(() => {
      const state = JSON.parse(localStorage.getItem('anoir.demo.v1'));
      state.data.films.find((film) => film.id === 'sunrise').poster_url = '';
      localStorage.setItem('anoir.demo.v1', JSON.stringify(state));
    });
    await page.goto(`${baseUrl}/watched`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.film-entry--compact', { timeout: 10000 });
    const fallback = page.locator('.film-entry__poster.poster-fallback');
    check((await fallback.count()) === 1, 'пустой poster_url не показал заглушку в списке');
    const fallbackBox = await fallback.boundingBox();
    check(
      fallbackBox && Math.abs(fallbackBox.width - 46) < 0.6 && Math.abs(fallbackBox.height - 69) < 0.6,
      `заглушка постера не 46×69: ${JSON.stringify(fallbackBox)}`,
    );

    await resetDemo(page);
    await page.goto(`${baseUrl}/watched`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.film-entry--compact', { timeout: 10000 });
    await page.locator('.back').click();
    await page.waitForURL((url) => url.pathname === '/', { timeout: 5000 });
    await page.goto(`${baseUrl}/watchlist`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.film-entry--compact', { timeout: 10000 });
    await page.locator('.back').click();
    await page.waitForURL((url) => url.pathname === '/', { timeout: 5000 });

    // «Посмотрел» переносит фильм из watchlist в watched без заметки.
    await page.goto(`${baseUrl}/films/before-midnight`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.film-hero__title', { timeout: 10000 });
    await page.getByRole('button', { name: 'Посмотрел' }).click();
    await page.waitForFunction(
      () => document.querySelector('.film-actions__pair button:last-child')?.getAttribute('aria-pressed') === 'true',
      null,
      { timeout: 5000 },
    );
    await page.goto(`${baseUrl}/watchlist`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.film-entry--compact', { timeout: 10000 });
    const watchlistAfter = (await page.locator('.film-entry__title').allTextContents()).map((t) => t.trim());
    check(!watchlistAfter.includes('Перед полуночью'), 'фильм остался в /watchlist после отметки «Посмотрел»');
    await page.goto(`${baseUrl}/watched`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.film-entry--compact', { timeout: 10000 });
    const movedCard = page.locator('.film-entry--compact').filter({ hasText: 'Перед полуночью' });
    check((await movedCard.count()) === 1, 'фильм не появился в /watched после отметки «Посмотрел»');
    const movedAdd = movedCard.locator('.btn--line.btn--sm');
    check((await movedAdd.count()) === 1, 'у фильма без заметки нет «Добавить заметку» в /watched');
    check(
      (await movedAdd.getAttribute('href')) === '/notes/new?film=before-midnight',
      '«Добавить заметку» у фильма после «Посмотрел» ведёт не на /notes/new?film=before-midnight',
    );
    check((await movedCard.locator('.film-entry__link').count()) === 0, 'у фильма без заметки есть ссылка заметки');
    await resetDemo(page);
  });
  await runBehavior(browser, baseUrl, allViolations, 'полка: блоки, карточки, ссылки и метки', async (page) => {
    await resetDemo(page);
    const lastSeenBefore = await page.evaluate(() =>
      JSON.parse(localStorage.getItem('anoir.demo.v1')).data.playlist_follows.map(
        (f) => [f.playlist_id, f.last_seen_at],
      ),
    );
    await page.goto(`${baseUrl}/`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.page-head h1', { timeout: 10000 });
    check((await page.locator('.page-head h1').textContent()).trim() === 'Моя полка', 'на / нет заголовка «Моя полка»');
    check((await page.locator('.topbar').count()) === 1, 'на / нет .topbar');
    check((await page.locator('.topbar .brand').count()) === 1, 'на / нет бренда');
    check(
      (await page.locator('.topbar .iconbtn[aria-label="Профиль"]').count()) === 1,
      'на / нет кнопки профиля',
    );
    check(
      (await page.locator('.tab.is-active').textContent()).trim() === 'Моя полка',
      'на / не активна вкладка «Моя полка»',
    );
    check((await page.locator('.tabbar .tab').count()) === 3, 'на / нет нижней панели из трёх вкладок');

    const titles = (await page.locator('main .block > .section-head .section-title').allTextContents()).map(
      (t) => t.trim(),
    );
    check(
      JSON.stringify(titles) ===
        JSON.stringify([
          'Заметки',
          'Хочу посмотреть',
          'Подборки',
          'Мои плейлисты',
          'Чужие плейлисты',
          'Клубы',
          'Просмотренные',
        ]),
      `неверный порядок блоков полки: ${JSON.stringify(titles)}`,
    );
    check((await page.locator('main button').count()) === 0, 'на полке есть кнопки');
    const shelfText = await page.locator('main').textContent();
    for (const forbidden of ['＋ Новая заметка', '＋ Создать']) {
      check(!shelfText.includes(forbidden), `на полке есть «${forbidden}»`);
    }

    const section = (id) => page.locator(`section[aria-labelledby="${id}"]`);
    const headerLinks = [
      ['notes-title', '/notes', 'Все заметки →'],
      ['watchlist-title', '/watchlist', 'Весь список →'],
      ['collections-title', '/films', 'Все →'],
      ['playlists-title', '/playlists', 'Все плейлисты →'],
      ['foreign-playlists-title', '/films?type=playlists', 'Все →'],
      ['clubs-title', '/films', 'Все →'],
      ['watched-title', '/watched', 'Все →'],
    ];
    for (const [id, href, text] of headerLinks) {
      const link = section(id).locator('.section-head .link-more');
      check((await link.count()) === 1, `в блоке ${id} нет .link-more`);
      check((await link.getAttribute('href')) === href, `ссылка блока ${id} ведёт не на ${href}`);
      check((await link.textContent()).trim() === text, `неверный текст ссылки блока ${id}`);
    }

    // Заметки.
    const notes = section('notes-title');
    check((await notes.locator('.note-card').count()) === 3, 'на полке не 3 заметки');
    const noteHrefs = await notes
      .locator('.note-card')
      .evaluateAll((els) => els.map((el) => el.getAttribute('href')));
    check(
      JSON.stringify(noteHrefs) ===
        JSON.stringify([
          '/notes/note-sunrise/edit',
          '/notes/note-after-midnight/edit',
          '/notes/note-drive/edit',
        ]),
      `неверные ссылки заметок: ${JSON.stringify(noteHrefs)}`,
    );
    const noteTitles = (await notes.locator('.note-card h3').allTextContents()).map((t) => t.trim());
    check(
      JSON.stringify(noteTitles) === JSON.stringify(['Перед рассветом', 'После полуночи', 'Драйв']),
      `неверные названия заметок: ${JSON.stringify(noteTitles)}`,
    );
    const noteMetas = (await notes.locator('.note-card .meta').allTextContents()).map((t) => t.trim());
    check(
      JSON.stringify(noteMetas) === JSON.stringify(['12 дек · ★ 4,5', '8 дек · ★ 4,0', '3 дек · ★ 5,0']),
      `неверные метаданные заметок: ${JSON.stringify(noteMetas)}`,
    );
    const noteTexts = (await notes.locator('.note-card__text').allTextContents()).map((t) => t.trim());
    check(
      JSON.stringify(noteTexts) ===
        JSON.stringify([
          'Тихий разговор о том, что не сказано вслух.',
          'Атмосфера держит, но финал хочется обсудить.',
          'Музыка и молчание героя работают сильнее слов.',
        ]),
      `неверные тексты заметок: ${JSON.stringify(noteTexts)}`,
    );

    // Хочу посмотреть.
    const watchlist = section('watchlist-title');
    check((await watchlist.locator('.film-list__item').count()) === 4, 'в «Хочу посмотреть» не 4 фильма');
    const watchlistTitles = (await watchlist.locator('.film-list__title').allTextContents()).map((t) =>
      t.trim(),
    );
    check(
      JSON.stringify(watchlistTitles) ===
        JSON.stringify(['Перед полуночью', 'Смерть ей к лицу', 'Зодиак', 'Соучастник']),
      `неверные фильмы «Хочу посмотреть»: ${JSON.stringify(watchlistTitles)}`,
    );
    const watchlistMetas = (await watchlist.locator('.film-list__meta').allTextContents()).map((t) =>
      t.trim(),
    );
    check(
      JSON.stringify(watchlistMetas) ===
        JSON.stringify([
          '2013 · драма · ★ 4,2',
          '1992 · комедия · ★ 3,8',
          '2007 · детектив · ★ 3,9',
          '2004 · триллер · ★ 4,0',
        ]),
      `неверные метаданные «Хочу посмотреть»: ${JSON.stringify(watchlistMetas)}`,
    );
    const watchlistHrefs = await watchlist
      .locator('.film-list__item')
      .evaluateAll((els) => els.map((el) => el.getAttribute('href')));
    check(
      JSON.stringify(watchlistHrefs) ===
        JSON.stringify([
          '/films/before-midnight',
          '/films/death',
          '/films/zodiac',
          '/films/collateral',
        ]),
      `неверные ссылки «Хочу посмотреть»: ${JSON.stringify(watchlistHrefs)}`,
    );

    // Подборки.
    const collections = section('collections-title');
    check((await collections.locator('.mini').count()) === 2, 'в «Подборках» не 2 карточки');
    const night = collections.locator('.mini').filter({ hasText: 'Ночь города' });
    const quiet = collections.locator('.mini').filter({ hasText: 'Тихие финалы' });
    check((await night.getAttribute('href')) === '/p/night-city', '«Ночь города» ведёт не на /p/night-city');
    check((await quiet.getAttribute('href')) === '/p/quiet-endings', '«Тихие финалы» ведут не на /p/quiet-endings');
    check((await night.locator('.mini__title b').textContent()).trim() === '01', 'у «Ночи города» не номер 01');
    check((await quiet.locator('.mini__title b').textContent()).trim() === '02', 'у «Тихих финалов» не номер 02');
    check((await night.locator('.mini__meta').textContent()).trim() === 'Ведущий · Ануар', 'неверная подпись ведущего подборки');
    check((await night.locator('.mini__count').textContent()).trim() === '4 фильма', 'неверное число фильмов подборки');
    check((await night.locator('.new-mark.mini__new').count()) === 1, 'у «Ночи города» нет метки новых');
    check(
      (await night.locator('.new-mark.mini__new').textContent()).trim() === '2 новых фильма',
      'у «Ночи города» неверная метка новых',
    );
    check((await quiet.locator('.new-mark').count()) === 0, 'у «Тихих финалов» есть метка новых');

    // Мои плейлисты.
    const own = section('playlists-title');
    check((await own.locator('.playlist').count()) === 3, 'в «Моих плейлистах» не 3 карточки');
    check((await own.locator('.playlist--foreign').count()) === 0, 'свой плейлист помечен чужим');
    const ownMetas = (await own.locator('.playlist em').allTextContents()).map((t) => t.trim());
    check(
      JSON.stringify(ownMetas) ===
        JSON.stringify([
          '3 фильма · приватный',
          '4 фильма · приватный',
          '4 фильма · публичный',
        ]),
      `неверные метаданные своих плейлистов: ${JSON.stringify(ownMetas)}`,
    );
    const ownHrefs = await own
      .locator('.playlist')
      .evaluateAll((els) => els.map((el) => el.getAttribute('href')));
    check(
      JSON.stringify(ownHrefs) ===
        JSON.stringify(['/p/vechernee-kino', '/p/poezdka-za-gorod', '/p/nochnye-goroda']),
      `неверные ссылки своих плейлистов: ${JSON.stringify(ownHrefs)}`,
    );

    // Чужие плейлисты.
    const foreign = section('foreign-playlists-title');
    check((await foreign.locator('.playlist--foreign').count()) === 1, 'в «Чужих плейлистах» не 1 карточка');
    const foreignCard = foreign.locator('.playlist--foreign');
    check((await foreignCard.getAttribute('href')) === '/p/doroga-domoy', '«Дорога домой» ведёт не на /p/doroga-domoy');
    check(
      (await foreignCard.locator('em').textContent()).trim() === 'Павел · 4 фильма · 1 новый фильм',
      'неверная мета «Дороги домой»',
    );

    // Клубы.
    const clubs = section('clubs-title');
    check((await clubs.locator('.club-card').count()) === 1, 'в «Клубах» не 1 карточка');
    const club = clubs.locator('.club-card');
    check((await club.getAttribute('href')) === '/club/kino-club', 'клуб ведёт не на /club/kino-club');
    check((await club.locator('.club-card__title').textContent()).trim() === 'Киноклуб', 'неверное название клуба');
    check((await club.locator('.club-card__eyebrow').textContent()).trim() === 'Идёт показ', 'неверный статус клуба');
    check((await club.locator('.deadline').textContent()).trim() === 'Осталось 14 дней', 'неверный дедлайн клуба');
    check(
      (await club.locator('.club-card__meta').textContent()).trim() ===
        'Ведущий: Ануар Тлегенов · фильм «После полуночи»',
      'неверная подпись клуба',
    );
    check((await club.locator('.club-card__marked b').textContent()).trim() === '128', 'неверное число добавивших');
    check(
      (await club.locator('.club-card__marked').getAttribute('aria-label')) === 'Добавили: 128',
      'неверный aria-label числа добавивших',
    );
    check((await club.locator('.club-card__go').textContent()).trim() === 'Открыть клуб →', 'неверная ссылка клуба');

    // Просмотренные.
    const watched = section('watched-title');
    check((await watched.locator('.film-list__item').count()) === 5, 'в «Просмотренных» не 5 фильмов');
    const watchedTitles = (await watched.locator('.film-list__title').allTextContents()).map((t) => t.trim());
    check(
      JSON.stringify(watchedTitles) ===
        JSON.stringify(['Перед рассветом', 'После полуночи', 'Драйв', 'Семь', 'Перед закатом']),
      `неверные «Просмотренные»: ${JSON.stringify(watchedTitles)}`,
    );
    const watchedMetas = (await watched.locator('.film-list__meta').allTextContents()).map((t) =>
      t.trim(),
    );
    check(
      JSON.stringify(watchedMetas) ===
        JSON.stringify([
          '1995 · драма · ★ 4,6',
          '1991 · драма · ★ 4,1',
          '2011 · криминал · ★ 4,3',
          '1995 · триллер · ★ 4,2',
          '2004 · драма · ★ 4,4',
        ]),
      `неверные метаданные «Просмотренных»: ${JSON.stringify(watchedMetas)}`,
    );
    const watchedHrefs = await watched
      .locator('.film-list__item')
      .evaluateAll((els) => els.map((el) => el.getAttribute('href')));
    check(
      JSON.stringify(watchedHrefs) ===
        JSON.stringify([
          '/films/sunrise',
          '/films/after-midnight',
          '/films/drive',
          '/films/seven',
          '/films/sunset',
        ]),
      `неверные ссылки «Просмотренных»: ${JSON.stringify(watchedHrefs)}`,
    );

    const lastSeenAfter = await page.evaluate(() =>
      JSON.parse(localStorage.getItem('anoir.demo.v1')).data.playlist_follows.map(
        (f) => [f.playlist_id, f.last_seen_at],
      ),
    );
    check(
      JSON.stringify(lastSeenBefore) === JSON.stringify(lastSeenAfter),
      'открытие полки изменило last_seen_at отслеживаний',
    );
  });

  await runBehavior(browser, baseUrl, allViolations, 'полка: переходы по карточкам', async (page) => {
    const cases = [
      ['section[aria-labelledby="notes-title"] .note-card', 'Перед рассветом', '/notes/note-sunrise/edit'],
      ['section[aria-labelledby="watchlist-title"] .film-list__item', 'Перед полуночью', '/films/before-midnight'],
      ['section[aria-labelledby="collections-title"] .mini', 'Ночь города', '/p/night-city'],
      ['section[aria-labelledby="playlists-title"] .playlist', 'Вечернее кино', '/p/vechernee-kino'],
      ['section[aria-labelledby="foreign-playlists-title"] .playlist--foreign', 'Дорога домой', '/p/doroga-domoy'],
      ['section[aria-labelledby="clubs-title"] .club-card', 'Киноклуб', '/club/kino-club'],
      ['section[aria-labelledby="watched-title"] .film-list__item', 'Перед рассветом', '/films/sunrise'],
    ];
    await resetDemo(page);
    for (const [selector, text, expected] of cases) {
      await page.goto(`${baseUrl}/`, { waitUntil: 'networkidle', timeout: 30000 });
      await page.waitForSelector(selector, { timeout: 10000 });
      await page.locator(selector).filter({ hasText: text }).first().click();
      await page.waitForURL((url) => url.pathname === expected, { timeout: 5000 });
      check(new URL(page.url()).pathname === expected, `карточка «${text}» ведёт не на ${expected}`);
    }
  });

  await runBehavior(browser, baseUrl, allViolations, 'полка: лимиты, пустые блоки и заглушки', async (page) => {
    await resetDemo(page);
    await page.evaluate(() => {
      const state = JSON.parse(localStorage.getItem('anoir.demo.v1'));
      const template = state.data.film_notes.find((note) => note.id === 'note-sunrise');
      for (let i = 1; i <= 3; i += 1) {
        state.data.film_notes.push({
          ...template,
          id: `note-shelf-${i}`,
          film_id: i % 2 === 0 ? 'sunrise' : 'drive',
          watched_on: '2026-12-25',
          text: `Заметка полки ${i}`,
          is_published: false,
        });
      }
      for (const [index, filmId] of ['sunrise', 'seven', 'sunset', 'zodiac', 'death', 'collateral'].entries()) {
        state.data.watchlist_items.push({
          user_id: 'maria',
          film_id: filmId,
          created_at: `2026-12-25T1${index}:00:00Z`,
        });
      }
      localStorage.setItem('anoir.demo.v1', JSON.stringify(state));
    });
    await page.goto(`${baseUrl}/`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.note-card', { timeout: 10000 });
    check((await page.locator('.note-card').count()) === 3, 'полка показывает больше 3 заметок');
    check(
      (await page.locator('section[aria-labelledby="watchlist-title"] .film-list__item').count()) === 5,
      'полка показывает больше 5 фильмов «Хочу посмотреть»',
    );
    check(
      (await page.locator('section[aria-labelledby="watched-title"] .film-list__item').count()) === 5,
      'полка показывает больше 5 «Просмотренных»',
    );

    // Пустые блоки: очищаем данные Марии и её плейлисты/подборки.
    await resetDemo(page);
    await page.evaluate(() => {
      const state = JSON.parse(localStorage.getItem('anoir.demo.v1'));
      const data = state.data;
      data.film_notes = data.film_notes.filter((note) => note.user_id !== 'maria');
      data.watchlist_items = data.watchlist_items.filter((item) => item.user_id !== 'maria');
      data.film_watches = data.film_watches.filter((watch) => watch.user_id !== 'maria');
      data.club_watches = data.club_watches.filter((watch) => watch.user_id !== 'maria');
      data.playlist_follows = data.playlist_follows.filter((follow) => follow.user_id !== 'maria');
      data.club_follows = data.club_follows.filter((follow) => follow.user_id !== 'maria');
      data.influencer_follows = data.influencer_follows.filter((follow) => follow.user_id !== 'maria');
      data.playlists = data.playlists.filter(
        (playlist) => playlist.owner_id !== 'maria' && playlist.kind !== 'curated',
      );
      localStorage.setItem('anoir.demo.v1', JSON.stringify(state));
    });
    await page.goto(`${baseUrl}/`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.empty-state', { timeout: 10000 });
    check((await page.locator('.empty-state').count()) === 7, 'на пустой полке не 7 .empty-state');
    const emptyBlocks = [
      ['notes-title', 'Здесь появятся ваши заметки о просмотрах.', '/notes', 'Открыть заметки'],
      ['watchlist-title', 'Отложите фильм, чтобы вернуться к нему позже.', '/films', 'Найти фильм'],
      [
        'collections-title',
        'Подпишитесь на подборки ведущих, чтобы видеть их здесь.',
        '/films?type=collections',
        'Все подборки',
      ],
      [
        'playlists-title',
        'Создайте первый плейлист в разделе плейлистов.',
        '/playlists',
        'Все плейлисты',
      ],
      [
        'foreign-playlists-title',
        'Добавьте к себе публичный плейлист, чтобы следить за новыми фильмами.',
        '/films?type=playlists',
        'Найти плейлисты',
      ],
      [
        'clubs-title',
        'Подпишитесь на клуб, чтобы видеть его на полке.',
        '/films?type=clubs',
        'Все клубы',
      ],
      [
        'watched-title',
        'Здесь появятся фильмы, о которых вы написали заметку или отметили просмотр.',
        '/watched',
        'Все просмотренные',
      ],
    ];
    for (const [id, text, href, action] of emptyBlocks) {
      const block = page.locator(`section[aria-labelledby="${id}"]`);
      check((await block.locator('.empty-state').count()) === 1, `в пустом блоке ${id} не одно состояние`);
      check(
        (await block.locator('.empty-state__title').textContent()).trim() === 'Пока пусто',
        `в пустом блоке ${id} нет заголовка «Пока пусто»`,
      );
      check(
        (await block.locator('.empty-state__text').textContent()).trim() === text,
        `в пустом блоке ${id} неверное пояснение`,
      );
      const link = block.locator('.empty-state a');
      check((await link.count()) === 1, `в пустом блоке ${id} не одна ссылка-действие`);
      check((await link.getAttribute('href')) === href, `в пустом блоке ${id} ссылка ведёт не на ${href}`);
      check((await link.textContent()).trim() === action, `в пустом блоке ${id} неверный текст действия`);
    }

    // Заглушка постера при пустом poster_url.
    await resetDemo(page);
    await page.evaluate(() => {
      const state = JSON.parse(localStorage.getItem('anoir.demo.v1'));
      state.data.films.find((film) => film.id === 'sunrise').poster_url = '';
      state.data.films.find((film) => film.id === 'before-midnight').poster_url = '';
      localStorage.setItem('anoir.demo.v1', JSON.stringify(state));
    });
    await page.goto(`${baseUrl}/`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.note-card__poster.poster-fallback', { timeout: 10000 });
    const notesFallback = page.locator('section[aria-labelledby="notes-title"] .note-card__poster.poster-fallback');
    check((await notesFallback.count()) === 1, 'пустой poster_url не показал заглушку в заметке');
    const notesBox = await notesFallback.first().boundingBox();
    check(
      notesBox && Math.abs(notesBox.width - 46) < 0.6 && Math.abs(notesBox.height - 69) < 0.6,
      `заглушка заметки не 46×69: ${JSON.stringify(notesBox)}`,
    );
    const firstNote = page
      .locator('section[aria-labelledby="notes-title"] .note-card')
      .filter({ hasText: 'Перед рассветом' });
    check(
      (await firstNote.locator('img').count()) === 0,
      'при пустом poster_url в заметке остался img',
    );
    const watchedFallback = page.locator(
      'section[aria-labelledby="watched-title"] .film-list__poster.poster-fallback',
    );
    check((await watchedFallback.count()) === 1, 'пустой poster_url не показал заглушку в «Просмотренных»');
    check(
      (await page.locator('section[aria-labelledby="watchlist-title"] .film-list__poster.poster-fallback').count()) === 1,
      'пустой poster_url не показал заглушку в «Хочу посмотреть»',
    );
    await resetDemo(page);
  });

  await runBehavior(browser, baseUrl, allViolations, 'плейлисты: список, особые карточки и пустое состояние', async (page) => {
    await resetDemo(page);
    await page.goto(`${baseUrl}/playlists`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.pl-item', { timeout: 10000 });
    check((await page.locator('.topbar').count()) === 0, 'на /playlists осталась .topbar');
    check(
      (await page.locator('.actionbar__title').textContent()).trim() === 'Мои плейлисты',
      'на /playlists нет заголовка «Мои плейлисты»',
    );
    check(
      (await page.locator('.tab.is-active').textContent()).trim() === 'Моя полка',
      'на /playlists не активна вкладка «Моя полка»',
    );
    const special = page.locator('.special-card');
    check((await special.count()) === 2, 'на /playlists не 2 особые карточки');
    const specialTitles = (await page.locator('.special-card__title').allTextContents()).map((t) => t.trim());
    check(
      JSON.stringify(specialTitles) === JSON.stringify(['Просмотренные', 'Хочу посмотреть']),
      `неверные особые карточки: ${JSON.stringify(specialTitles)}`,
    );
    check((await special.nth(0).getAttribute('href')) === '/watched', '«Просмотренные» ведут не на /watched');
    check((await special.nth(1).getAttribute('href')) === '/watchlist', '«Хочу посмотреть» ведут не на /watchlist');
    check(
      (await special.nth(0).locator('.special-card__meta').textContent()).trim().startsWith('5 фильмов'),
      'счётчик «Просмотренных» не 5',
    );
    check(
      (await special.nth(1).locator('.special-card__meta').textContent()).trim().startsWith('4 фильма'),
      'счётчик «Хочу посмотреть» не 4',
    );
    check((await page.locator('.section-head .meta').textContent()).trim() === '3 плейлиста', 'неверный счётчик плейлистов');
    check((await page.locator('.pl-item').count()) === 3, 'на /playlists не 3 плейлиста');
    const plTitles = (await page.locator('.pl-item__title').allTextContents()).map((t) => t.trim());
    check(
      JSON.stringify(plTitles) === JSON.stringify(['Вечернее кино', 'Поездка за город', 'Ночные города']),
      `неверные плейлисты: ${JSON.stringify(plTitles)}`,
    );
    const plMetas = (await page.locator('.pl-item__meta').allTextContents()).map((t) => t.trim());
    check(
      JSON.stringify(plMetas) === JSON.stringify(['3 фильма', '4 фильма', '4 фильма']),
      `неверные счётчики плейлистов: ${JSON.stringify(plMetas)}`,
    );
    const plBadges = (await page.locator('.pl-item .vis-badge').allTextContents()).map((t) => t.trim());
    check(
      JSON.stringify(plBadges) === JSON.stringify(['Приватный', 'Приватный', 'Публичный']),
      `неверные бейджи видимости: ${JSON.stringify(plBadges)}`,
    );
    check((await page.locator('.pl-item__main img.pl-item__cover').count()) === 3, 'у плейлистов нет обложек');
    const plHrefs = await page.locator('.pl-item__main').evaluateAll((els) => els.map((el) => el.getAttribute('href')));
    check(
      JSON.stringify(plHrefs) ===
        JSON.stringify(['/p/vechernee-kino', '/p/poezdka-za-gorod', '/p/nochnye-goroda']),
      `неверные ссылки плейлистов: ${JSON.stringify(plHrefs)}`,
    );
    const editLinks = page.locator('.pl-item__edit');
    check((await editLinks.count()) === 3, 'у плейлистов нет ссылки-карандаша');
    check(
      (await editLinks.nth(0).getAttribute('aria-label')) === 'Редактировать плейлист «Вечернее кино»',
      'неверный aria-label карандаша',
    );
    check(
      (await editLinks.nth(0).getAttribute('href')) === '/playlists/vechernee-kino/edit',
      'карандаш ведёт не на /playlists/vechernee-kino/edit',
    );
    check((await editLinks.nth(0).getAttribute('title')) === 'Редактировать', 'неверный title карандаша');
    const createLink = page.locator('main a.btn', { hasText: '＋ Создать' });
    check((await createLink.count()) === 1, 'нет кнопки «＋ Создать»');
    check((await createLink.getAttribute('href')) === '/playlists/new', '«＋ Создать» ведёт не на /playlists/new');
    check((await createLink.getAttribute('class')).includes('btn--line'), '«＋ Создать» не .btn--line');
    await createLink.click();
    await page.waitForURL((url) => url.pathname === '/playlists/new', { timeout: 5000 });

    await page.goto(`${baseUrl}/playlists`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.pl-item', { timeout: 10000 });
    await page.locator('.pl-item__main').first().click();
    await page.waitForURL((url) => url.pathname === '/p/vechernee-kino', { timeout: 5000 });

    // Пустой список.
    await resetDemo(page);
    await page.evaluate(() => {
      const state = JSON.parse(localStorage.getItem('anoir.demo.v1'));
      state.data.playlists = state.data.playlists.filter(
        (playlist) => !(playlist.kind === 'user' && playlist.owner_id === 'maria'),
      );
      state.data.playlist_items = state.data.playlist_items.filter(
        (item) => !['vechernee-kino', 'poezdka-za-gorod', 'nochnye-goroda'].includes(item.playlist_id),
      );
      localStorage.setItem('anoir.demo.v1', JSON.stringify(state));
    });
    await page.goto(`${baseUrl}/playlists`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.empty-state', { timeout: 10000 });
    check((await page.locator('.special-card').count()) === 2, 'в пустом списке пропали особые карточки');
    check((await page.locator('.pl-item').count()) === 0, 'в пустом списке остались плейлисты');
    check((await page.locator('.empty-state__title').textContent()).trim() === 'Плейлистов пока нет', 'нет заголовка пустого списка');
    check(
      (await page.locator('.empty-state__text').textContent()).includes('Особые списки выше считаются отдельно.'),
      'нет пояснения пустого списка',
    );
    const emptyCreate = page.locator('.empty-state a');
    check((await emptyCreate.getAttribute('href')) === '/playlists/new', 'пустое состояние ведёт не на /playlists/new');
    check((await emptyCreate.textContent()).trim() === '＋ Создать', 'неверный текст кнопки пустого списка');
    await resetDemo(page);
  });

  await runBehavior(browser, baseUrl, allViolations, 'плейлист: свой, публичный и не найден', async (page) => {
    await resetDemo(page);
    await page.goto(`${baseUrl}/p/vechernee-kino`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.list-hero__title', { timeout: 10000 });
    check((await page.locator('.topbar').count()) === 0, 'на /p/<id> осталась .topbar');
    check((await page.locator('.actionbar__title').textContent()).trim() === 'Плейлист', 'нет заголовка «Плейлист»');
    check(
      await page.evaluate(() => document.body.classList.contains('list-page')),
      'на <body> нет класса list-page',
    );
    check(
      (await page.locator('.tab.is-active').textContent()).trim() === 'Моя полка',
      'на своём плейлисте не активна вкладка «Моя полка»',
    );
    check(
      (await page.locator('.auth-card__eyebrow').textContent()).trim() === 'Плейлист · приватный',
      'неверная метка приватного плейлиста',
    );
    check((await page.locator('.list-hero__count').textContent()).trim() === '3 фильма', 'неверный счётчик фильмов');
    check((await page.locator('.list-hero__title').textContent()).trim() === 'Вечернее кино', 'неверное название плейлиста');
    check((await page.locator('.list-hero__meta').textContent()).trim() === 'Автор · Мария К.', 'неверный автор');
    check(
      (await page.locator('.list-hero__desc').textContent()).trim() ===
        'Три разговора о том, что не сказано вслух: от рассвета до полуночи.',
      'неверное описание плейлиста',
    );
    check((await page.locator('.list-hero__cover').count()) === 1, 'нет обложки в шапке');
    const filmTitles = (await page.locator('.playlist-film__title').allTextContents()).map((t) => t.trim());
    check(
      JSON.stringify(filmTitles) === JSON.stringify(['Перед рассветом', 'Перед закатом', 'Перед полуночью']),
      `неверный порядок фильмов: ${JSON.stringify(filmTitles)}`,
    );
    const filmHrefs = await page.locator('.playlist-film').evaluateAll((els) => els.map((el) => el.getAttribute('href')));
    check(
      JSON.stringify(filmHrefs) ===
        JSON.stringify(['/films/sunrise', '/films/sunset', '/films/before-midnight']),
      `неверные ссылки фильмов: ${JSON.stringify(filmHrefs)}`,
    );
    const filmMetas = (await page.locator('.playlist-film__meta').allTextContents()).map((t) => t.trim());
    check(
      JSON.stringify(filmMetas) === JSON.stringify(['1995 · драма', '2004 · драма', '2013 · драма']),
      `неверные метаданные фильмов: ${JSON.stringify(filmMetas)}`,
    );
    check((await page.locator('.playlist-film__go').first().textContent()).trim() === '→', 'нет стрелки у фильма');
    const edit = page.locator('.list-actions a.btn--primary');
    check((await edit.getAttribute('href')) === '/playlists/vechernee-kino/edit', 'редактирование ведёт не туда');
    check((await edit.textContent()).trim() === 'Редактировать', 'неверный текст «Редактировать»');
    check((await page.locator('.link-copy__url').textContent()).trim() === '/p/vechernee-kino', 'неверный URL ссылки');
    const copyButton = page.locator('.link-copy button', { hasText: 'Скопировать ссылку' });
    check((await copyButton.count()) === 1, 'нет кнопки «Скопировать ссылку»');
    await copyButton.click();
    const status = page.locator('[role="status"]');
    await status.waitFor({ timeout: 5000 });
    check((await status.textContent()).trim() === 'Ссылка скопирована', 'нет подтверждения копирования');
    check(new URL(page.url()).pathname === '/p/vechernee-kino', 'копирование увело со страницы');
    check((await page.locator('.note-delete').count()) === 1, 'у владельца нет «Удалить плейлист»');
    check((await page.locator('.stack-actions button.is-on').count()) === 0, 'у своего плейлиста есть кнопка следования');

    // Публичный свой плейлист.
    await page.goto(`${baseUrl}/p/nochnye-goroda`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.list-hero__title', { timeout: 10000 });
    check(
      (await page.locator('.auth-card__eyebrow').textContent()).trim() === 'Плейлист · публичный',
      'неверная метка публичного плейлиста',
    );
    check(
      (await page.locator('.tab.is-active').textContent()).trim() === 'Моя полка',
      'на своём публичном плейлисте не активна «Моя полка»',
    );
    check((await page.locator('.list-actions a.btn--primary').count()) === 1, 'у своего публичного плейлиста нет редактирования');

    // Чужой публичный плейлист.
    await resetDemo(page);
    await page.goto(`${baseUrl}/p/doroga-domoy`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.list-hero__title', { timeout: 10000 });
    check(
      (await page.locator('.tab.is-active').textContent()).trim() === 'Картотека',
      'на чужом публичном плейлисте не активна «Картотека»',
    );
    check((await page.locator('.list-hero__title').textContent()).trim() === 'Дорога домой', 'неверное название чужого плейлиста');
    check((await page.locator('.list-hero__meta').textContent()).trim() === 'Автор · Павел', 'неверный автор чужого плейлиста');
    check((await page.locator('.list-hero__count').textContent()).trim() === '4 фильма', 'неверный счётчик чужого плейлиста');
    check((await page.locator('.playlist-film').count()) === 4, 'на странице чужого плейлиста не 4 фильма');
    const followButton = page.locator('.stack-actions button');
    check((await followButton.count()) === 1, 'нет кнопки следования');
    check((await followButton.textContent()).trim() === 'Добавлено · 15', 'неверная подпись «Добавлено · 15»');
    check((await followButton.getAttribute('class')).includes('is-on'), 'у «Добавлено» нет .is-on');
    check((await followButton.getAttribute('aria-pressed')) === 'true', 'у «Добавлено» не aria-pressed=true');
    check((await page.locator('.list-actions a.btn--primary').count()) === 0, 'у чужого плейлиста есть редактирование');
    check((await page.locator('.link-copy').count()) === 0, 'у чужого плейлиста есть блок ссылки');
    check((await page.locator('.note-delete').count()) === 0, 'у чужого плейлиста есть удаление');

    // last_seen_at обновлён, метка новых фильмов на полке исчезла.
    const seen = await page.evaluate(
      () =>
        JSON.parse(localStorage.getItem('anoir.demo.v1')).data.playlist_follows.find(
          (f) => f.user_id === 'maria' && f.playlist_id === 'doroga-domoy',
        ).last_seen_at,
    );
    check(seen === '2026-12-25T09:00:00Z', `last_seen_at не обновлён: ${seen}`);
    await page.goto(`${baseUrl}/`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.page-head h1', { timeout: 10000 });
    const foreignCard = page.locator('section[aria-labelledby="foreign-playlists-title"] .playlist--foreign');
    check(
      (await foreignCard.locator('em').textContent()).trim() === 'Павел · 4 фильма',
      'метка нового фильма не исчезла с полки',
    );

    await page.goto(`${baseUrl}/p/nope`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.empty-state', { timeout: 10000 });
    check((await page.locator('.empty-state__title').textContent()).trim() === 'Плейлист не найден', 'нет «Плейлист не найден»');
    check((await page.locator('.empty-state a').getAttribute('href')) === '/playlists', 'нет ссылки «К плейлистам» на /playlists');
    check((await page.locator('.empty-state a').textContent()).trim() === 'К плейлистам', 'неверный текст «К плейлистам»');
  });

  await runBehavior(browser, baseUrl, allViolations, 'плейлист: подписка, отписка, удаление и пустой плейлист', async (page) => {
    await resetDemo(page);
    await page.goto(`${baseUrl}/p/doroga-domoy`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.stack-actions button', { timeout: 10000 });
    const openUnfollow = async () => {
      await page.locator('.stack-actions button').click();
      await page.waitForSelector('.sheet[role="dialog"][aria-modal="true"]', { timeout: 5000 });
    };
    await openUnfollow();
    check((await page.locator('.sheet__title').textContent()).trim() === 'Перестать следить?', 'неверный заголовок отписки');
    check((await page.locator('.sheet .btn--line').textContent()).trim() === 'Отмена', 'нет «Отмена» в отписке');
    check((await page.locator('.sheet .btn--secondary').textContent()).trim() === 'Перестать следить', 'нет «Перестать следить»');
    await page.locator('.sheet .btn--line').click();
    await page.waitForSelector('.sheet', { state: 'detached', timeout: 5000 });
    check((await page.locator('.stack-actions button').textContent()).trim() === 'Добавлено · 15', 'отмена изменила подписку');
    await openUnfollow();
    await page.locator('.sheet__close').click();
    await page.waitForSelector('.sheet', { state: 'detached', timeout: 5000 });
    await openUnfollow();
    await page.locator('.sheet-scrim').click({ position: { x: 10, y: 10 } });
    await page.waitForSelector('.sheet', { state: 'detached', timeout: 5000 });
    await openUnfollow();
    await page.keyboard.press('Escape');
    await page.waitForSelector('.sheet', { state: 'detached', timeout: 5000 });
    await openUnfollow();
    await page.locator('.sheet .btn--secondary').click();
    await page.waitForSelector('.sheet', { state: 'detached', timeout: 5000 });
    await page.waitForFunction(
      () => document.querySelector('.stack-actions button')?.textContent.trim() === 'Добавить к себе · 14',
      null,
      { timeout: 5000 },
    );
    let followButton = page.locator('.stack-actions button');
    check((await followButton.getAttribute('aria-pressed')) === 'false', 'после отписки не aria-pressed=false');
    check(!(await followButton.getAttribute('class')).includes('is-on'), 'после отписки осталось .is-on');
    let data = await demoData(page);
    check(!data.playlist_follows.some((f) => f.user_id === 'maria' && f.playlist_id === 'doroga-domoy'), 'отписка не удалила запись');
    check(data.playlists.find((p) => p.id === 'doroga-domoy').followers_count === 14, 'отписка не уменьшила счётчик');
    await page.reload({ waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.stack-actions button', { timeout: 10000 });
    check((await page.locator('.stack-actions button').textContent()).trim() === 'Добавить к себе · 14', 'отписка не сохранилась');
    await page.goto(`${baseUrl}/`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.page-head h1', { timeout: 10000 });
    check(
      !(await page.locator('section[aria-labelledby="foreign-playlists-title"]').textContent()).includes('Дорога домой'),
      'после отписки чужой плейлист остался на полке',
    );
    await page.goto(`${baseUrl}/p/doroga-domoy`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.stack-actions button', { timeout: 10000 });
    await page.locator('.stack-actions button').click();
    await page.waitForFunction(
      () => document.querySelector('.stack-actions button')?.textContent.trim() === 'Добавлено · 15',
      null,
      { timeout: 5000 },
    );
    followButton = page.locator('.stack-actions button');
    check((await followButton.getAttribute('aria-pressed')) === 'true', 'повторная подписка не aria-pressed=true');
    check((await followButton.getAttribute('class')).includes('is-on'), 'повторная подписка без .is-on');
    data = await demoData(page);
    check(
      data.playlist_follows.some((f) => f.user_id === 'maria' && f.playlist_id === 'doroga-domoy' && f.last_seen_at === '2026-12-25T09:00:00Z'),
      'повторная подписка не записала last_seen_at',
    );
    await page.reload({ waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.stack-actions button', { timeout: 10000 });
    check((await page.locator('.stack-actions button').textContent()).trim() === 'Добавлено · 15', 'подписка не сохранилась');

    // Удаление своего плейлиста через лист.
    await resetDemo(page);
    await page.goto(`${baseUrl}/p/vechernee-kino`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.note-delete', { timeout: 10000 });
    const openDelete = async () => {
      await page.locator('.note-delete').click();
      await page.waitForSelector('.sheet[role="dialog"][aria-modal="true"]', { timeout: 5000 });
    };
    await openDelete();
    check((await page.locator('.sheet__title').textContent()).trim() === 'Удалить плейлист?', 'неверный заголовок удаления');
    check(
      (await page.locator('.sheet .page-lead').textContent()).trim() ===
        'Плейлист «Вечернее кино» исчезнет из «Моих плейлистов» и перестанет открываться по ссылке. Фильмы и заметки останутся на месте.',
      'неверный текст подтверждения удаления',
    );
    check((await page.locator('.sheet .btn--secondary').textContent()).trim() === 'Удалить', 'нет «Удалить»');
    check((await page.locator('.sheet .btn--line').textContent()).trim() === 'Отмена', 'нет «Отмена»');
    await page.locator('.sheet__close').click();
    await page.waitForSelector('.sheet', { state: 'detached', timeout: 5000 });
    await openDelete();
    await page.locator('.sheet-scrim').click({ position: { x: 10, y: 10 } });
    await page.waitForSelector('.sheet', { state: 'detached', timeout: 5000 });
    await openDelete();
    await page.keyboard.press('Escape');
    await page.waitForSelector('.sheet', { state: 'detached', timeout: 5000 });
    await openDelete();
    await page.locator('.sheet .btn--line').click();
    await page.waitForSelector('.sheet', { state: 'detached', timeout: 5000 });
    check(new URL(page.url()).pathname === '/p/vechernee-kino', 'закрытие листа увело со страницы');
    await openDelete();
    await page.locator('.sheet .btn--secondary').click();
    await page.waitForURL((url) => url.pathname === '/playlists', { timeout: 5000 });
    await page.waitForSelector('.pl-item', { timeout: 5000 });
    const afterDelete = (await page.locator('.pl-item__title').allTextContents()).map((t) => t.trim());
    check(!afterDelete.includes('Вечернее кино'), 'удалённый плейлист остался в списке');
    data = await demoData(page);
    check(!data.playlists.some((p) => p.id === 'vechernee-kino'), 'удалённый плейлист остался в localStorage');
    check(!data.playlist_items.some((item) => item.playlist_id === 'vechernee-kino'), 'элементы удалённого плейлиста остались');
    await page.reload({ waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.pl-item', { timeout: 5000 });
    check(
      (await page.locator('.section-head .meta').textContent()).trim() === '2 плейлиста',
      'после удаления счётчик плейлистов не 2',
    );
    check((await page.locator('.pl-item__title').count()) === 2, 'после reload удалённый плейлист вернулся');
    await page.goto(`${baseUrl}/p/vechernee-kino`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.empty-state', { timeout: 10000 });
    check((await page.locator('.empty-state__title').textContent()).trim() === 'Плейлист не найден', 'удалённый плейлист открывается');

    // Пустой плейлист.
    await resetDemo(page);
    await page.evaluate(() => {
      const state = JSON.parse(localStorage.getItem('anoir.demo.v1'));
      state.data.playlist_items = state.data.playlist_items.filter((item) => item.playlist_id !== 'poezdka-za-gorod');
      localStorage.setItem('anoir.demo.v1', JSON.stringify(state));
    });
    await page.goto(`${baseUrl}/p/poezdka-za-gorod`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.empty-state.list-empty', { timeout: 10000 });
    check((await page.locator('.list-hero__count').textContent()).trim() === '0 фильмов', 'у пустого плейлиста не «0 фильмов»');
    const heroFallback = page.locator('.list-hero__cover.poster-fallback');
    check((await heroFallback.count()) === 1, 'у пустого плейлиста нет заглушки обложки');
    check((await heroFallback.getAttribute('role')) === 'img', 'у заглушки обложки нет role=img');
    check((await heroFallback.getAttribute('aria-label')) === 'Обложка ещё не выбрана', 'неверный aria-label заглушки обложки');
    const heroBox = await heroFallback.boundingBox();
    check(
      heroBox && Math.abs(heroBox.width - 68) < 0.6 && Math.abs(heroBox.height - 102) < 0.6,
      `заглушка обложки не 68×102: ${JSON.stringify(heroBox)}`,
    );
    check(
      (await page.locator('.empty-state.list-empty .empty-state__title').textContent()).trim() === 'В плейлисте пока нет фильмов',
      'нет заголовка пустого плейлиста',
    );
    const emptyAdd = page.locator('.empty-state.list-empty a');
    check((await emptyAdd.textContent()).trim() === '＋ Добавить фильм', 'неверный текст «＋ Добавить фильм»');
    check((await emptyAdd.getAttribute('href')) === '/films', '«＋ Добавить фильм» ведёт не на /films');
    check((await page.locator('.list-actions a.btn--primary').count()) === 1, 'у пустого своего плейлиста пропало редактирование');
    check((await page.locator('.link-copy').count()) === 1, 'у пустого своего плейлиста пропал блок ссылки');
    check((await page.locator('.note-delete').count()) === 1, 'у пустого своего плейлиста пропало удаление');
    await emptyAdd.click();
    await page.waitForURL((url) => url.pathname === '/films', { timeout: 5000 });
    await resetDemo(page);
  });

  await runBehavior(browser, baseUrl, allViolations, 'плейлисты и плейлист: «Назад» при прямом входе', async (page) => {
    await resetDemo(page);
    await page.goto(`${baseUrl}/playlists`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.pl-item', { timeout: 10000 });
    await page.locator('.back').click();
    await page.waitForURL((url) => url.pathname === '/', { timeout: 5000 });

    await page.goto(`${baseUrl}/p/vechernee-kino`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.list-hero__title', { timeout: 10000 });
    await page.locator('.back').click();
    await page.waitForURL((url) => url.pathname === '/playlists', { timeout: 5000 });

    await page.goto(`${baseUrl}/p/doroga-domoy`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.list-hero__title', { timeout: 10000 });
    await page.locator('.back').click();
    await page.waitForURL((url) => url.pathname === '/films', { timeout: 5000 });
  });



  await runBehavior(browser, baseUrl, allViolations, 'подборка: шапка, фильмы, раскрытие, сброс метки', async (page) => {
    await resetDemo(page);
    await page.goto(`${baseUrl}/p/night-city`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.list-hero__title', { timeout: 10000 });
    check((await page.locator('.topbar').count()) === 0, 'на /p/night-city осталась .topbar');
    check((await page.locator('.actionbar__title').textContent()).trim() === 'Подборка', 'на подборке нет заголовка «Подборка»');
    check(
      await page.evaluate(() => document.body.classList.contains('list-page')),
      'на подборке <body> без класса list-page',
    );
    check(
      (await page.locator('.tab.is-active').textContent()).trim() === 'Картотека',
      'на подборке не активна вкладка «Картотека»',
    );
    check(
      (await page.locator('.list-hero.list-hero--collection').count()) === 1,
      'нет шапки .list-hero--collection',
    );
    check((await page.locator('.list-hero__top').count()) === 0, 'у подборки есть верхняя строка .list-hero__top');
    check((await page.locator('.list-hero__title b').textContent()).trim() === '01', 'номер подборки не 01');
    const nightTitle = (await page.locator('.list-hero__title').textContent()).replace(/\s+/g, ' ').trim();
    check(nightTitle === '01 Ночь города' || nightTitle === '01Ночь города', `неверное название подборки: ${nightTitle}`);
    check((await page.locator('.list-hero__meta').textContent()).trim() === 'Ануар Тлегенов', 'неверный автор подборки');
    check((await page.locator('.list-hero__collage').getAttribute('aria-hidden')) === 'true', 'коллаж не aria-hidden');
    check((await page.locator('.list-hero__collage img').count()) === 4, 'в коллаже не 4 постера');
    const nightSrcs = await page.locator('.list-hero__collage img').evaluateAll((els) => els.map((el) => el.getAttribute('src')));
    check(
      JSON.stringify(nightSrcs) ===
        JSON.stringify([
          'demo-posters/drive.jpg',
          'demo-posters/collateral.jpg',
          'demo-posters/se7en.jpg',
          'demo-posters/zodiac.jpg',
        ]),
      `неверные постеры коллажа: ${JSON.stringify(nightSrcs)}`,
    );
    check(
      (await page.locator('.list-hero__canvas p').textContent()).trim() ===
        'Один город, одна ночь и четыре способа не вернуться домой. Фильмы идут от быстрой погони к медленному разговору: к финалу шум улиц стихает, и остаётся только то, что герои не сказали вслух.',
      'неверный замысел подборки',
    );
    check(
      (await page.locator('.list-hero__new').textContent()).trim() === '2 новых фильма',
      'нет метки «2 новых фильма» при первом открытии',
    );
    check((await page.locator('.list-hero__new.new-mark').count()) === 1, 'метка новых фильмов без .new-mark');
    const follow = page.locator('.list-actions button');
    check((await follow.count()) === 1, 'нет кнопки следования у подборки');
    check((await follow.textContent()).trim() === 'Добавлено · 26', 'неверная подпись «Добавлено · 26»');
    check((await follow.getAttribute('aria-pressed')) === 'true', 'у «Добавлено» не aria-pressed=true');
    check((await follow.getAttribute('class')).includes('is-on'), 'у «Добавлено» нет .is-on');
    check((await page.locator('.list-actions .btn--line.btn--block').count()) === 1, 'кнопка не .btn--line.btn--block');
    check((await page.locator('.section-title').filter({ hasText: 'Фильмы' }).count()) === 1, 'нет заголовка «Фильмы»');
    check((await page.locator('.section-head .meta').textContent()).trim() === '4 фильма', 'неверный счётчик фильмов подборки');
    const cards = page.locator('.collection-film');
    check((await cards.count()) === 4, 'в подборке не 4 карточки фильмов');
    const cardTitles = (await page.locator('.collection-film__title').allTextContents()).map((t) => t.trim());
    check(
      JSON.stringify(cardTitles) === JSON.stringify(['Драйв', 'Соучастник', 'Семь', 'Зодиак']),
      `неверный порядок фильмов подборки: ${JSON.stringify(cardTitles)}`,
    );
    const cardHrefs = await page.locator('.collection-film__head').evaluateAll((els) => els.map((el) => el.getAttribute('href')));
    check(
      JSON.stringify(cardHrefs) ===
        JSON.stringify(['/films/drive', '/films/collateral', '/films/seven', '/films/zodiac']),
      `неверные ссылки карточек подборки: ${JSON.stringify(cardHrefs)}`,
    );
    const cardMetas = (await page.locator('.collection-film__meta').allTextContents()).map((t) => t.trim());
    check(
      JSON.stringify(cardMetas) ===
        JSON.stringify(['2011 · криминал', '2004 · триллер', '1995 · триллер', '2007 · детектив']),
      `неверные метаданные карточек подборки: ${JSON.stringify(cardMetas)}`,
    );
    check((await page.locator('.collection-film__go').count()) === 4, 'у карточек подборки нет стрелок');
    check((await page.locator('.collection-note__label').allTextContents()).filter((t) => t.trim() === 'Заметка ведущего').length === 4, 'не 4 заметки ведущего');
    check((await page.locator('.collection-note__label').allTextContents()).filter((t) => t.trim() === 'Рекомендация').length === 4, 'не 4 рекомендации');
    const firstCard = cards.nth(0);
    check((await firstCard.getAttribute('class')).includes('is-clamped'), 'у «Драйва» нет is-clamped');
    const moreButtons = page.locator('.collection-film__more');
    check((await moreButtons.count()) === 1, 'кнопка раскрытия должна быть только у «Драйва»');
    const more = firstCard.locator('.collection-film__more');
    check((await more.textContent()).trim() === 'Показать полностью', 'неверная подпись кнопки раскрытия');
    check((await more.getAttribute('aria-expanded')) === 'false', 'у кнопки раскрытия не aria-expanded=false');
    await more.click();
    check(!(await firstCard.getAttribute('class')).includes('is-clamped'), 'клик не снял is-clamped');
    check((await more.textContent()).trim() === 'Свернуть', 'после раскрытия нет «Свернуть»');
    check((await more.getAttribute('aria-expanded')) === 'true', 'после раскрытия не aria-expanded=true');
    await more.click();
    check((await firstCard.getAttribute('class')).includes('is-clamped'), 'повторный клик не вернул is-clamped');
    check((await more.textContent()).trim() === 'Показать полностью', 'повторный клик не вернул «Показать полностью»');
    check((await more.getAttribute('aria-expanded')) === 'false', 'повторный клик не вернул aria-expanded=false');

    // Переход по карточке ведёт на фильм.
    await page.locator('.collection-film__head').first().click();
    await page.waitForURL((url) => url.pathname === '/films/drive', { timeout: 5000 });
    check((await page.locator('.film-hero__title').textContent()).trim().toUpperCase() === 'ДРАЙВ', 'переход из подборки открыл не «Драйв»');

    // Повторное открытие после reload: метка исчезла, last_seen_at обновлён.
    await page.goto(`${baseUrl}/p/night-city`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.list-hero__title', { timeout: 10000 });
    check((await page.locator('.list-hero__new').count()) === 0, 'после reload метка новых фильмов осталась');
    const nightSeen = await page.evaluate(
      () =>
        JSON.parse(localStorage.getItem('anoir.demo.v1')).data.playlist_follows.find(
          (f) => f.user_id === 'maria' && f.playlist_id === 'night-city',
        ).last_seen_at,
    );
    check(nightSeen === '2026-12-25T09:00:00Z', `last_seen_at подборки не обновлён: ${nightSeen}`);
    await page.goto(`${baseUrl}/`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.page-head h1', { timeout: 10000 });
    const nightShelf = page.locator('section[aria-labelledby="collections-title"] .mini').filter({ hasText: 'Ночь города' });
    check((await nightShelf.count()) === 1, '«Ночь города» пропала с полки');
    check((await nightShelf.locator('.new-mark').count()) === 0, 'на полке у «Ночи города» осталась метка новых');

    // Прямое открытие: «Назад» ведёт на /films.
    await page.goto(`${baseUrl}/p/night-city`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.list-hero__title', { timeout: 10000 });
    await page.locator('.back').click();
    await page.waitForURL((url) => url.pathname === '/films', { timeout: 5000 });
  });

  await runBehavior(browser, baseUrl, allViolations, 'подборка: отписка, полка и повторная подписка', async (page) => {
    await resetDemo(page);
    await page.goto(`${baseUrl}/p/night-city`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.list-actions button', { timeout: 10000 });
    const followButton = () => page.locator('.list-actions button');
    const openUnfollow = async () => {
      await followButton().click();
      await page.waitForSelector('.sheet[role="dialog"][aria-modal="true"]', { timeout: 5000 });
    };
    await openUnfollow();
    check((await page.locator('.sheet__title').textContent()).trim() === 'Перестать следить?', 'неверный заголовок отписки подборки');
    check((await page.locator('.sheet .btn--secondary').textContent()).trim() === 'Перестать следить', 'нет «Перестать следить»');
    check((await page.locator('.sheet .btn--line').textContent()).trim() === 'Отмена', 'нет «Отмена»');
    await page.locator('.sheet .btn--line').click();
    await page.waitForSelector('.sheet', { state: 'detached', timeout: 5000 });
    check((await followButton().textContent()).trim() === 'Добавлено · 26', 'отмена изменила подписку на подборку');
    await openUnfollow();
    await page.locator('.sheet__close').click();
    await page.waitForSelector('.sheet', { state: 'detached', timeout: 5000 });
    await openUnfollow();
    await page.locator('.sheet-scrim').click({ position: { x: 10, y: 10 } });
    await page.waitForSelector('.sheet', { state: 'detached', timeout: 5000 });
    await openUnfollow();
    await page.keyboard.press('Escape');
    await page.waitForSelector('.sheet', { state: 'detached', timeout: 5000 });
    check((await followButton().textContent()).trim() === 'Добавлено · 26', 'закрытие листа изменило подписку на подборку');

    await openUnfollow();
    await page.locator('.sheet .btn--secondary').click();
    await page.waitForSelector('.sheet', { state: 'detached', timeout: 5000 });
    await page.waitForFunction(
      () => document.querySelector('.list-actions button')?.textContent.trim() === 'Добавить к себе · 25',
      null,
      { timeout: 5000 },
    );
    check((await followButton().getAttribute('aria-pressed')) === 'false', 'после отписки не aria-pressed=false');
    check(!(await followButton().getAttribute('class')).includes('is-on'), 'после отписки осталось .is-on');
    let data = await demoData(page);
    check(!data.playlist_follows.some((f) => f.user_id === 'maria' && f.playlist_id === 'night-city'), 'отписка не удалила запись подборки');
    check(data.playlists.find((p) => p.id === 'night-city').followers_count === 25, 'отписка не уменьшила счётчик подборки');
    await page.reload({ waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.list-actions button', { timeout: 10000 });
    check((await followButton().textContent()).trim() === 'Добавить к себе · 25', 'отписка от подборки не сохранилась');
    await page.goto(`${baseUrl}/`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.page-head h1', { timeout: 10000 });
    check(
      !(await page.locator('section[aria-labelledby="collections-title"]').textContent()).includes('Ночь города'),
      'после отписки подборка осталась на полке',
    );
    check((await page.locator('section[aria-labelledby="collections-title"] .mini').count()) === 1, 'на полке должно остаться 1 подборка');
    await page.reload({ waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.page-head h1', { timeout: 10000 });
    check(
      !(await page.locator('section[aria-labelledby="collections-title"]').textContent()).includes('Ночь города'),
      'после reload подборка вернулась на полку',
    );

    await page.goto(`${baseUrl}/p/night-city`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.list-actions button', { timeout: 10000 });
    await followButton().click();
    await page.waitForFunction(
      () => document.querySelector('.list-actions button')?.textContent.trim() === 'Добавлено · 26',
      null,
      { timeout: 5000 },
    );
    check((await followButton().getAttribute('aria-pressed')) === 'true', 'повторная подписка не aria-pressed=true');
    check((await followButton().getAttribute('class')).includes('is-on'), 'повторная подписка без .is-on');
    data = await demoData(page);
    check(
      data.playlist_follows.some(
        (f) =>
          f.user_id === 'maria' &&
          f.playlist_id === 'night-city' &&
          f.created_at === '2026-12-25T09:00:00Z' &&
          f.last_seen_at === '2026-12-25T09:00:00Z',
      ),
      'повторная подписка не записала created_at/last_seen_at',
    );
    check(data.playlists.find((p) => p.id === 'night-city').followers_count === 26, 'повторная подписка не вернула счётчик');
    await page.goto(`${baseUrl}/`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.page-head h1', { timeout: 10000 });
    check(
      (await page.locator('section[aria-labelledby="collections-title"] .mini').filter({ hasText: 'Ночь города' }).count()) === 1,
      'повторная подписка не вернула подборку на полку',
    );
    await resetDemo(page);
  });

  await runBehavior(browser, baseUrl, allViolations, 'подборка «Тихие финалы»', async (page) => {
    await resetDemo(page);
    await page.goto(`${baseUrl}/p/quiet-endings`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.list-hero__title', { timeout: 10000 });
    check((await page.locator('.actionbar__title').textContent()).trim() === 'Подборка', 'на «Тихих финалах» нет заголовка «Подборка»');
    check((await page.locator('.tab.is-active').textContent()).trim() === 'Картотека', 'на «Тихих финалах» не активна «Картотека»');
    check((await page.locator('.list-hero__title b').textContent()).trim() === '02', 'номер «Тихих финалов» не 02');
    const quietTitle = (await page.locator('.list-hero__title').textContent()).replace(/\s+/g, ' ').trim();
    check(quietTitle === '02 Тихие финалы' || quietTitle === '02Тихие финалы', `неверное название «Тихих финалов»: ${quietTitle}`);
    check((await page.locator('.list-hero__meta').textContent()).trim() === 'Ануар Тлегенов', 'неверный автор «Тихих финалов»');
    check((await page.locator('.list-hero__collage img').count()) === 4, 'в коллаже «Тихих финалов» не 4 постера');
    check((await page.locator('.list-hero__new').count()) === 0, 'у «Тихих финалов» есть метка новых');
    check(
      (await page.locator('.list-hero__canvas p').textContent()).trim() ===
        'Четыре разговора о времени, памяти и близости. Фильмы идут от ночной встречи к утреннему свету: к финалу шум города стихает, и остаётся только честный разговор.',
      'неверный замысел «Тихих финалов»',
    );
    const follow = page.locator('.list-actions button');
    check((await follow.textContent()).trim() === 'Добавлено · 18', 'неверная подпись «Добавлено · 18»');
    check((await follow.getAttribute('aria-pressed')) === 'true', 'у «Добавлено · 18» не aria-pressed=true');
    check((await page.locator('.collection-film').count()) === 4, 'у «Тихих финалов» не 4 карточки');
    const titles = (await page.locator('.collection-film__title').allTextContents()).map((t) => t.trim());
    check(
      JSON.stringify(titles) === JSON.stringify(['Перед полуночью', 'Перед рассветом', 'Перед закатом', 'Смерть ей к лицу']),
      `неверный порядок фильмов «Тихих финалов»: ${JSON.stringify(titles)}`,
    );
    const hrefs = await page.locator('.collection-film__head').evaluateAll((els) => els.map((el) => el.getAttribute('href')));
    check(
      JSON.stringify(hrefs) ===
        JSON.stringify(['/films/before-midnight', '/films/sunrise', '/films/sunset', '/films/death']),
      `неверные ссылки «Тихих финалов»: ${JSON.stringify(hrefs)}`,
    );
    check((await page.locator('.collection-film__more').count()) === 0, 'у «Тихих финалов» есть кнопка раскрытия');
  });

  await runBehavior(browser, baseUrl, allViolations, 'редактор плейлиста: новый — пусто, ошибка, выбор фильма, обложка и сохранение', async (page) => {
    await resetDemo(page);
    await page.goto(`${baseUrl}/playlists/new`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.editor-form', { timeout: 10000 });
    check((await page.locator('.actionbar__title').textContent()).trim() === 'Новый плейлист', 'на /playlists/new нет заголовка «Новый плейлист»');
    check((await page.locator('.topbar').count()) === 0, 'на /playlists/new осталась .topbar');
    check((await page.locator('.tab.is-active').textContent()).trim() === 'Моя полка', 'на /playlists/new не активна «Моя полка»');
    check(
      await page.evaluate(() => document.body.classList.contains('editor-page')),
      'на <body> нет класса editor-page',
    );
    check((await page.locator('.cover-empty').count()) === 1, 'без фильмов нет .cover-empty');
    check((await page.locator('.empty-state.editor-empty .empty-state__title').textContent()).trim() === 'Фильмов пока нет', 'неверное пустое состояние фильмов');
    check((await page.locator('.section-head .meta').textContent()).trim() === '0 фильмов', 'неверный счётчик «0 фильмов»');
    check((await page.locator('.note-publish').count()) === 0, 'в новом плейлисте есть переключатель публичности');
    check((await page.locator('.note-delete').count()) === 0, 'в новом плейлисте есть удаление');
    check((await page.locator('.hint-note').textContent()).includes('Ссылка на плейлист появится после сохранения'), 'нет подсказки о ссылке после сохранения');

    await page.locator('#pl-desc').fill('Фильмы на выходные.');
    await page.getByRole('button', { name: 'Сохранить' }).click();
    await page.waitForSelector('.field-error', { timeout: 5000 });
    check((await page.locator('.field-error').textContent()).trim() === 'Введите название плейлиста.', 'неверная ошибка пустого названия');
    check((await page.locator('#pl-title').getAttribute('aria-invalid')) === 'true', 'у поля названия нет aria-invalid=true');
    check((await page.locator('#pl-title').getAttribute('aria-describedby')) === 'title-error', 'поле названия не связано с ошибкой');
    check((await page.locator('#pl-title').getAttribute('class')).includes('is-error'), 'у поля названия нет .is-error');
    check((await page.locator('#pl-desc').inputValue()) === 'Фильмы на выходные.', 'ошибка потеряла описание');
    let data = await demoData(page);
    check(data.playlists.length === 6, 'пустое название создало плейлист');

    await page.locator('a', { hasText: '＋ Добавить фильм' }).click();
    await page.waitForURL((url) => url.pathname === '/films' && url.searchParams.get('pick') === 'playlist', { timeout: 5000 });
    await page.waitForSelector('.page-head h1', { timeout: 10000 });
    check((await page.locator('.page-head h1').textContent()).trim() === 'Выбор фильма', 'в режиме playlist нет заголовка «Выбор фильма»');
    check((await page.locator('.tab.is-active').textContent()).trim() === 'Картотека', 'в выборе фильма для плейлиста не активна «Картотека»');
    check((await page.locator('.film-list__item').count()) === 9, 'в выборе фильма для плейлиста не 9 фильмов');
    await page.locator('.search input[name="q"]').fill('Зодиак');
    await page.waitForFunction(() => document.querySelectorAll('.film-list__item').length === 1, null, { timeout: 5000 });
    await page.locator('.film-list__item').filter({ hasText: 'Зодиак' }).click();
    await page.waitForURL((url) => url.pathname === '/playlists/new', { timeout: 5000 });
    await page.waitForSelector('.edit-film', { timeout: 5000 });
    check((await page.locator('#pl-desc').inputValue()) === 'Фильмы на выходные.', 'черновик описания потерян после выбора фильма');
    check((await page.locator('.edit-film__title').textContent()).trim() === 'Зодиак', 'выбран не тот фильм');
    check((await page.locator('.cover-opt').count()) === 1, 'обложка не появилась после первого фильма');
    check((await page.locator('.cover-opt.is-selected').count()) === 1, 'первая обложка не выбрана');

    await page.locator('a', { hasText: '＋ Добавить фильм' }).click();
    await page.waitForURL((url) => url.pathname === '/films' && url.searchParams.get('pick') === 'playlist', { timeout: 5000 });
    await page.waitForSelector('.film-list__item', { timeout: 10000 });
    await page.locator('.search input[name="q"]').fill('Семь');
    await page.waitForFunction(() => document.querySelectorAll('.film-list__item').length === 1, null, { timeout: 5000 });
    await page.locator('.film-list__item').filter({ hasText: 'Семь' }).click();
    await page.waitForURL((url) => url.pathname === '/playlists/new', { timeout: 5000 });
    await page.waitForFunction(() => document.querySelectorAll('.edit-film').length === 2, null, { timeout: 5000 });
    check((await page.locator('.cover-opt').count()) === 2, 'вторая обложка не появилась');
    await page.locator('.cover-opt').nth(1).click();
    check((await page.locator('.cover-opt').nth(1).getAttribute('aria-pressed')) === 'true', 'выбранная обложка не нажата');
    check((await page.locator('.cover-opt').nth(1).getAttribute('class')).includes('is-selected'), 'выбранная обложка без .is-selected');
    await page.locator('#pl-title').fill('  На выходные  ');
    await page.getByRole('button', { name: 'Сохранить' }).click();
    await page.waitForURL((url) => url.pathname === '/playlists', { timeout: 5000 });
    await page.waitForSelector('.pl-item', { timeout: 10000 });
    check((await page.locator('.pl-item').count()) === 4, 'новый плейлист не появился в /playlists');
    check((await page.locator('.pl-item__title').allTextContents()).some((t) => t.trim() === 'На выходные'), 'название не обрезано или отсутствует');
    data = await demoData(page);
    const created = data.playlists.find((item) => item.title === 'На выходные');
    check(Boolean(created), 'новый плейлист не сохранён в localStorage');
    check(created.owner_id === 'maria' && created.kind === 'user' && created.visibility === 'private', 'поля нового плейлиста неверны');
    check(created.cover_film_id === 'seven', `обложка нового плейлиста: ${created.cover_film_id}`);
    check(created.created_at === '2026-12-25T09:00:00Z' && created.updated_at === '2026-12-25T09:00:00Z', 'даты нового плейлиста не DEMO_NOW');
    const createdItems = data.playlist_items
      .filter((item) => item.playlist_id === created.id)
      .sort((a, b) => a.position - b.position);
    check(JSON.stringify(createdItems.map((i) => i.film_id)) === JSON.stringify(['zodiac', 'seven']), 'состав нового плейлиста неверен');
    check(JSON.stringify(createdItems.map((i) => i.position)) === JSON.stringify([1, 2]), 'позиции нового плейлиста неверны');
    check(createdItems.every((i) => i.added_at === '2026-12-25T09:00:00Z'), 'added_at нового элемента не DEMO_NOW');
    await page.locator('.pl-item__main').filter({ hasText: 'На выходные' }).click();
    await page.waitForURL((url) => url.pathname === `/p/${created.id}`, { timeout: 5000 });
    await page.waitForSelector('.list-hero__title', { timeout: 10000 });
    check((await page.locator('.playlist-film__title').allTextContents()).map((t) => t.trim()).join(',') === 'Зодиак,Семь', 'порядок фильмов на странице нового плейлиста неверен');
    await page.goto(`${baseUrl}/`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('section[aria-labelledby="playlists-title"]', { timeout: 10000 });
    check((await page.locator('section[aria-labelledby="playlists-title"]').textContent()).includes('На выходные'), 'новый плейлист не попал в блок «Мои плейлисты» на полке');

    // /playlists/new?film=seven: фильм и его обложка сразу.
    await page.goto(`${baseUrl}/playlists/new?film=seven`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.edit-film', { timeout: 10000 });
    check((await page.locator('.edit-film__title').textContent()).trim() === 'Семь', '?film=seven не добавил «Семь»');
    check((await page.locator('.cover-opt.is-selected').count()) === 1, 'у ?film=seven не выбрана обложка');
    check((await page.locator('.cover-opt.is-selected img').getAttribute('src')).includes('se7en'), 'обложка ?film=seven не постер «Семь»');
    await resetDemo(page);
  });

  await runBehavior(browser, baseUrl, allViolations, 'редактор плейлиста: создание из листа фильма с подтверждением', async (page) => {
    await resetDemo(page);
    await page.goto(`${baseUrl}/films/seven`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.film-hero__title', { timeout: 10000 });
    await page.getByRole('button', { name: '＋ Добавить в плейлист' }).click();
    await page.waitForSelector('.sheet[role="dialog"]', { timeout: 5000 });
    await page.locator('.sheet a', { hasText: '＋ Создать новый плейлист' }).click();
    await page.waitForURL(
      (url) => url.pathname === '/playlists/new' && url.searchParams.get('film') === 'seven',
      { timeout: 5000 },
    );
    await page.waitForSelector('.edit-film', { timeout: 5000 });
    check((await page.locator('.edit-film__title').textContent()).trim() === 'Семь', 'из листа фильма открыт новый плейлист без «Семь»');
    await page.locator('#pl-title').fill('Для семи');
    await page.getByRole('button', { name: 'Сохранить' }).click();
    await page.waitForURL((url) => url.pathname === '/films/seven', { timeout: 5000 });
    await page.waitForSelector('.notice[role="status"]', { timeout: 5000 });
    const notice = await page.locator('.notice[role="status"]').textContent();
    check(notice.includes('Для семи') && notice.includes('Семь'), `подтверждение не содержит название и фильм: ${notice}`);
    const data = await demoData(page);
    const created = data.playlists.find((item) => item.title === 'Для семи');
    check(Boolean(created), 'плейлист из листа фильма не сохранён');
    check(
      data.playlist_items.some((item) => item.playlist_id === created.id && item.film_id === 'seven'),
      'фильм не попал в созданный из листа плейлист',
    );
    // Подтверждение не должно переезжать на другую карточку фильма.
    await page.locator('.back').click();
    await page.waitForURL((url) => url.pathname === '/films', { timeout: 5000 });
    await page.waitForSelector('.film-list__item', { timeout: 10000 });
    await page.locator('.film-list__item').filter({ hasText: 'После полуночи' }).click();
    await page.waitForURL((url) => url.pathname === '/films/after-midnight', { timeout: 5000 });
    await page.waitForSelector('.film-hero__title', { timeout: 10000 });
    check(
      (await page.locator('.notice[role="status"]').count()) === 0,
      'подтверждение создания плейлиста осталось на другой карточке фильма',
    );
    await resetDemo(page);
  });

  await runBehavior(browser, baseUrl, allViolations, 'редактор плейлиста: брошенный черновик не восстанавливается при новом открытии', async (page) => {
    await resetDemo(page);
    await page.goto(`${baseUrl}/playlists`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.pl-item', { timeout: 10000 });
    await page.locator('main a.btn', { hasText: '＋ Создать' }).click();
    await page.waitForURL((url) => url.pathname === '/playlists/new', { timeout: 5000 });
    await page.waitForSelector('.editor-form', { timeout: 10000 });
    await page.locator('#pl-title').fill('Брошенный');
    await page.locator('a', { hasText: '＋ Добавить фильм' }).click();
    await page.waitForURL((url) => url.pathname === '/films' && url.searchParams.get('pick') === 'playlist', { timeout: 5000 });
    await page.waitForSelector('.film-list__item', { timeout: 10000 });
    await page.locator('.film-list__item').filter({ hasText: 'Зодиак' }).click();
    await page.waitForURL((url) => url.pathname === '/playlists/new', { timeout: 5000 });
    await page.waitForSelector('.edit-film', { timeout: 5000 });
    check((await page.locator('.edit-film__title').textContent()).trim() === 'Зодиак', 'перед уходом выбран не тот фильм');
    await page.locator('.back').click();
    await page.waitForURL((url) => url.pathname === '/playlists', { timeout: 5000 });

    await page.locator('main a.btn', { hasText: '＋ Создать' }).click();
    await page.waitForURL((url) => url.pathname === '/playlists/new', { timeout: 5000 });
    await page.waitForSelector('.editor-form', { timeout: 10000 });
    check((await page.locator('#pl-title').inputValue()) === '', 'брошенный черновик вернул название');
    check((await page.locator('.edit-film').count()) === 0, 'брошенный черновик вернул фильм');
    await page.locator('.back').click();
    await page.waitForURL((url) => url.pathname === '/playlists', { timeout: 5000 });

    // Свежий ?film=<id> не перекрывается брошенным черновиком.
    await page.locator('.tab', { hasText: 'Картотека' }).click();
    await page.waitForURL((url) => url.pathname === '/films', { timeout: 5000 });
    await page.waitForSelector('.film-list__item', { timeout: 10000 });
    await page.locator('.film-list__item').filter({ hasText: 'Семь' }).click();
    await page.waitForURL((url) => url.pathname === '/films/seven', { timeout: 5000 });
    await page.waitForSelector('.film-hero__title', { timeout: 10000 });
    await page.getByRole('button', { name: '＋ Добавить в плейлист' }).click();
    await page.waitForSelector('.sheet[role="dialog"]', { timeout: 5000 });
    await page.locator('.sheet a', { hasText: '＋ Создать новый плейлист' }).click();
    await page.waitForURL(
      (url) => url.pathname === '/playlists/new' && url.searchParams.get('film') === 'seven',
      { timeout: 5000 },
    );
    await page.waitForSelector('.edit-film', { timeout: 5000 });
    check((await page.locator('#pl-title').inputValue()) === '', 'брошенный черновик перекрыл ?film=seven');
    check((await page.locator('.edit-film').count()) === 1, '?film=seven добавил не один фильм');
    check((await page.locator('.edit-film__title').textContent()).trim() === 'Семь', '?film=seven не показал «Семь» после брошенного черновика');
    check((await page.locator('.cover-opt.is-selected img').getAttribute('src')).includes('se7en'), 'обложка ?film=seven не постер «Семь»');
    await resetDemo(page);
  });

  await runBehavior(browser, baseUrl, allViolations, 'редактор плейлиста: правка, удаление, добавление, порядок и сохранение', async (page) => {
    await resetDemo(page);
    await page.goto(`${baseUrl}/p/vechernee-kino`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.list-hero__title', { timeout: 10000 });
    await page.locator('.list-actions a.btn--primary', { hasText: 'Редактировать' }).click();
    await page.waitForURL((url) => url.pathname === '/playlists/vechernee-kino/edit', { timeout: 5000 });
    await page.waitForSelector('.edit-film', { timeout: 10000 });
    check((await page.locator('.actionbar__title').textContent()).trim() === 'Редактирование плейлиста', 'нет заголовка «Редактирование плейлиста»');
    check((await page.locator('.actionbar__title').getAttribute('class')).includes('actionbar__title--long'), 'длинный заголовок без .actionbar__title--long');
    check((await page.locator('.topbar').count()) === 0, 'в редакторе осталась .topbar');
    check((await page.locator('.tab.is-active').textContent()).trim() === 'Моя полка', 'в редакторе не активна «Моя полка»');
    check((await page.locator('#pl-title').inputValue()) === 'Вечернее кино', 'название не предзаполнено');
    check(
      (await page.locator('#pl-desc').inputValue()) === 'Три разговора о том, что не сказано вслух: от рассвета до полуночи.',
      'описание не предзаполнено',
    );
    check((await page.locator('.cover-opt').count()) === 3, 'в обложках не 3 фильма');
    check((await page.locator('.cover-opt.is-selected').count()) === 1, 'обложка существующего плейлиста не выбрана');
    check(
      ((await page.locator('.cover-opt.is-selected').getAttribute('aria-label')) || '').includes('Перед рассветом'),
      'выбрана не обложка плейлиста',
    );

    const titlesBefore = (await page.locator('.edit-film__title').allTextContents()).map((t) => t.trim());
    check(JSON.stringify(titlesBefore) === JSON.stringify(['Перед рассветом', 'Перед закатом', 'Перед полуночью']), `неверный порядок фильмов: ${JSON.stringify(titlesBefore)}`);
    const firstRow = page.locator('.edit-film').filter({ hasText: 'Перед рассветом' });
    check((await firstRow.locator('.review__score').textContent()).replace(/\s+/g, '').includes('4,5'), 'у «Перед рассветом» нет личной оценки 4,5');
    const sunsetRow = page.locator('.edit-film').filter({ hasText: 'Перед закатом' });
    check((await sunsetRow.locator('.review__score').count()) === 0, 'у «Перед закатом» появилась личная оценка без заметки');
    const midnightRow = page.locator('.edit-film').filter({ hasText: 'Перед полуночью' });
    check((await midnightRow.locator('.review__score').count()) === 0, 'у «Перед полуночью» появилась личная оценка без заметки');
    check((await page.locator('.edit-film .review__score').count()) === 1, 'личных оценок в редакторе не 1');
    check((await page.locator('.drag-handle').count()) === 3, 'нет ручек перетаскивания');
    check(((await page.locator('.drag-handle').first().getAttribute('aria-label')) || '') === 'Перетащить фильм «Перед рассветом»', 'неверная подпись ручки перетаскивания');
    check((await page.locator('.edit-films__hint').textContent()).trim() === 'Перетащите фильмы, чтобы изменить порядок.', 'нет подсказки о перетаскивании');
    const cardHeight = await firstRow.evaluate((el) => el.getBoundingClientRect().height);
    check(cardHeight >= 70 && cardHeight <= 80, `высота карточки фильма не компактная: ${cardHeight}`);
    const handleSize = await page.locator('.drag-handle').first().evaluate((el) => {
      const rect = el.getBoundingClientRect();
      return { w: rect.width, h: rect.height };
    });
    check(handleSize.w >= 43.5 && handleSize.h >= 43.5, `ручка перетаскивания меньше 44 px: ${JSON.stringify(handleSize)}`);

    const beforeData = await demoData(page);
    const oldSunrise = beforeData.playlist_items.find((i) => i.playlist_id === 'vechernee-kino' && i.film_id === 'sunrise');
    const oldSunset = beforeData.playlist_items.find((i) => i.playlist_id === 'vechernee-kino' && i.film_id === 'sunset');

    // Убрать фильм.
    await midnightRow.locator('.edit-film__remove').click();
    await page.waitForFunction(() => document.querySelectorAll('.edit-film').length === 2, null, { timeout: 5000 });
    check((await page.locator('.cover-opt').count()) === 2, 'после удаления фильма обложек не 2');

    // Добавить фильм через справочник.
    await page.locator('a', { hasText: '＋ Добавить фильм' }).click();
    await page.waitForURL((url) => url.pathname === '/films' && url.searchParams.get('pick') === 'playlist', { timeout: 5000 });
    await page.waitForSelector('.film-list__item', { timeout: 10000 });
    await page.locator('.film-list__item').filter({ hasText: 'Зодиак' }).click();
    await page.waitForURL((url) => url.pathname === '/playlists/vechernee-kino/edit', { timeout: 5000 });
    await page.waitForFunction(() => document.querySelectorAll('.edit-film').length === 3, null, { timeout: 5000 });
    check((await page.locator('#pl-title').inputValue()) === 'Вечернее кино', 'черновик названия потерян после выбора фильма');
    check((await page.locator('.edit-film__title').allTextContents()).map((t) => t.trim()).includes('Зодиак'), 'добавленный фильм не появился');

    // Перетащить «Перед закатом» на первую позицию.
    const dragSource = page.locator('.edit-film').filter({ hasText: 'Перед закатом' }).locator('.drag-handle');
    const dragTarget = page.locator('.edit-film').filter({ hasText: 'Перед рассветом' });
    await dragSource.dragTo(dragTarget);
    await page.waitForFunction(
      () => document.querySelector('.edit-film .edit-film__title')?.textContent.trim() === 'Перед закатом',
      null,
      { timeout: 5000 },
    );
    const orderAfterDrag = (await page.locator('.edit-film__title').allTextContents()).map((t) => t.trim());
    check(JSON.stringify(orderAfterDrag) === JSON.stringify(['Перед закатом', 'Перед рассветом', 'Зодиак']), `перетаскивание не изменило порядок: ${JSON.stringify(orderAfterDrag)}`);

    await page.locator('#pl-title').fill('  Вечер вдвоём  ');
    await page.locator('#pl-desc').fill('Новое описание для вечера.');
    await page.locator('.cover-opt').filter({ has: page.locator('img[src*="zodiac"]') }).click();
    await page.getByRole('button', { name: 'Сохранить' }).click();
    await page.waitForURL((url) => url.pathname === '/p/vechernee-kino', { timeout: 5000 });
    await page.waitForSelector('.list-hero__title', { timeout: 10000 });
    check((await page.locator('.list-hero__title').textContent()).trim() === 'Вечер вдвоём', 'сохранённое название не видно на странице плейлиста');
    check((await page.locator('.list-hero__desc').textContent()).trim() === 'Новое описание для вечера.', 'сохранённое описание не видно на странице плейлиста');
    const orderOnPage = (await page.locator('.playlist-film__title').allTextContents()).map((t) => t.trim());
    check(JSON.stringify(orderOnPage) === JSON.stringify(['Перед закатом', 'Перед рассветом', 'Зодиак']), `порядок на странице плейлиста неверен: ${JSON.stringify(orderOnPage)}`);
    const afterData = await demoData(page);
    const playlist = afterData.playlists.find((p) => p.id === 'vechernee-kino');
    check(playlist.title === 'Вечер вдвоём' && playlist.cover_film_id === 'zodiac', 'поля плейлиста не обновились');
    check(playlist.updated_at === '2026-12-25T09:00:00Z', 'updated_at не DEMO_NOW');
    const items = afterData.playlist_items.filter((i) => i.playlist_id === 'vechernee-kino').sort((a, b) => a.position - b.position);
    check(JSON.stringify(items.map((i) => i.film_id)) === JSON.stringify(['sunset', 'sunrise', 'zodiac']), 'порядок элементов не сохранился');
    check(JSON.stringify(items.map((i) => i.position)) === JSON.stringify([1, 2, 3]), 'позиции элементов не 1..N');
    const newSunrise = items.find((i) => i.film_id === 'sunrise');
    const newSunset = items.find((i) => i.film_id === 'sunset');
    const newZodiac = items.find((i) => i.film_id === 'zodiac');
    check(newSunrise.id === oldSunrise.id && newSunrise.added_at === oldSunrise.added_at, 'существующий элемент «Перед рассветом» потерял id/added_at');
    check(newSunset.id === oldSunset.id && newSunset.added_at === oldSunset.added_at, 'существующий элемент «Перед закатом» потерял id/added_at');
    check(newZodiac.added_at === '2026-12-25T09:00:00Z', 'новый элемент получил не DEMO_NOW');
    check(!items.some((i) => i.film_id === 'before-midnight'), 'удалённый элемент остался');
    await resetDemo(page);
  });

  await runBehavior(browser, baseUrl, allViolations, 'редактор плейлиста: ссылка, публичность и удаление через лист', async (page) => {
    await resetDemo(page);
    await page.goto(`${baseUrl}/playlists/vechernee-kino/edit`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.editor-publish', { timeout: 10000 });
    const publish = page.locator('.editor-publish');
    check((await publish.getAttribute('aria-pressed')) === 'false', 'приватный плейлист с aria-pressed=true');
    check(!(await publish.getAttribute('class')).includes('is-on'), 'приватный плейлист с .is-on');
    check((await publish.textContent()).trim() === 'Сделать публичным', 'неверная подпись приватного переключателя');
    check((await page.locator('.link-copy__url').textContent()).trim() === '/p/vechernee-kino', 'неверный адрес ссылки в редакторе');
    await page.locator('.link-copy button', { hasText: 'Скопировать ссылку' }).click();
    await page.waitForSelector('[role="status"]', { timeout: 5000 });
    check((await page.locator('[role="status"]').textContent()).trim() === 'Ссылка скопирована', 'нет подтверждения копирования ссылки');

    await publish.click();
    await page.waitForFunction(
      () => document.querySelector('.editor-publish')?.getAttribute('aria-pressed') === 'true',
      null,
      { timeout: 5000 },
    );
    check((await publish.getAttribute('class')).includes('is-on'), 'публичный плейлист без .is-on');
    check((await publish.textContent()).trim() === 'Сделать приватным', 'неверная подпись публичного переключателя');
    let data = await demoData(page);
    check(data.playlists.find((p) => p.id === 'vechernee-kino').visibility === 'public', 'публичность не сохранилась в localStorage');
    await page.reload({ waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.editor-publish', { timeout: 10000 });
    check((await page.locator('.editor-publish').getAttribute('aria-pressed')) === 'true', 'публичность не сохранилась после reload');
    await page.goto(`${baseUrl}/playlists`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.pl-item', { timeout: 10000 });
    const vechernee = page.locator('.pl-item').filter({ hasText: 'Вечернее кино' });
    check((await vechernee.locator('.vis-badge--public').textContent()).trim() === 'Публичный', 'бейдж в /playlists не стал публичным');
    await page.goto(`${baseUrl}/films?q=${encodeURIComponent('Вечернее кино')}`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.playlist-tile', { timeout: 10000 });
    check((await page.locator('.playlist-tile').textContent()).includes('Вечернее кино'), 'публичный плейлист не найден в картотеке');

    await page.goto(`${baseUrl}/playlists/vechernee-kino/edit`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.editor-publish', { timeout: 10000 });
    await page.locator('.editor-publish').click();
    await page.waitForFunction(
      () => document.querySelector('.editor-publish')?.getAttribute('aria-pressed') === 'false',
      null,
      { timeout: 5000 },
    );
    data = await demoData(page);
    check(data.playlists.find((p) => p.id === 'vechernee-kino').visibility === 'private', 'возврат к приватности не сохранился');
    await page.goto(`${baseUrl}/films?q=${encodeURIComponent('Вечернее кино')}`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.empty-state', { timeout: 10000 });
    check((await page.locator('.empty-state__title').textContent()).trim() === 'Ничего не найдено', 'приватный плейлист снова найден поиском');

    await page.goto(`${baseUrl}/playlists/vechernee-kino/edit`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.note-delete', { timeout: 10000 });
    const openDelete = async () => {
      await page.locator('.note-delete').click();
      await page.waitForSelector('.sheet[role="dialog"][aria-modal="true"]', { timeout: 5000 });
    };
    await openDelete();
    check((await page.locator('.sheet__title').textContent()).trim() === 'Удалить плейлист?', 'неверный заголовок удаления плейлиста');
    check(
      (await page.locator('.sheet .page-lead').textContent()).trim() ===
        'Плейлист «Вечернее кино» исчезнет из «Моих плейлистов» и перестанет открываться по ссылке. Фильмы и заметки останутся на месте.',
      'неверный текст подтверждения удаления плейлиста',
    );
    check((await page.locator('.sheet .btn--secondary').textContent()).trim() === 'Удалить', 'нет кнопки «Удалить»');
    check((await page.locator('.sheet .btn--line').textContent()).trim() === 'Отмена', 'нет кнопки «Отмена»');
    await page.locator('.sheet__close').click();
    await page.waitForSelector('.sheet', { state: 'detached', timeout: 5000 });
    await openDelete();
    await page.locator('.sheet-scrim').click({ position: { x: 10, y: 10 } });
    await page.waitForSelector('.sheet', { state: 'detached', timeout: 5000 });
    await openDelete();
    await page.keyboard.press('Escape');
    await page.waitForSelector('.sheet', { state: 'detached', timeout: 5000 });
    await openDelete();
    await page.locator('.sheet .btn--line').click();
    await page.waitForSelector('.sheet', { state: 'detached', timeout: 5000 });
    data = await demoData(page);
    check(Boolean(data.playlists.find((p) => p.id === 'vechernee-kino')), 'отмена удаления удалила плейлист');
    await openDelete();
    await page.locator('.sheet .btn--secondary').click();
    await page.waitForURL((url) => url.pathname === '/playlists', { timeout: 5000 });
    data = await demoData(page);
    check(!data.playlists.some((p) => p.id === 'vechernee-kino'), 'удалённый плейлист остался в localStorage');
    check(!data.playlist_items.some((i) => i.playlist_id === 'vechernee-kino'), 'элементы удалённого плейлиста остались');
    await page.waitForSelector('.pl-item', { timeout: 10000 });
    check(!(await page.locator('main').textContent()).includes('Вечернее кино'), 'удалённый плейлист остался в /playlists');
    await resetDemo(page);
  });

  await runBehavior(browser, baseUrl, allViolations, 'редактор плейлиста: чужой, несуществующий и «Назад» при прямом входе', async (page) => {
    await resetDemo(page);
    for (const path of ['/playlists/doroga-domoy/edit', '/playlists/missing/edit']) {
      await page.goto(`${baseUrl}${path}`, { waitUntil: 'networkidle', timeout: 30000 });
      await page.waitForSelector('.empty-state', { timeout: 10000 });
      check((await page.locator('.empty-state__title').textContent()).trim() === 'Плейлист не найден', `${path}: нет «Плейлист не найден»`);
      const link = page.locator('.empty-state a');
      check((await link.textContent()).trim() === 'К плейлистам', `${path}: нет ссылки «К плейлистам»`);
      check((await link.getAttribute('href')) === '/playlists', `${path}: ссылка ведёт не на /playlists`);
    }
    await page.goto(`${baseUrl}/playlists/new`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.editor-form', { timeout: 10000 });
    await page.locator('.back').click();
    await page.waitForURL((url) => url.pathname === '/playlists', { timeout: 5000 });
    await page.goto(`${baseUrl}/playlists/vechernee-kino/edit`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.edit-film', { timeout: 10000 });
    await page.locator('.back').click();
    await page.waitForURL((url) => url.pathname === '/playlists', { timeout: 5000 });
  });
  await runBehavior(browser, baseUrl, allViolations, 'лента: режимы, фильтры, карточки и подгрузка', async (page) => {
    await resetDemo(page);
    await page.goto(`${baseUrl}/feed`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.feed-card', { timeout: 10000 });
    check((await page.locator('.topbar').count()) === 1, 'на /feed нет .topbar');
    check((await page.locator('.page-head h1').textContent()).trim() === 'Лента', 'на /feed нет заголовка «Лента»');
    check((await page.locator('.tab.is-active').textContent()).trim() === 'Лента', 'на /feed не активна вкладка «Лента»');
    check(await page.evaluate(() => document.body.classList.contains('feed-page')), 'на <body> нет класса feed-page');

    const seg = page.locator('.seg[role="tablist"][aria-label="Режим ленты"]');
    check((await seg.count()) === 1, 'нет переключателя режима ленты');
    const mineTab = seg.getByRole('tab', { name: 'Моё', exact: true });
    const platformTab = seg.getByRole('tab', { name: 'Платформа', exact: true });
    check((await mineTab.getAttribute('aria-selected')) === 'true', '«Моё» не выбрано по умолчанию');
    check((await mineTab.evaluate((el) => el.classList.contains('is-active'))), '«Моё» без .is-active');
    check((await platformTab.getAttribute('aria-selected')) === 'false', '«Платформа» выбрана по умолчанию');

    const filters = page.locator('.filters[role="group"][aria-label="Фильтры ленты"]');
    check((await filters.count()) === 1, 'нет группы фильтров ленты');
    const chip = (name) => filters.locator('.chip').filter({ hasText: name }).first();
    for (const name of ['Всё', 'Клубы', 'Подборки', 'Отзывы']) {
      check((await chip(name).count()) === 1, `нет фильтра «${name}»`);
    }
    check((await chip('Всё').getAttribute('aria-pressed')) === 'true', '«Всё» не выбран по умолчанию');
    check((await chip('Всё').evaluate((el) => el.classList.contains('is-active'))), '«Всё» без .is-active');

    // Режим «Моё»: 4 карточки в порядке клуб → ведущий → подборка → плейлист.
    check((await page.locator('.feed-card').count()) === 4, `в «Моём» не 4 карточки: ${await page.locator('.feed-card').count()}`);
    const clubCard = page.locator('.feed-card').nth(0);
    check((await clubCard.evaluate((el) => el.classList.contains('club-feed'))), 'первая карточка не .club-feed');
    check((await clubCard.locator('.club-avatar__mark').textContent()).trim() === 'А', 'в аватаре клуба не «А»');
    check((await clubCard.locator('.feed-card__eyebrow').textContent()).trim() === 'Киноклуб', 'eyebrow клуба не «Киноклуб»');
    check((await clubCard.locator('.feed-card__title').textContent()).trim() === 'После полуночи', 'title клуба не «После полуночи»');
    check((await clubCard.locator('.feed-card__more').getAttribute('href')) === '/club/kino-club/screenings/active', 'ссылка клуба ведёт не на показ');
    check((await clubCard.locator('.club-event').count()) === 4, 'в блоке клуба не 4 события');
    check((await clubCard.locator('.club-event--question').count()) === 1, 'в блоке клуба не один вопрос');
    check((await clubCard.locator('.club-event__meta--question').textContent()).trim() === 'Вопрос', 'метка вопроса не «Вопрос»');
    const clubText = await clubCard.textContent();
    check(!clubText.includes('Новый вопрос'), 'в блоке клуба есть «Новый вопрос»');
    check(!clubText.includes('Финал сработал только на втором просмотре'), 'в блоке клуба есть свой пост Марии');
    check((await clubCard.locator('.club-event:not(.club-event--question)').count()) === 3, 'в блоке клуба не 3 записи показа');

    const hostCard = page.locator('.feed-card').nth(1);
    check((await hostCard.locator('.host-avatar').count()) === 1, 'в блоке ведущего нет .host-avatar');
    const hostSrc = await hostCard.locator('.host-avatar').getAttribute('src');
    check(hostSrc && hostSrc.endsWith('demo-photos/curator.jpg'), `фото ведущего не curator.jpg: ${hostSrc}`);
    check((await hostCard.locator('.feed-card__eyebrow').textContent()).trim() === 'Ведущий', 'eyebrow ведущего не «Ведущий»');
    check((await hostCard.locator('.feed-card__title').textContent()).trim() === 'Ануар Тлегенов', 'title ведущего не «Ануар Тлегенов»');
    check((await hostCard.locator('.feed-card__more').getAttribute('href')) === '/u/curator', 'ссылка ведущего ведёт не на /u/curator');
    check((await hostCard.locator('.club-event').count()) === 3, 'в блоке ведущего не 3 события');
    const hostTexts = (await hostCard.locator('.club-event__text').allTextContents()).map((t) => t.trim());
    check(hostTexts.some((t) => t.includes('Анонсировал стрим «Финальное обсуждение на Twitch»')), 'в блоке ведущего нет стрима');
    check(hostTexts.some((t) => t.includes('Стартовал показ «После полуночи»')), 'в блоке ведущего нет показа');
    check(hostTexts.some((t) => t.includes('Сделал подборку «Ночь города»')), 'в блоке ведущего нет подборки');

    const collectionCard = page.locator('.feed-card').nth(2);
    check((await collectionCard.locator('.feed-card__eyebrow').textContent()).trim() === 'Подборка · 2 новых фильма', 'eyebrow подборки неверный');
    check((await collectionCard.locator('.feed-card__title').textContent()).trim() === 'Ночь города', 'title подборки не «Ночь города»');
    check((await collectionCard.locator('.feed-card__more').getAttribute('href')) === '/p/night-city', 'ссылка подборки ведёт не на /p/night-city');
    check((await collectionCard.locator('.film-line').count()) === 2, 'в карточке подборки не 2 фильма');
    const collectionLines = collectionCard.locator('.film-line');
    check((await collectionLines.nth(0).locator('.film-line__title').textContent()).trim() === 'Соучастник', 'первый фильм подборки не «Соучастник»');
    check((await collectionLines.nth(1).locator('.film-line__title').textContent()).trim() === 'Зодиак', 'второй фильм подборки не «Зодиак»');
    check((await collectionLines.nth(0).locator('.film-line__meta').textContent()).trim() === '2004 · триллер', 'метаданные «Соучастника» неверные');
    check((await collectionLines.nth(0).getAttribute('href')) === '/films/collateral', 'ссылка «Соучастника» неверная');
    check((await collectionLines.nth(1).getAttribute('href')) === '/films/zodiac', 'ссылка «Зодиака» неверная');

    const playlistCard = page.locator('.feed-card').nth(3);
    check((await playlistCard.locator('.feed-card__eyebrow').textContent()).trim() === 'Плейлист · новый фильм', 'eyebrow плейлиста неверный');
    check((await playlistCard.locator('.feed-card__title').textContent()).trim() === 'Дорога домой', 'title плейлиста не «Дорога домой»');
    check((await playlistCard.locator('.feed-card__more').getAttribute('href')) === '/p/doroga-domoy', 'ссылка плейлиста ведёт не на /p/doroga-domoy');
    check((await playlistCard.locator('.film-line').count()) === 1, 'в карточке плейлиста не 1 фильм');
    check((await playlistCard.locator('.film-line__title').textContent()).trim() === 'Драйв', 'фильм плейлиста не «Драйв»');
    check((await playlistCard.locator('.film-line').getAttribute('href')) === '/films/drive', 'ссылка «Драйва» неверная');

    // Фильтры в «Моём».
    await chip('Клубы').click();
    check((await page.locator('.feed-card').count()) === 2, 'фильтр «Клубы» даёт не 2 карточки');
    check((await page.locator('.feed-card.club-feed').count()) === 1, 'в «Клубах» нет блока клуба');
    check((await page.locator('.feed-card .host-avatar').count()) === 1, 'в «Клубах» нет блока ведущего');
    await chip('Подборки').click();
    check((await page.locator('.feed-card').count()) === 2, 'фильтр «Подборки» даёт не 2 карточки');
    check((await page.locator('.feed-card.club-feed').count()) === 0, 'в «Подборках» остался клуб');
    await chip('Отзывы').click();
    await page.waitForSelector('.empty-state', { timeout: 5000 });
    check((await page.locator('.empty-state__title').textContent()).trim() === 'Пока пусто', 'пустой фильтр без заголовка «Пока пусто»');
    check((await page.locator('.empty-state__text').textContent()).trim() === 'В этом фильтре пока нет событий.', 'неверный текст пустого фильтра');
    const showAll = page.locator('.empty-state button');
    check((await showAll.textContent()).trim() === 'Показать всё', 'нет кнопки «Показать всё»');
    await showAll.click();
    check((await page.locator('.feed-card').count()) === 4, '«Показать всё» не вернуло 4 карточки');
    check((await page.locator('.feed-tools').count()) === 1, 'панель ленты скрылась в пустом фильтре');

    // Режим «Платформа».
    await platformTab.click();
    check((await platformTab.getAttribute('aria-selected')) === 'true', '«Платформа» не стала выбранной');
    check((await platformTab.evaluate((el) => el.classList.contains('is-active'))), '«Платформа» без .is-active');
    check((await page.locator('.feed-card').count()) === 19, `в «Платформе» не 19 карточек: ${await page.locator('.feed-card').count()}`);
    const platformClub = page.locator('.feed-card').nth(0);
    check((await platformClub.evaluate((el) => el.classList.contains('club-feed'))), 'первая карточка платформы не клуб');
    const platformClubText = await platformClub.textContent();
    check(platformClubText.includes('Стартовал показ «После полуночи»'), 'в блоке клуба платформы нет анонса');
    check(platformClubText.includes('Анонсировал стрим «Финальное обсуждение на Twitch»'), 'в блоке клуба платформы нет главного материала');
    check((await platformClub.locator('.feed-card__more').getAttribute('href')) === '/club/kino-club/screenings/active', 'ссылка клуба платформы неверная');
    const platformCollection = page.locator('.feed-card').nth(1);
    check((await platformCollection.locator('.feed-card__eyebrow').textContent()).trim() === 'Подборка · 2 новых фильма', 'eyebrow подборки платформы неверный');
    check((await platformCollection.locator('.feed-card__title').textContent()).trim() === 'Ночь города', 'title подборки платформы неверный');
    check((await page.locator('.feed-card.feed-review').count()) === 17, 'в «Платформе» не 17 отзывов');
    const review = page.locator('.feed-card.feed-review').first();
    check((await review.locator('.feed-card__eyebrow').textContent()).trim().startsWith('Отзыв · '), 'eyebrow отзыва неверный');
    check((await review.locator('.feed-card__title').textContent()).trim().length > 0, 'у отзыва нет названия фильма');
    check((await review.locator('.review__score').count()) === 1, 'у отзыва нет оценки');
    check((await review.locator('.feed-card__text').count()) === 1, 'у отзыва нет фрагмента текста');
    const reviewHref = await review.locator('.feed-card__more').getAttribute('href');
    check(/^\/films\/[^/]+#reviews-title$/.test(reviewHref || ''), `ссылка отзыва неверная: ${reviewHref}`);
    const platformText = await page.locator('main').textContent();
    check(!platformText.includes('Тихий разговор о том, что не сказано вслух'), 'в «Платформе» есть свой отзыв Марии');
    check(!platformText.includes('Дорога домой'), 'в «Платформе» есть «Дорога домой»');
    check(!platformText.includes('Ночные города'), 'в «Платформе» есть «Ночные города»');

    await chip('Отзывы').click();
    check((await page.locator('.feed-card').count()) === 17, 'фильтр «Отзывы» в «Платформе» даёт не 17 карточек');
    check((await page.locator('.feed-card.feed-review').count()) === 17, 'в фильтре «Отзывы» есть не только отзывы');
    await chip('Подборки').click();
    check((await page.locator('.feed-card').count()) === 1, 'фильтр «Подборки» в «Платформе» даёт не 1 карточку');
    check((await page.locator('.feed-card.club-feed').count()) === 0, 'в «Подборках» платформы остался клуб');
    await chip('Клубы').click();
    check((await page.locator('.feed-card').count()) === 1, 'фильтр «Клубы» в «Платформе» даёт не 1 блок');
    check((await page.locator('.feed-card.club-feed').count()) === 1, 'в «Клубах» платформы нет блока клуба');

    // Фильтр сохраняется при смене режима и сбрасывает порцию.
    await chip('Отзывы').click();
    await mineTab.click();
    check((await chip('Отзывы').getAttribute('aria-pressed')) === 'true', 'фильтр не сохранился при смене режима');
    check((await page.locator('.empty-state').count()) === 1, 'в «Моём» с фильтром «Отзывы» нет пустого состояния');
    await chip('Всё').click();
    check((await page.locator('.feed-card').count()) === 4, 'после сброса фильтра в «Моём» не 4 карточки');

    // Подгрузка по 20 в «Платформе».
    await resetDemo(page);
    await page.evaluate(() => {
      const state = JSON.parse(localStorage.getItem('anoir.demo.v1'));
      const template = state.data.film_notes.find((note) => note.id === 'note-seven-pavel');
      for (let i = 1; i <= 6; i += 1) {
        state.data.film_notes.push({
          ...template,
          id: `note-feed-extra-${i}`,
          film_id: i % 2 === 0 ? 'drive' : 'seven',
          text: `Дополнительный отзыв ленты ${i}`,
          created_at: '2026-12-25T08:00:00Z',
          updated_at: '2026-12-25T08:00:00Z',
          is_published: true,
          deleted_at: null,
        });
      }
      localStorage.setItem('anoir.demo.v1', JSON.stringify(state));
    });
    await page.goto(`${baseUrl}/feed`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.feed-card', { timeout: 10000 });
    await platformTab.click();
    check((await page.locator('.feed-card').count()) === 20, 'первая порция «Платформы» не 20 карточек');
    check((await page.locator('button, a').filter({ hasText: 'Показать ещё' }).count()) === 0, 'есть кнопка «Показать ещё»');
    await page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight));
    await page.waitForFunction(() => document.querySelectorAll('.feed-card').length === 25, null, { timeout: 5000 });
    check((await page.locator('.feed-card').count()) === 25, 'прокрутка не догрузила все 25 карточек');

    // Пустое «Моё» без отслеживаний.
    await resetDemo(page);
    await page.evaluate(() => {
      const state = JSON.parse(localStorage.getItem('anoir.demo.v1'));
      state.data.playlist_follows = [];
      state.data.club_follows = [];
      state.data.influencer_follows = [];
      localStorage.setItem('anoir.demo.v1', JSON.stringify(state));
    });
    await page.goto(`${baseUrl}/feed`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.empty-state', { timeout: 10000 });
    check((await page.locator('.empty-state__title').textContent()).trim() === 'Пока пусто', 'пустое «Моё» без заголовка');
    const emptyText = (await page.locator('.empty-state__text').textContent()).trim();
    check(
      emptyText === 'Здесь появятся обновления клубов, ведущих, подборок и плейлистов, за которыми вы следите. Переключитесь на «Платформу», чтобы увидеть события всего клуба.',
      `неверный текст пустого «Моё»: ${emptyText}`,
    );
    const emptyLink = page.locator('.empty-state a.btn.btn--primary.btn--block');
    check((await emptyLink.textContent()).trim() === 'Найти подборку', 'нет ссылки «Найти подборку»');
    check((await emptyLink.getAttribute('href')) === '/films', '«Найти подборку» ведёт не на /films');
    check((await page.locator('.feed-tools .seg').count()) === 1, 'панель режима скрылась в пустом «Моём»');
    check((await page.locator('.feed-tools .filters').count()) === 1, 'панель фильтров скрылась в пустом «Моём»');

    // Переходы по ссылкам карточек.
    await resetDemo(page);
    await page.goto(`${baseUrl}/feed`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.feed-card', { timeout: 10000 });
    await page.locator('.feed-card.club-feed .feed-card__more').click();
    await page.waitForURL((url) => url.pathname === '/club/kino-club/screenings/active', { timeout: 5000 });
    await page.goto(`${baseUrl}/feed`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.feed-card', { timeout: 10000 });
    await page.locator('.feed-card .host-avatar').locator('xpath=ancestor::article').locator('.feed-card__more').click();
    await page.waitForURL((url) => url.pathname === '/u/curator', { timeout: 5000 });
    await page.goto(`${baseUrl}/feed`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.feed-card', { timeout: 10000 });
    await page.locator('.feed-card').nth(2).locator('.film-line').first().click();
    await page.waitForURL((url) => url.pathname === '/films/collateral', { timeout: 5000 });
    await page.goto(`${baseUrl}/feed`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.feed-card', { timeout: 10000 });
    await page.locator('.feed-card').nth(3).locator('.film-line').click();
    await page.waitForURL((url) => url.pathname === '/films/drive', { timeout: 5000 });
    await page.goto(`${baseUrl}/feed`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.feed-card', { timeout: 10000 });
    await page.locator('.feed-card').nth(2).locator('.feed-card__more').click();
    await page.waitForURL((url) => url.pathname === '/p/night-city', { timeout: 5000 });
    await resetDemo(page);
  });

  await runBehavior(browser, baseUrl, allViolations, 'страница ведущего: профиль, показ, клуб, подборки и отписка', async (page) => {
    await resetDemo(page);
    await page.goto(`${baseUrl}/u/curator`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.profile-head__name', { timeout: 10000 });
    check((await page.locator('.topbar .brand').count()) === 1, 'на /u/curator нет бренда в .topbar');
    check((await page.locator('.topbar .iconbtn[aria-label="Профиль"]').count()) === 1, 'на /u/curator нет кнопки профиля');
    check((await page.locator('.actionbar').count()) === 0, 'на /u/curator осталась .actionbar');
    check((await page.locator('.tab.is-active').textContent()).trim() === 'Картотека', 'на /u/curator не активна «Картотека»');
    check(await page.evaluate(() => document.body.classList.contains('influencer-page')), 'на /u/curator нет body.influencer-page');
    check((await page.locator('.profile-head__name').textContent()).trim() === 'Ануар Тлегенов', 'неверное имя ведущего');
    check((await page.locator('.profile-head__role').textContent()).trim() === 'Ведущий клуба', 'неверная роль ведущего');
    check((await page.locator('.profile-head__bio').textContent()).trim() === 'Ведущий киноклуба. Подборки и показы.', 'неверное описание ведущего');
    const hostPhoto = page.locator('img.profile-head__photo');
    check((await hostPhoto.count()) === 1, 'на /u/curator нет фото ведущего');
    check((await hostPhoto.getAttribute('src')) === 'demo-photos/curator.jpg', 'неверный src фото ведущего');
    check((await hostPhoto.getAttribute('alt')) === 'Фото ведущего Ануара Тлегенова', 'неверный alt фото ведущего');
    const hostPhotoBox = await hostPhoto.boundingBox();
    check(hostPhotoBox && Math.abs(hostPhotoBox.width - 56) < 0.5 && Math.abs(hostPhotoBox.height - 56) < 0.5, `фото ведущего не 56×56: ${JSON.stringify(hostPhotoBox)}`);

    const follow = page.locator('.profile-follow');
    check((await follow.textContent()).trim() === 'Добавлено', 'кнопка слежения у ведущего не «Добавлено»');
    check(await follow.evaluate((el) => el.classList.contains('is-on')), 'кнопка «Добавлено» у ведущего без .is-on');
    check((await follow.getAttribute('aria-pressed')) === 'true', 'кнопка «Добавлено» у ведущего с aria-pressed не true');

    const hero = page.locator('main .hero-card');
    check((await hero.count()) === 1, 'на /u/curator нет карточки активного показа');
    check((await hero.locator('.hero-card__eyebrow').textContent()).trim() === 'Сейчас в клубе', 'неверная метка показа');
    check((await hero.locator('.deadline').textContent()).trim() === 'Осталось 14 дней', 'неверный срок показа');
    check((await hero.locator('.hero-card__title').textContent()).trim() === 'После полуночи', 'неверный фильм показа');
    check((await hero.locator('.hero-card__lead').textContent()).trim() === 'Медленное кино о ночном городе и разговор о финале.', 'неверное пояснение ведущего');
    const heroPoster = hero.locator('.hero-card__poster img');
    check((await heroPoster.count()) === 1 && (await heroPoster.getAttribute('src')).includes('cycle-past-midnight'), 'нет постера показа');
    const heroPosterBox = await hero.locator('.hero-card__poster').boundingBox();
    check(heroPosterBox && Math.abs(heroPosterBox.width - 76) < 0.5, `ширина постера показа не 76: ${JSON.stringify(heroPosterBox)}`);
    check((await hero.locator('.hero-card__count').textContent()).trim() === '128', 'неверное число добавивших');
    check((await hero.locator('.hero-card__count').getAttribute('aria-label')) === 'Добавили: 128', 'неверный aria-label числа добавивших');
    const openScreening = hero.locator('a.btn.btn--primary.btn--sm');
    check((await openScreening.textContent()).trim() === 'Открыть показ →', 'неверная кнопка «Открыть показ →»');
    check((await openScreening.getAttribute('href')) === '/club/kino-club/screenings/active', 'ссылка «Открыть показ →» неверная');

    const clubRow = page.locator('main .list-card a.list-row');
    check((await clubRow.count()) === 1, 'на /u/curator нет строки клуба');
    check((await clubRow.getAttribute('href')) === '/club/kino-club', 'строка клуба ведёт не на /club/kino-club');
    check((await clubRow.locator('.list-row__title').textContent()).trim() === 'Киноклуб', 'неверное название клуба в строке');
    check((await clubRow.locator('.list-row__meta').textContent()).trim() === 'Описание клуба и архив показов', 'неверная мета строки клуба');
    check((await clubRow.locator('.list-row__go').textContent()).trim() === '→', 'нет стрелки строки клуба');

    const collections = page.locator('section[aria-labelledby="collections-title"]');
    check((await collections.locator('.section-title').textContent()).trim() === 'Подборки ведущего', 'неверный заголовок подборок ведущего');
    check((await collections.locator('.mini').count()) === 2, 'у ведущего не 2 подборки');
    check((await collections.locator('button').count()) === 0, 'под подборками ведущего есть кнопки слежения');
    const minis = await collections.locator('.mini').evaluateAll((els) =>
      els.map((el) => ({
        href: el.getAttribute('href'),
        number: el.querySelector('.mini__title b')?.textContent.trim(),
        title: el.querySelector('.mini__title')?.textContent.replace(/\s+/g, ' ').trim(),
        meta: el.querySelector('.mini__meta')?.textContent.trim(),
        images: el.querySelectorAll('.mini__collage img').length,
      })),
    );
    check(minis.length === 2, 'не удалось прочитать карточки подборок ведущего');
    check(minis[0].href === '/p/night-city' && minis[0].number === '01' && minis[0].title.includes('Ночь города'), `неверная первая подборка: ${JSON.stringify(minis[0])}`);
    check(minis[1].href === '/p/quiet-endings' && minis[1].number === '02' && minis[1].title.includes('Тихие финалы'), `неверная вторая подборка: ${JSON.stringify(minis[1])}`);
    check(minis.every((item) => item.meta === 'Ведущий · Ануар' && item.images === 4), `неверные мета или коллаж подборок: ${JSON.stringify(minis)}`);

    // Лист подтверждения: отмена, Escape и клик по фону ничего не меняют.
    await follow.click();
    await page.waitForSelector('.sheet[role="dialog"][aria-modal="true"]', { timeout: 5000 });
    check((await page.locator('.sheet__title').textContent()).trim() === 'Перестать следить?', 'неверный заголовок листа отписки от ведущего');
    const sheetLabelId = await page.locator('.sheet').getAttribute('aria-labelledby');
    check(Boolean(sheetLabelId) && (await page.locator(`#${sheetLabelId}`).count()) === 1, 'лист отписки без aria-labelledby');
    check((await page.locator('.sheet__actions .btn--secondary').textContent()).trim() === 'Перестать следить', 'нет кнопки «Перестать следить»');
    check((await page.locator('.sheet__actions .btn--line').textContent()).trim() === 'Отмена', 'нет кнопки «Отмена»');
    await page.getByRole('button', { name: 'Отмена' }).click();
    check((await page.locator('.sheet').count()) === 0, '«Отмена» не закрыла лист');
    check((await follow.textContent()).trim() === 'Добавлено', '«Отмена» изменила кнопку ведущего');
    await follow.click();
    await page.waitForSelector('.sheet', { timeout: 5000 });
    await page.keyboard.press('Escape');
    check((await page.locator('.sheet').count()) === 0, 'Escape не закрыл лист ведущего');
    check((await follow.textContent()).trim() === 'Добавлено', 'Escape изменил кнопку ведущего');
    await follow.click();
    await page.waitForSelector('.sheet', { timeout: 5000 });
    await page.locator('.sheet-scrim').click({ position: { x: 5, y: 5 } });
    check((await page.locator('.sheet').count()) === 0, 'клик по фону не закрыл лист ведущего');
    check((await follow.textContent()).trim() === 'Добавлено', 'клик по фону изменил кнопку ведущего');

    await follow.click();
    await page.waitForSelector('.sheet', { timeout: 5000 });
    await page.getByRole('button', { name: 'Перестать следить' }).click();
    await page.waitForFunction(() => !document.querySelector('.profile-follow')?.classList.contains('is-on'), null, { timeout: 5000 });
    check((await follow.textContent()).trim() === 'Добавить к себе', 'после отписки от ведущего кнопка не «Добавить к себе»');
    check((await follow.getAttribute('aria-pressed')) === 'false', 'после отписки от ведущего aria-pressed не false');
    let data = await demoData(page);
    check(!data.influencer_follows.some((f) => f.user_id === 'maria' && f.influencer_id === 'curator'), 'отписка от ведущего не удалила запись');
    await page.goto(`${baseUrl}/feed`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.feed-card', { timeout: 10000 });
    check((await page.locator('.feed-card').count()) === 3, `после отписки от ведущего в «Моём» не 3 карточки: ${await page.locator('.feed-card').count()}`);
    check((await page.locator('.feed-card .host-avatar').count()) === 0, 'блок ведущего остался в «Моём» после отписки');
    await page.goto(`${baseUrl}/u/curator`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.profile-follow', { timeout: 10000 });
    check((await page.locator('.profile-follow').textContent()).trim() === 'Добавить к себе', 'отписка от ведущего не сохранилась после reload');
    await page.locator('.profile-follow').click();
    await page.waitForFunction(() => document.querySelector('.profile-follow')?.classList.contains('is-on'), null, { timeout: 5000 });
    check((await page.locator('.profile-follow').textContent()).trim() === 'Добавлено', 'повторная подписка на ведущего не вернула «Добавлено»');
    data = await demoData(page);
    const hostFollow = data.influencer_follows.find((f) => f.user_id === 'maria' && f.influencer_id === 'curator');
    check(hostFollow && hostFollow.created_at === '2026-12-25T09:00:00Z', 'повторная подписка на ведущего записала не DEMO_NOW');
    await page.goto(`${baseUrl}/feed`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.feed-card', { timeout: 10000 });
    check((await page.locator('.feed-card').count()) === 4, 'повторная подписка на ведущего не вернула 4 карточки');
    check((await page.locator('.feed-card .host-avatar').count()) === 1, 'блок ведущего не вернулся в «Моё»');

    // Нет активного показа: карточки показа нет, мета строки клуба меняется.
    await resetDemo(page);
    await page.evaluate(() => {
      const state = JSON.parse(localStorage.getItem('anoir.demo.v1'));
      for (const screening of state.data.club_screenings) screening.status = 'archive';
      localStorage.setItem('anoir.demo.v1', JSON.stringify(state));
    });
    await page.goto(`${baseUrl}/u/curator`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.profile-head__name', { timeout: 10000 });
    check((await page.locator('main .hero-card').count()) === 0, 'без активного показа .hero-card осталась на /u/curator');
    check((await page.locator('.list-row__meta').textContent()).trim() === 'Архив показов и правила клуба', 'без активного показа мета строки клуба неверная');

    // Заглушка фото с инициалами «АТ».
    await resetDemo(page);
    await page.evaluate(() => {
      const state = JSON.parse(localStorage.getItem('anoir.demo.v1'));
      state.data.users.find((user) => user.id === 'curator').avatar_url = '';
      localStorage.setItem('anoir.demo.v1', JSON.stringify(state));
    });
    await page.goto(`${baseUrl}/u/curator`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.profile-head__photo.avatar-fallback', { timeout: 10000 });
    const fallbackHost = page.locator('.profile-head__photo.avatar-fallback');
    check((await fallbackHost.textContent()).trim() === 'АТ', 'заглушка фото ведущего без инициалов «АТ»');
    const fallbackHostBox = await fallbackHost.boundingBox();
    check(fallbackHostBox && Math.abs(fallbackHostBox.width - 56) < 0.5 && Math.abs(fallbackHostBox.height - 56) < 0.5, `заглушка фото ведущего не 56×56: ${JSON.stringify(fallbackHostBox)}`);

    await page.goto(`${baseUrl}/u/nope`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.empty-state__title', { timeout: 10000 });
    check((await page.locator('.empty-state__title').textContent()).trim() === 'Ведущий не найден', 'нет сообщения «Ведущий не найден»');
    const hostBack = page.locator('.empty-state a.btn');
    check((await hostBack.textContent()).trim() === 'В картотеку', 'нет ссылки «В картотеку» у ведущего');
    check((await hostBack.getAttribute('href')) === '/films', 'ссылка «В картотеку» у ведущего ведёт не на /films');
    await resetDemo(page);
  });

  await runBehavior(browser, baseUrl, allViolations, 'клуб: шапка, показ, архив, отписка и состояния', async (page) => {
    await resetDemo(page);
    await page.goto(`${baseUrl}/club/kino-club`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.actionbar__title', { timeout: 10000 });
    check((await page.locator('.actionbar__title').textContent()).trim() === 'Киноклуб', 'неверный заголовок клуба');
    check((await page.locator('.actionbar .back').count()) === 1, 'на /club/kino-club нет кнопки «Назад»');
    check(await page.evaluate(() => document.body.classList.contains('club-page')), 'на /club/kino-club нет body.club-page');
    check((await page.locator('.tab.is-active').textContent()).trim() === 'Картотека', 'на /club/kino-club не активна «Картотека»');
    check((await page.locator('.topbar').count()) === 0, 'на /club/kino-club осталась .topbar');

    const leader = page.locator('.leader-card.club-host');
    check((await leader.count()) === 1, 'на /club/kino-club нет строки ведущего');
    check((await leader.getAttribute('href')) === '/u/curator', 'строка ведущего ведёт не на /u/curator');
    const leaderPhoto = leader.locator('img.leader-card__photo');
    check((await leaderPhoto.count()) === 1, 'в строке ведущего нет фото');
    check((await leaderPhoto.getAttribute('src')) === 'demo-photos/curator.jpg', 'неверный src фото ведущего в клубе');
    check((await leaderPhoto.getAttribute('alt')) === 'Фото ведущего Ануара Тлегенова', 'неверный alt фото ведущего в клубе');
    const leaderPhotoBox = await leaderPhoto.boundingBox();
    check(leaderPhotoBox && Math.abs(leaderPhotoBox.width - 44) < 0.5 && Math.abs(leaderPhotoBox.height - 44) < 0.5, `фото ведущего в клубе не 44×44: ${JSON.stringify(leaderPhotoBox)}`);
    check((await leader.locator('.leader-card__role').textContent()).trim() === 'Ведущий клуба', 'неверная роль ведущего в клубе');
    check((await leader.locator('.leader-card__name').textContent()).trim() === 'Ануар Тлегенов', 'неверное имя ведущего в клубе');
    check((await leader.locator('.leader-card__go').textContent()).trim() === '→', 'нет стрелки ведущего в клубе');

    const hero = page.locator('main .hero-card');
    check((await hero.count()) === 1, 'на /club/kino-club нет карточки активного показа');
    check((await hero.locator('.hero-card__eyebrow').textContent()).trim() === 'Сейчас в клубе', 'неверная метка показа в клубе');
    check((await hero.locator('.deadline').textContent()).trim() === 'Осталось 14 дней', 'неверный срок показа в клубе');
    check((await hero.locator('.hero-card__title').textContent()).trim() === 'После полуночи', 'неверный фильм показа в клубе');
    check((await hero.locator('.hero-card__lead').textContent()).trim() === 'Медленное кино о ночном городе и разговор о финале.', 'неверное пояснение ведущего в клубе');
    const poster = hero.locator('.hero-card__poster');
    check((await poster.locator('img').count()) === 1 && (await poster.locator('img').getAttribute('src')).includes('cycle-past-midnight'), 'нет постера показа в клубе');
    const posterBox = await poster.boundingBox();
    check(posterBox && Math.abs(posterBox.width - 76) < 0.5, `ширина постера показа в клубе не 76: ${JSON.stringify(posterBox)}`);
    check((await hero.locator('.hero-card__count').textContent()).trim() === '128', 'неверное число добавивших в клубе');
    check((await hero.locator('.hero-card__count').getAttribute('aria-label')) === 'Добавили: 128', 'неверный aria-label числа добавивших в клубе');
    const openScreening = hero.locator('a.btn.btn--primary.btn--sm');
    check((await openScreening.textContent()).trim() === 'Открыть показ →', 'неверная кнопка «Открыть показ →» в клубе');
    check((await openScreening.getAttribute('href')) === '/club/kino-club/screenings/active', 'ссылка «Открыть показ →» в клубе неверная');

    const follow = page.locator('main .btn.btn--line.btn--block');
    check((await follow.count()) === 1, 'на /club/kino-club нет кнопки слежения');
    check((await follow.textContent()).trim() === 'Добавлено', 'кнопка слежения за клубом не «Добавлено»');
    check(await follow.evaluate((el) => el.classList.contains('is-on')), 'кнопка «Добавлено» клуба без .is-on');
    check((await follow.getAttribute('aria-pressed')) === 'true', 'кнопка «Добавлено» клуба с aria-pressed не true');

    const archive = page.locator('section[aria-labelledby="archive-title"]');
    check((await archive.locator('.section-title').textContent()).trim() === 'Архив показов', 'неверный заголовок архива показов');
    check((await archive.locator('.meta').textContent()).trim() === '3 показа', 'неверная подпись числа показов в архиве');
    check((await archive.locator('.film-list__item').count()) === 3, 'в архиве не 3 показа');
    const archiveRows = await archive.locator('.film-list__item').evaluateAll((els) =>
      els.map((el) => ({
        href: el.getAttribute('href'),
        title: el.querySelector('.film-list__title')?.textContent.trim(),
        meta: el.querySelector('.film-list__meta')?.textContent.trim(),
        chip: el.querySelector('.status-chip')?.textContent.trim(),
        poster: el.querySelector('.film-list__poster')?.getAttribute('src'),
      })),
    );
    check(
      JSON.stringify(archiveRows.map((row) => [row.title, row.meta, row.href, row.chip])) ===
        JSON.stringify([
          ['Семь', '1995 · 10 ноя — 23 ноя', '/club/kino-club/screenings/seven', 'Архив'],
          ['Драйв', '2011 · 27 окт — 9 ноя', '/club/kino-club/screenings/drive', 'Архив'],
          ['Зодиак', '2007 · 13 окт — 26 окт', '/club/kino-club/screenings/zodiac', 'Архив'],
        ]),
      `неверные строки архива показов: ${JSON.stringify(archiveRows)}`,
    );
    check(archiveRows.every((row) => Boolean(row.poster)), 'в архиве показов нет постеров');

    await follow.click();
    await page.waitForSelector('.sheet[role="dialog"][aria-modal="true"]', { timeout: 5000 });
    check((await page.locator('.sheet__title').textContent()).trim() === 'Перестать следить?', 'неверный заголовок листа отписки от клуба');
    const sheetLabelId = await page.locator('.sheet').getAttribute('aria-labelledby');
    check(Boolean(sheetLabelId) && (await page.locator(`#${sheetLabelId}`).count()) === 1, 'лист отписки от клуба без aria-labelledby');
    check((await page.locator('.sheet__actions .btn--secondary').textContent()).trim() === 'Перестать следить', 'в листе клуба нет кнопки «Перестать следить»');
    check((await page.locator('.sheet__actions .btn--line').textContent()).trim() === 'Отмена', 'в листе клуба нет кнопки «Отмена»');
    await page.getByRole('button', { name: 'Отмена' }).click();
    check((await page.locator('.sheet').count()) === 0, '«Отмена» не закрыла лист клуба');
    check((await follow.textContent()).trim() === 'Добавлено', '«Отмена» изменила кнопку клуба');
    await follow.click();
    await page.waitForSelector('.sheet', { timeout: 5000 });
    await page.keyboard.press('Escape');
    check((await page.locator('.sheet').count()) === 0, 'Escape не закрыл лист клуба');
    check((await follow.textContent()).trim() === 'Добавлено', 'Escape изменил кнопку клуба');
    await follow.click();
    await page.waitForSelector('.sheet', { timeout: 5000 });
    await page.locator('.sheet-scrim').click({ position: { x: 5, y: 5 } });
    check((await page.locator('.sheet').count()) === 0, 'клик по фону не закрыл лист клуба');
    check((await follow.textContent()).trim() === 'Добавлено', 'клик по фону изменил кнопку клуба');

    await follow.click();
    await page.waitForSelector('.sheet', { timeout: 5000 });
    await page.getByRole('button', { name: 'Перестать следить' }).click();
    await page.waitForFunction(() => !document.querySelector('main .btn.btn--line.btn--block')?.classList.contains('is-on'), null, { timeout: 5000 });
    check((await follow.textContent()).trim() === 'Добавить к себе', 'после отписки от клуба кнопка не «Добавить к себе»');
    check((await follow.getAttribute('aria-pressed')) === 'false', 'после отписки от клуба aria-pressed не false');
    let data = await demoData(page);
    check(!data.club_follows.some((f) => f.user_id === 'maria' && f.club_id === 'kino-club'), 'отписка от клуба не удалила запись');
    await page.goto(`${baseUrl}/feed`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.feed-card', { timeout: 10000 });
    check((await page.locator('.feed-card').count()) === 3, `после отписки от клуба в «Моём» не 3 карточки: ${await page.locator('.feed-card').count()}`);
    check((await page.locator('.feed-card.club-feed').count()) === 0, 'блок клуба остался в «Моём» после отписки');
    await page.goto(`${baseUrl}/club/kino-club`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('main .btn.btn--line.btn--block', { timeout: 10000 });
    check((await page.locator('main .btn.btn--line.btn--block').textContent()).trim() === 'Добавить к себе', 'отписка от клуба не сохранилась после reload');
    await page.locator('main .btn.btn--line.btn--block').click();
    await page.waitForFunction(() => document.querySelector('main .btn.btn--line.btn--block')?.classList.contains('is-on'), null, { timeout: 5000 });
    check((await page.locator('main .btn.btn--line.btn--block').textContent()).trim() === 'Добавлено', 'повторная подписка на клуб не вернула «Добавлено»');
    data = await demoData(page);
    const clubFollow = data.club_follows.find((f) => f.user_id === 'maria' && f.club_id === 'kino-club');
    check(clubFollow && clubFollow.created_at === '2026-12-25T09:00:00Z', 'повторная подписка на клуб записала не DEMO_NOW');
    await page.goto(`${baseUrl}/feed`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.feed-card', { timeout: 10000 });
    check((await page.locator('.feed-card').count()) === 4, 'повторная подписка на клуб не вернула 4 карточки');
    check((await page.locator('.feed-card.club-feed').count()) === 1, 'блок клуба не вернулся в «Моё»');

    // Между показами.
    await resetDemo(page);
    await page.evaluate(() => {
      const state = JSON.parse(localStorage.getItem('anoir.demo.v1'));
      state.data.club_screenings.find((screening) => screening.id === 'active').status = 'archive';
      localStorage.setItem('anoir.demo.v1', JSON.stringify(state));
    });
    await page.goto(`${baseUrl}/club/kino-club`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.waiting.club-waiting', { timeout: 10000 });
    check((await page.locator('.hero-card').count()) === 0, 'между показами .hero-card осталась');
    check((await page.locator('.waiting.club-waiting').getAttribute('role')) === 'status', 'у .club-waiting нет role=status');
    check((await page.locator('.waiting__title').textContent()).trim() === 'Сейчас показа нет', 'неверный заголовок ожидания показа');
    check((await page.locator('.waiting__text').textContent()).trim() === 'Следующий показ появится здесь. Архив показов остаётся открытым.', 'неверный текст ожидания показа');
    check((await page.locator('section[aria-labelledby="archive-title"] .film-list__item').count()) === 4, 'между показами в архиве не 4 показа');
    check((await page.locator('section[aria-labelledby="archive-title"] .meta').textContent()).trim() === '4 показа', 'между показами неверная подпись числа показов');

    // Пустой архив и отсутствие показов.
    await resetDemo(page);
    await page.evaluate(() => {
      const state = JSON.parse(localStorage.getItem('anoir.demo.v1'));
      state.data.club_screenings = [];
      localStorage.setItem('anoir.demo.v1', JSON.stringify(state));
    });
    await page.goto(`${baseUrl}/club/kino-club`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.waiting.club-waiting', { timeout: 10000 });
    check((await page.locator('.hero-card').count()) === 0, 'без показов .hero-card осталась');
    check((await page.locator('.empty-state__title').textContent()).trim() === 'Архив показов пока пуст', 'нет заголовка пустого архива');
    check((await page.locator('.empty-state__text').textContent()).trim() === 'Здесь появятся прошедшие показы клуба.', 'неверный текст пустого архива');
    check((await page.locator('section[aria-labelledby="archive-title"] .meta').count()) === 0, 'у пустого архива есть счётчик показов');

    // Заглушка фото ведущего в клубе.
    await resetDemo(page);
    await page.evaluate(() => {
      const state = JSON.parse(localStorage.getItem('anoir.demo.v1'));
      state.data.users.find((user) => user.id === 'curator').avatar_url = '';
      localStorage.setItem('anoir.demo.v1', JSON.stringify(state));
    });
    await page.goto(`${baseUrl}/club/kino-club`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.leader-card__photo.avatar-fallback', { timeout: 10000 });
    const fallbackClub = page.locator('.leader-card__photo.avatar-fallback');
    check((await fallbackClub.textContent()).trim() === 'АТ', 'заглушка фото ведущего в клубе без инициалов «АТ»');
    const fallbackClubBox = await fallbackClub.boundingBox();
    check(fallbackClubBox && Math.abs(fallbackClubBox.width - 44) < 0.5 && Math.abs(fallbackClubBox.height - 44) < 0.5, `заглушка фото ведущего в клубе не 44×44: ${JSON.stringify(fallbackClubBox)}`);

    await page.goto(`${baseUrl}/club/nope`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.empty-state__title', { timeout: 10000 });
    check((await page.locator('.empty-state__title').textContent()).trim() === 'Клуб не найден', 'нет сообщения «Клуб не найден»');
    const clubBack = page.locator('.empty-state a.btn');
    check((await clubBack.textContent()).trim() === 'В картотеку', 'нет ссылки «В картотеку» у клуба');
    check((await clubBack.getAttribute('href')) === '/films', 'ссылка «В картотеку» у клуба ведёт не на /films');

    // «Назад» при прямом входе ведёт в картотеку.
    await resetDemo(page);
    await page.goto(`${baseUrl}/club/kino-club`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.actionbar .back', { timeout: 10000 });
    await page.locator('.actionbar .back').click();
    await page.waitForURL((url) => url.pathname === '/films', { timeout: 5000 });
    check(
      !(await page.evaluate(() => document.body.classList.contains('club-page'))),
      'класс club-page не снят при уходе с клуба',
    );
    await resetDemo(page);
  });

  await runBehavior(browser, baseUrl, allViolations, 'показ: шапка, вкладки, «От ведущего», архив, добавление и состояния', async (page) => {
    await resetDemo(page);
    await page.goto(`${baseUrl}/club/kino-club/screenings/active`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.actionbar__title', { timeout: 10000 });
    check((await page.locator('.actionbar__title').textContent()).trim() === 'Показ', 'неверный заголовок показа');
    check((await page.locator('.actionbar .back').count()) === 1, 'на показе нет кнопки «Назад»');
    check(await page.evaluate(() => document.body.classList.contains('screening-page')), 'на показе нет body.screening-page');
    check((await page.locator('.tab.is-active').textContent()).trim() === 'Картотека', 'на показе не активна «Картотека»');
    check((await page.locator('.topbar').count()) === 0, 'на показе осталась .topbar');

    const hero = page.locator('main .screening-hero');
    check((await hero.count()) === 1, 'на показе нет .screening-hero');
    check((await hero.locator('.hero-card__top').count()) === 0, 'у активного показа есть .hero-card__top');
    check((await hero.locator('.deadline').textContent()).trim() === 'Осталось 14 дней', 'неверный срок активного показа');
    check((await hero.locator('.hero-card__title').textContent()).trim() === 'После полуночи', 'неверный фильм показа');
    check((await hero.locator('.hero-card__lead').textContent()).trim() === 'Медленное кино о ночном городе и разговор о финале.', 'неверное пояснение ведущего');
    const posterBox = await hero.locator('.hero-card__poster').boundingBox();
    check(posterBox && Math.abs(posterBox.width - 76) < 0.5, `ширина постера показа не 76: ${JSON.stringify(posterBox)}`);
    const heroPoster = hero.locator('.hero-card__poster img');
    check((await heroPoster.count()) === 1 && (await heroPoster.getAttribute('src')).includes('cycle-past-midnight'), 'нет постера активного показа');
    const addBtn = hero.locator('.screening-hero__foot .btn');
    check((await addBtn.textContent()).trim() === 'Добавлено · 128', `неверная кнопка добавления: ${(await addBtn.textContent()).trim()}`);
    check(await addBtn.evaluate((el) => el.classList.contains('btn--secondary') && el.classList.contains('btn--sm') && el.classList.contains('is-on')), 'кнопка «Добавлено» без btn--secondary/btn--sm/is-on');
    check((await addBtn.getAttribute('aria-pressed')) === 'true', 'кнопка «Добавлено» с aria-pressed не true');

    const tabs = page.locator('.tabs[role="tablist"][aria-label="Разделы показа"] .tabs__btn');
    check((await tabs.count()) === 3, 'в .tabs не 3 кнопки');
    const tabLabels = await tabs.evaluateAll((els) => els.map((el) => el.textContent.trim()));
    check(JSON.stringify(tabLabels) === JSON.stringify(['От ведущего', 'Обсуждение', 'Вопросы']), `неверный порядок вкладок: ${JSON.stringify(tabLabels)}`);
    check((await tabs.nth(0).evaluate((el) => el.classList.contains('is-active'))) && (await tabs.nth(0).getAttribute('aria-current')) === 'page', 'первая вкладка не активна по умолчанию');
    check((await tabs.nth(1).getAttribute('aria-current')) === null && (await tabs.nth(2).getAttribute('aria-current')) === null, 'у неактивных вкладок есть aria-current');

    const mainMaterial = page.locator('main .main-material');
    check((await mainMaterial.count()) === 1, 'нет главного материала');
    check((await mainMaterial.locator('.main-material__title').textContent()).trim() === 'Финальное обсуждение на Twitch', 'неверный заголовок главного материала');
    check((await mainMaterial.locator('.main-material__text').textContent()).trim() === 'Стрим после окончания показа: разберём финал и ответим на вопросы.', 'неверный текст главного материала');
    const mainLink = mainMaterial.locator('.main-material__btn');
    check((await mainLink.textContent()).trim() === 'Смотреть на Twitch →', 'неверная подпись ссылки главного материала');
    check((await mainLink.getAttribute('href')) === 'https://www.twitch.tv/anoir', 'неверная ссылка главного материала');
    check((await mainMaterial.locator('a, button').filter({ hasText: 'Обсудить' }).count()) === 0, 'у главного материала есть «Обсудить»');

    const posts = page.locator('main .host-feed .host-post');
    check((await posts.count()) === 5, `в ленте ведущего не 5 записей: ${await posts.count()}`);
    const postTitles = await posts.locator('.host-post__title').evaluateAll((els) => els.map((el) => el.textContent.trim()));
    check(
      JSON.stringify(postTitles) === JSON.stringify([
        'С чего начать: три подсказки перед просмотром',
        'Город, который не спит: разбор «После полуночи»',
        'Как снимали сцену в бассейне',
        'Почему в первой сцене так мало света',
        'Смотрим медленно',
      ]),
      `неверный порядок записей ленты: ${JSON.stringify(postTitles)}`,
    );
    const postIds = ['material-tips', 'material-city', 'material-pool', 'material-light', 'material-slow'];
    for (let i = 0; i < 5; i += 1) {
      const isPinned = i < 3;
      check((await posts.nth(i).evaluate((el) => el.classList.contains('host-post--pinned'))) === isPinned, `неверный класс закрепления у записи ${i + 1}`);
      check((await posts.nth(i).locator('.host-post__pin[role="img"][aria-label="Закреплено"][title="Закреплено"]').count()) === (isPinned ? 1 : 0), `неверный значок закрепления у записи ${i + 1}`);
      const more = posts.nth(i).locator('.host-post__more');
      if (i === 1) {
        check((await more.count()) === 1 && (await more.textContent()).trim() === 'Читать эссе на сайте →', 'у записи 2 неверная ссылка на материал');
      } else if (i === 2) {
        check((await more.count()) === 1 && (await more.textContent()).trim() === 'Смотреть видео на YouTube →', 'у записи 3 неверная ссылка на материал');
      } else {
        check((await more.count()) === 0, `у записи ${i + 1} не должно быть ссылки на материал`);
      }
      const discuss = posts.nth(i).locator('.host-post__actions a.btn.btn--line.btn--sm');
      check((await discuss.count()) === 1, `у записи ${i + 1} не одна ссылка «Обсудить»`);
      check((await discuss.textContent()).trim() === 'Обсудить', `у записи ${i + 1} неверная подпись обсуждения`);
      check((await discuss.getAttribute('href')) === `/club/kino-club/screenings/active?tab=posts&post=${postIds[i]}`, `неверная ссылка «Обсудить» у записи ${i + 1}`);
    }

    // «Обсудить» открывает вкладку «Обсуждение» на том же пути.
    await posts.nth(0).locator('.host-post__actions a.btn').click();
    await page.waitForURL((url) => url.pathname === '/club/kino-club/screenings/active' && url.searchParams.get('tab') === 'posts' && url.searchParams.get('post') === 'material-tips', { timeout: 5000 });
    await page.waitForFunction(() => document.querySelectorAll('.tabs__btn')[1]?.classList.contains('is-active'), null, { timeout: 5000 });
    check((await tabs.nth(1).getAttribute('aria-current')) === 'page', 'вкладка «Обсуждение» не получила aria-current после «Обсудить»');
    await page.waitForSelector('.thread-root', { timeout: 10000 });
    check((await page.locator('.thread-root__title').textContent()).trim() === 'С чего начать: три подсказки перед просмотром', 'корень обсуждения открылся не для material-tips');
    check((await page.locator('.post-list__head .meta').last().textContent()).trim() === '12 постов', 'неверный счётчик постов после перехода «Обсудить»');

    // Переключение вкладок мышью.
    await tabs.nth(2).click();
    check((await tabs.nth(2).evaluate((el) => el.classList.contains('is-active'))) && (await tabs.nth(2).getAttribute('aria-current')) === 'page', 'клик по «Вопросы» не активировал вкладку');
    check((await tabs.nth(1).getAttribute('aria-current')) === null, 'старая вкладка не сняла aria-current');
    check((await page.locator('.post-list__head .meta').last().textContent()).trim() === '4 вопроса', 'неверный счётчик вопросов');
    check((await page.locator('.post.question').count()) === 4, 'на вкладке «Вопросы» не 4 вопроса');
    await tabs.nth(0).click();
    check((await tabs.nth(0).evaluate((el) => el.classList.contains('is-active'))) && (await tabs.nth(0).getAttribute('aria-current')) === 'page', 'клик по «От ведущего» не активировал вкладку');
    check((await page.locator('main .host-feed .host-post').count()) === 5, 'после возврата на «От ведущего» лента пропала');

    // Архивный показ открыт без добавления.
    await resetDemo(page);
    await page.goto(`${baseUrl}/club/kino-club/screenings/seven`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.screening-hero', { timeout: 10000 });
    const archiveHero = page.locator('main .screening-hero');
    check((await archiveHero.locator('.hero-card__top .hero-card__eyebrow').textContent()).trim() === 'Архив показа', 'у архива нет метки «Архив показа»');
    check((await archiveHero.locator('.hero-card__top .status-chip').textContent()).trim() === 'Архив', 'у архива нет чипа «Архив»');
    check((await archiveHero.locator('.deadline').textContent()).trim() === 'Завершён 23 ноя', 'неверная дата завершения архива');
    check((await archiveHero.locator('.hero-card__title').textContent()).trim() === 'Семь', 'неверный фильм архивного показа');
    const archiveBtn = archiveHero.locator('.screening-hero__foot .btn');
    check((await archiveBtn.textContent()).trim() === 'Добавлено · 164', `неверная кнопка архива: ${(await archiveBtn.textContent()).trim()}`);
    check(await archiveBtn.evaluate((el) => el.classList.contains('btn--secondary') && el.classList.contains('is-on')), 'кнопка архива без btn--secondary/is-on');
    check((await archiveBtn.getAttribute('aria-pressed')) === 'true', 'кнопка архива с aria-pressed не true');
    check((await page.locator('.closed-block').count()) === 0, 'у архивного показа есть .closed-block');
    await page.waitForSelector('.empty-state__title', { timeout: 10000 });
    check((await page.locator('.empty-state__title').textContent()).trim() === 'Ведущий пока ничего не публиковал', 'нет пустого состояния «От ведущего» в архиве');
    check(
      (await page.locator('.empty-state__text').textContent()).trim() === 'Здесь появятся его посты и ссылки на материалы и мероприятия, которые помогут понять контекст показа.',
      'неверный текст пустого состояния «От ведущего» в архиве',
    );
    await tabs.nth(1).click();
    check((await page.locator('.closed-block').count()) === 0, 'вкладка архива закрыта .closed-block');
    check((await page.locator('.notice__label').textContent()).trim() === 'Показ в архиве', 'в архиве нет метки .notice');
    check((await page.locator('.notice__text').textContent()).trim() === 'Новые посты, ответы и голоса закрыты. Обсуждение и вопросы остаются для чтения.', 'неверный текст .notice в архиве');
    check((await page.locator('.empty-state__title').textContent()).trim() === 'Постов пока нет', 'у архива нет пустого состояния «Постов пока нет»');
    check((await page.locator('.empty-state__text').textContent()).trim() === 'Здесь появятся сообщения участников показа.', 'неверный текст пустого состояния постов в архиве');
    check((await page.locator('.screening-compose').count()) === 0, 'в архиве есть кнопка создания поста');
    await tabs.nth(2).click();
    check((await page.locator('.notice__label').textContent()).trim() === 'Показ в архиве', 'на вкладке вопросов архива нет .notice');
    check((await page.locator('.empty-state__title').textContent()).trim() === 'Вопросов пока нет', 'у архива нет пустого состояния «Вопросов пока нет»');
    check((await page.locator('.empty-state__text').textContent()).trim() === 'Здесь появятся вопросы участников показа.', 'неверный текст пустого состояния вопросов в архиве');
    check((await page.locator('.screening-compose').count()) === 0, 'в архиве есть кнопка «Задать вопрос»');

    // Активный показ без добавления: закрытый блок и добавление к себе.
    await resetDemo(page);
    await page.evaluate(() => {
      const state = JSON.parse(localStorage.getItem('anoir.demo.v1'));
      state.data.club_watches = state.data.club_watches.filter((watch) => !(watch.screening_id === 'active' && watch.user_id === 'maria'));
      state.data.club_screenings.find((screening) => screening.id === 'active').watchers_count = 127;
      if (!state.data.watchlist_items.some((item) => item.user_id === 'maria' && item.film_id === 'after-midnight')) {
        state.data.watchlist_items.push({ user_id: 'maria', film_id: 'after-midnight', created_at: '2026-12-25T09:00:00Z' });
      }
      localStorage.setItem('anoir.demo.v1', JSON.stringify(state));
    });
    const notesBefore = await page.evaluate(() => JSON.parse(localStorage.getItem('anoir.demo.v1')).data.film_notes.length);
    await page.goto(`${baseUrl}/club/kino-club/screenings/active`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.closed-block', { timeout: 10000 });
    const addActive = page.locator('.screening-hero__foot .btn');
    check((await addActive.textContent()).trim() === 'Добавить к себе · 127', `неверная кнопка до добавления: ${(await addActive.textContent()).trim()}`);
    check((await addActive.getAttribute('aria-pressed')) === 'false', 'кнопка «Добавить к себе» с aria-pressed не false');
    check(!(await addActive.evaluate((el) => el.classList.contains('is-on'))), 'кнопка «Добавить к себе» с .is-on');
    check((await page.locator('.closed-block__text').textContent()).trim() === 'Обсуждение откроется после входа и добавления показа к себе', 'неверный текст закрытого блока');
    check((await page.locator('.main-material').count()) === 0 && (await page.locator('.host-feed').count()) === 0, 'до добавления виден материал «От ведущего»');
    await tabs.nth(2).click();
    check((await page.locator('.closed-block').count()) === 1, 'на вкладке «Вопросы» до добавления нет закрытого блока');
    check((await page.locator('.empty-state').count()) === 0, 'на вкладке «Вопросы» до добавления видна заглушка');
    await tabs.nth(0).click();
    await addActive.click();
    await page.waitForFunction(() => document.querySelector('.screening-hero__foot .btn')?.textContent.includes('Добавлено · 128'), null, { timeout: 5000 });
    const addActiveDone = page.locator('.screening-hero__foot .btn');
    check((await addActiveDone.getAttribute('aria-pressed')) === 'true' && (await addActiveDone.evaluate((el) => el.classList.contains('is-on'))), 'после добавления кнопка не в состоянии «Добавлено»');
    check((await page.locator('.closed-block').count()) === 0, 'после добавления .closed-block не исчез');
    check((await page.locator('main .host-feed .host-post').count()) === 5, 'после добавления не открылась лента «От ведущего»');
    const dataAfterAdd = await page.evaluate(() => JSON.parse(localStorage.getItem('anoir.demo.v1')).data);
    const clubWatch = dataAfterAdd.club_watches.find((watch) => watch.screening_id === 'active' && watch.user_id === 'maria');
    check(clubWatch && clubWatch.watched_at === '2026-12-25T09:00:00Z', 'добавление показа не записало club_watch с DEMO_NOW');
    check(dataAfterAdd.club_screenings.find((screening) => screening.id === 'active').watchers_count === 128, 'watchers_count не стал 128');
    check(!dataAfterAdd.watchlist_items.some((item) => item.user_id === 'maria' && item.film_id === 'after-midnight'), 'фильм показа не убран из watchlist_items');
    check(!dataAfterAdd.film_watches.some((watch) => watch.film_id === 'after-midnight'), 'добавление показа создало film_watch');
    check(dataAfterAdd.film_notes.length === notesBefore, 'добавление показа создало заметку');

    await page.goto(`${baseUrl}/watchlist`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.actionbar__title', { timeout: 10000 });
    check(!(await page.locator('main').textContent()).includes('После полуночи'), 'фильм показа остался в «Хочу посмотреть»');
    await page.goto(`${baseUrl}/watched`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.actionbar__title', { timeout: 10000 });
    check((await page.locator('main').textContent()).includes('После полуночи'), 'фильм показа не появился в «Просмотренных»');

    // Нет материалов — пустое состояние «От ведущего».
    await resetDemo(page);
    await page.evaluate(() => {
      const state = JSON.parse(localStorage.getItem('anoir.demo.v1'));
      state.data.club_materials = state.data.club_materials.filter((material) => material.screening_id !== 'active');
      localStorage.setItem('anoir.demo.v1', JSON.stringify(state));
    });
    await page.goto(`${baseUrl}/club/kino-club/screenings/active`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.empty-state__title', { timeout: 10000 });
    check((await page.locator('.empty-state__title').textContent()).trim() === 'Ведущий пока ничего не публиковал', 'без материалов нет пустого состояния «От ведущего»');
    check((await page.locator('.closed-block').count()) === 0, 'у добавленного показа с пустыми материалами есть .closed-block');

    // Неизвестный показ и чужой/неизвестный клуб.
    await page.goto(`${baseUrl}/club/kino-club/screenings/nope`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.empty-state__title', { timeout: 10000 });
    check((await page.locator('.empty-state__title').textContent()).trim() === 'Показ не найден', 'нет сообщения «Показ не найден»');
    const toClub = page.locator('.empty-state a.btn');
    check((await toClub.textContent()).trim() === 'К клубу', 'у «Показ не найден» нет ссылки «К клубу»');
    check((await toClub.getAttribute('href')) === '/club/kino-club', 'ссылка «К клубу» ведёт не на /club/kino-club');
    await page.goto(`${baseUrl}/club/nope/screenings/active`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.empty-state__title', { timeout: 10000 });
    check((await page.locator('.empty-state__title').textContent()).trim() === 'Показ не найден', 'у неизвестного клуба нет «Показ не найден»');
    const toCatalogue = page.locator('.empty-state a.btn');
    check((await toCatalogue.textContent()).trim() === 'В картотеку', 'у неизвестного клуба нет ссылки «В картотеку»');
    check((await toCatalogue.getAttribute('href')) === '/films', 'ссылка «В картотеку» у показа ведёт не на /films');

    // «Назад» при прямом входе ведёт в клуб, а из клуба возвращает в клуб.
    await resetDemo(page);
    await page.goto(`${baseUrl}/club/kino-club/screenings/active`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.actionbar .back', { timeout: 10000 });
    await page.locator('.actionbar .back').click();
    await page.waitForURL((url) => url.pathname === '/club/kino-club', { timeout: 5000 });
    check(!(await page.evaluate(() => document.body.classList.contains('screening-page'))), 'класс screening-page не снят при уходе с показа');
    await page.goto(`${baseUrl}/club/kino-club`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('main .hero-card a.btn--primary', { timeout: 10000 });
    await page.locator('main .hero-card a.btn--primary').click();
    await page.waitForURL((url) => url.pathname === '/club/kino-club/screenings/active', { timeout: 5000 });
    await page.waitForSelector('.actionbar .back', { timeout: 10000 });
    await page.locator('.actionbar .back').click();
    await page.waitForURL((url) => url.pathname === '/club/kino-club', { timeout: 5000 });
    await resetDemo(page);
  });

  await runBehavior(browser, baseUrl, allViolations, 'показ T-15: обсуждение, ответы, голоса и черновики', async (page) => {
    const drafts = (p) => p.evaluate(() => JSON.parse(localStorage.getItem('anoir.screening.drafts.v1') || '{}'));
    await resetDemo(page);

    // Корень записи ленты material-tips и ссылка «К посту в ленте».
    await page.goto(`${baseUrl}/club/kino-club/screenings/active?tab=posts&post=material-tips`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.thread-root', { timeout: 10000 });
    const root = page.locator('.post-list > .thread-root');
    check((await root.count()) === 1 && (await root.getAttribute('id')) === 'host-post', 'корень ведущего не #host-post');
    const photo = root.locator('.post__photo');
    const photoBox = await photo.boundingBox();
    check(photoBox && Math.abs(photoBox.width - 30) < 0.5 && Math.abs(photoBox.height - 30) < 0.5, `фото ведущего не 30×30: ${JSON.stringify(photoBox)}`);
    check((await photo.getAttribute('src')).includes('curator.jpg'), 'у корня не фото ведущего');
    check((await photo.getAttribute('alt')) === 'Фото ведущего Ануара Тлегенова', 'неверный alt фото ведущего');
    const rootName = (await root.locator(':scope > .post__head .review__name').textContent()).replace(/\s+/g, ' ').trim();
    check(rootName === 'Ануар Тлегенов · ведущий', `имя ведущего в корне: ${rootName}`);
    check((await root.locator(':scope > .post__head .review__meta').textContent()).trim() === 'Пост ведущего', 'нет метки «Пост ведущего»');
    check((await root.locator('.thread-root__title').textContent()).trim() === 'С чего начать: три подсказки перед просмотром', 'неверный заголовок корня');
    check((await root.locator(':scope > .post__text').count()) === 0, 'у корня есть тело записи');
    const backLink = root.locator('.post__back');
    check((await backLink.count()) === 1 && (await backLink.textContent()).trim() === '← К посту в ленте', 'нет ссылки «← К посту в ленте»');
    check((await backLink.getAttribute('href')) === '/club/kino-club/screenings/active?tab=feed', 'неверная ссылка «← К посту в ленте»');
    check((await root.locator(':scope > .post__actions .voice-btn').count()) === 0, 'у корня есть кнопка голосования');
    // Свёртка корня: три прямых ответа, видно два, скрыт ответ Ани.
    const rootReplies = root.locator(':scope > .replies > .post.post--reply');
    check((await rootReplies.count()) === 2, `у корня видно не 2 ответа: ${await rootReplies.count()}`);
    const rootMore = root.locator('.replies-more');
    check((await rootMore.count()) === 1 && (await rootMore.textContent()).trim() === 'Показать ответы (1)', 'у корня неверная кнопка свёртки');
    check(!(await root.textContent()).includes('После подсказки про тишину'), 'скрытый ответ Ани уже в DOM');
    await rootMore.click();
    check((await root.locator(':scope > .replies > .post.post--reply').count()) === 3, 'после раскрытия не 3 ответа корня');
    check((await root.locator('.replies-more').count()) === 0, 'кнопка раскрытия корня не исчезла');
    check((await root.textContent()).includes('После подсказки про тишину'), 'после раскрытия нет ответа Ани');
    // Ссылка возвращает на ленту «От ведущего».
    await backLink.click();
    await page.waitForURL((url) => url.searchParams.get('tab') === 'feed', { timeout: 5000 });
    await page.waitForSelector('.host-feed .host-post', { timeout: 10000 });
    check((await page.locator('.tabs__btn').nth(0).getAttribute('aria-current')) === 'page', 'ссылка «К посту в ленте» не открыла «От ведущего»');

    // Корень material-city без тела записи и ответ к виртуальному корню.
    await page.goto(`${baseUrl}/club/kino-club/screenings/active?tab=posts&post=material-city`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.thread-root', { timeout: 10000 });
    const cityRoot = page.locator('.post-list > .thread-root');
    check((await cityRoot.locator('.thread-root__title').textContent()).trim() === 'Город, который не спит: разбор «После полуночи»', 'неверный корень material-city');
    check((await cityRoot.locator(':scope > .post__text').count()) === 0, 'у корня material-city есть тело записи');
    await cityRoot.locator(':scope > .post__actions .text-action').filter({ hasText: 'Ответить' }).click();
    const cityForm = page.locator('.reply-form');
    await cityForm.locator('textarea').fill('Ответ к разбору города');
    await cityForm.locator('button[type="submit"]').click();
    await page.waitForSelector('.reply-form', { state: 'detached', timeout: 5000 });
    const cityReply = cityRoot.locator('.post--reply', { hasText: 'Ответ к разбору города' });
    check((await cityReply.count()) === 1, 'ответ к виртуальному корню не появился');
    check((await cityReply.locator('.review__meta').textContent()).trim() === '25 дек · 12:00', 'неверная дата ответа к городу');
    const cityData = await demoData(page);
    const virtualReply = cityData.posts.find((post) => post.body === 'Ответ к разбору города');
    check(virtualReply && virtualReply.parent_id === 'material-root-material-city' && virtualReply.depth === 1, 'ответ к материалу сохранился с неверным parent/depth');
    await page.reload({ waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.thread-root', { timeout: 10000 });
    check((await page.locator('.reply-form').count()) === 0, 'форма ответа не закрылась после отправки');
    check((await page.locator('.post--reply', { hasText: 'Ответ к разбору города' }).count()) === 1, 'ответ к городу не пережил reload');

    // Основной список постов по умолчанию.
    await resetDemo(page);
    await page.goto(`${baseUrl}/club/kino-club/screenings/active?tab=posts`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.thread-root', { timeout: 10000 });
    check((await page.locator('.post-list__head .meta').nth(0).textContent()).trim() === 'Сначала новые', 'нет подписи «Сначала новые»');
    check((await page.locator('.post-list__head .meta').nth(1).textContent()).trim() === '12 постов', 'неверный счётчик постов');
    const topLevel = page.locator('.post-list > .post, .post-list > .thread-root');
    check((await topLevel.count()) === 4, `в списке не 4 корневых поста: ${await topLevel.count()}`);
    check((await topLevel.nth(0).getAttribute('class')).includes('thread-root'), 'первым не корень ведущего');
    const mariaRoot = topLevel.nth(1);
    const igorRoot = topLevel.nth(2);
    const anyaRoot = topLevel.nth(3);
    check((await mariaRoot.textContent()).includes('Финал сработал только на втором просмотре'), 'вторым не пост Марии');
    check((await igorRoot.textContent()).includes('Посмотрел ночью'), 'третьим не пост Игоря');
    check((await anyaRoot.textContent()).includes('После этого фильма хочется пересмотреть'), 'четвёртым не пост Ани');
    check(await mariaRoot.evaluate((el) => el.classList.contains('post--own')), 'у поста Марии нет .post--own');
    check((await mariaRoot.locator(':scope > .post__head .review__name i').textContent()).trim() === '· вы', 'у Марии нет «· вы»');
    check((await mariaRoot.locator(':scope > .post__head .review__meta').textContent()).trim() === '12 дек · 14:20', 'неверная дата поста Марии');
    check((await igorRoot.locator(':scope > .post__head .review__meta').textContent()).trim() === '11 дек · 21:40', 'неверная дата поста Игоря');
    check((await anyaRoot.locator(':scope > .post__head .review__meta').textContent()).trim() === '10 дек · 19:12', 'неверная дата поста Ани');

    // Удалённая заглушка у Игоря и раскрытие ветки.
    const igorReplies = igorRoot.locator(':scope > .replies');
    check((await igorReplies.locator('.removed-stub').count()) === 1, 'у Игоря нет заглушки «Удалено»');
    check((await igorReplies.locator('.removed-stub').textContent()).trim() === 'Удалено', 'неверный текст заглушки');
    check((await igorReplies.locator(':scope > .post.post--reply, :scope > .removed-stub').count()) === 2, 'у Игоря видно не 2 элемента ветки');
    check((await igorReplies.locator('.replies-more').textContent()).trim() === 'Показать ответы (1)', 'у Игоря неверная кнопка раскрытия');
    await igorReplies.locator('.replies-more').click();
    check((await igorReplies.locator(':scope > .post.post--reply').count()) === 2, 'у Игоря не раскрылся ответ Антона');
    check((await igorRoot.textContent()).includes('И музыка почти не замолкает'), 'ответ Антона не виден');
    check((await igorReplies.locator('.replies-more').count()) === 0, 'кнопка раскрытия Игоря не исчезла');

    // Удалённый родитель сохраняет вложенный ответ.
    await page.evaluate(() => {
      const state = JSON.parse(localStorage.getItem('anoir.demo.v1'));
      const parent = state.data.posts.find((post) => post.id === 'post-maria-host-reply');
      parent.deleted_at = '2026-12-25T09:00:00Z';
      localStorage.setItem('anoir.demo.v1', JSON.stringify(state));
    });
    await page.reload({ waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.thread-root', { timeout: 10000 });
    const afterDeleteRoot = page.locator('.post-list > .thread-root');
    check((await afterDeleteRoot.locator(':scope > .replies > .removed-stub').count()) === 1, 'удалённый родитель не стал заглушкой');
    check((await afterDeleteRoot.textContent()).includes('Согласен: паузы здесь важнее действия'), 'вложенный ответ удалённого родителя пропал');

    // Голосование за посты.
    await resetDemo(page);
    await page.goto(`${baseUrl}/club/kino-club/screenings/active?tab=posts`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.post-list > .post', { timeout: 10000 });
    const mariaPost = page.locator('.post-list > .post', { hasText: 'Финал сработал только на втором просмотре' });
    const mariaVote = mariaPost.locator(':scope > .post__actions .voice-btn');
    check(await mariaVote.evaluate((el) => el.classList.contains('is-voted')), 'у поста Марии нет .is-voted');
    check((await mariaVote.getAttribute('aria-pressed')) === 'true', 'aria-pressed поста Марии не true');
    check((await mariaVote.getAttribute('aria-label')) === 'Вы проголосовали, голосов: 6', `неверный aria-label голоса Марии: ${await mariaVote.getAttribute('aria-label')}`);
    check((await mariaVote.locator('b').textContent()).trim() === '6', 'число голосов поста Марии не 6');
    check(!(await mariaVote.textContent()).includes('голосов'), 'в видимом тексте кнопки есть слово «голосов»');
    await mariaVote.click();
    check((await mariaVote.locator('b').textContent()).trim() === '5', 'голос не снялся 6 → 5');
    check(!(await mariaVote.evaluate((el) => el.classList.contains('is-voted'))), 'голос снят, но .is-voted остался');
    check((await mariaVote.getAttribute('aria-pressed')) === 'false', 'голос снят, но aria-pressed true');
    check((await mariaVote.getAttribute('aria-label')) === 'Голосовать, голосов: 5', 'неверный aria-label без голоса');
    let votes = await page.evaluate(() => JSON.parse(localStorage.getItem('anoir.demo.v1')).data.post_votes);
    check(!votes.some((vote) => vote.post_id === 'post-maria-root' && vote.user_id === 'maria'), 'запись post_votes не удалена');
    await mariaVote.click();
    check((await mariaVote.locator('b').textContent()).trim() === '6', 'голос не вернулся 5 → 6');
    check(await mariaVote.evaluate((el) => el.classList.contains('is-voted')), 'после возврата нет .is-voted');
    votes = await page.evaluate(() => JSON.parse(localStorage.getItem('anoir.demo.v1')).data.post_votes);
    const restoredVote = votes.find((vote) => vote.post_id === 'post-maria-root' && vote.user_id === 'maria');
    check(restoredVote && restoredVote.created_at === '2026-12-25T09:00:00Z', 'возвращённый голос не с DEMO_NOW');
    await page.reload({ waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.post-list > .post', { timeout: 10000 });
    const reloadedVote = page.locator('.post-list > .post', { hasText: 'Финал сработал только на втором просмотре' }).locator(':scope > .post__actions .voice-btn');
    check((await reloadedVote.locator('b').textContent()).trim() === '6' && await reloadedVote.evaluate((el) => el.classList.contains('is-voted')), 'голос не пережил reload');
    const anyaPost = page.locator('.post-list > .post', { hasText: 'После этого фильма хочется пересмотреть' });
    const anyaVote = anyaPost.locator(':scope > .post__actions .voice-btn');
    check((await anyaVote.locator('b').textContent()).trim() === '2', 'у поста Ани не 2 голоса');
    await anyaVote.click();
    check((await anyaVote.locator('b').textContent()).trim() === '3', 'голос Ани не 2 → 3');
    await anyaVote.click();
    check((await anyaVote.locator('b').textContent()).trim() === '2', 'голос Ани не 3 → 2');

    // Форма ответа: ошибка, черновик и отправка.
    await resetDemo(page);
    await page.goto(`${baseUrl}/club/kino-club/screenings/active?tab=posts`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.post-list > .post', { timeout: 10000 });
    const igorPost = page.locator('.post-list > .post', { hasText: 'Посмотрел ночью' });
    await igorPost.locator(':scope > .post__actions .text-action').filter({ hasText: 'Ответить' }).click();
    check((await page.locator('.reply-form').count()) === 1, 'форма ответа не открылась');
    const replyForm = page.locator('.reply-form');
    check((await replyForm.locator('textarea').getAttribute('placeholder')) === 'Ответить Игорю…', 'неверный placeholder ответа');
    await replyForm.locator('button[type="submit"]').click();
    check((await replyForm.locator('.field-error').textContent()).trim() === 'Введите текст.', 'пустой ответ без ошибки «Введите текст.»');
    check(await replyForm.locator('textarea').evaluate((el) => el.classList.contains('is-error') && el.getAttribute('aria-invalid') === 'true'), 'textarea ответа без is-error/aria-invalid');
    await replyForm.locator('textarea').fill('Ответ на пост');
    check((await replyForm.locator('.field-error').count()) === 0, 'ошибка ответа не снялась при вводе');
    check((await drafts(page)).reply?.target_id === 'post-igor-root', 'черновик ответа не сохранил цель');
    await page.reload({ waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.reply-form', { timeout: 10000 });
    check((await page.locator('.reply-form textarea').inputValue()) === 'Ответ на пост', 'черновик ответа не пережил reload');
    check((await page.locator('.reply-form textarea').getAttribute('placeholder')) === 'Ответить Игорю…', 'форма ответа восстановилась у другой цели');
    await page.locator('.reply-form button[type="submit"]').click();
    await page.waitForSelector('.reply-form', { state: 'detached', timeout: 5000 });
    const newReply = igorPost.locator('.post--reply', { hasText: 'Ответ на пост' });
    check((await newReply.count()) === 1, 'ответ не добавился к посту Игоря');
    const replyName = (await newReply.locator('.review__name').textContent()).replace(/\s+/g, ' ').trim();
    check(replyName === 'Мария К. · вы', `неверный автор ответа: ${replyName}`);
    check((await newReply.locator('.review__meta').textContent()).trim() === '25 дек · 12:00', 'неверная дата ответа');
    check((await drafts(page)).reply == null, 'черновик ответа не очищен после отправки');
    check((await page.locator('.post-list__head .meta').nth(1).textContent()).trim() === '13 постов', 'счётчик постов не вырос после ответа');

    // Вложенность: ответ на ответ и ответ на depth 2.
    await resetDemo(page);
    await page.goto(`${baseUrl}/club/kino-club/screenings/active?tab=posts`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.post-list > .post', { timeout: 10000 });
    const mRoot = page.locator('.post-list > .post', { hasText: 'Финал сработал только на втором просмотре' });
    const pavelReply = mRoot.locator('.post--reply', { hasText: 'Заметил то же самое' });
    await pavelReply.locator(':scope > .post__actions .text-action').filter({ hasText: 'Ответить' }).click();
    await page.locator('.reply-form textarea').fill('Ответ на ответ');
    await page.locator('.reply-form button[type="submit"]').click();
    await page.waitForSelector('.reply-form', { state: 'detached', timeout: 5000 });
    const nestedNew = pavelReply.locator('.post--reply', { hasText: 'Ответ на ответ' });
    check((await nestedNew.count()) === 1, 'ответ на depth 1 не вложился');
    let state = await demoData(page);
    let created = state.posts.find((post) => post.body === 'Ответ на ответ');
    check(created && created.depth === 2 && created.parent_id === 'post-pavel-maria-reply', 'ответ на depth 1 сохранился с неверной глубиной');
    const existingDepth2 = pavelReply.locator('.post--reply', { hasText: 'Тогда сцена на мосту — это обратный отсчёт.' });
    await existingDepth2.locator(':scope > .post__actions .text-action').filter({ hasText: 'Ответить' }).click();
    await page.locator('.reply-form textarea').fill('Ответ на depth 2');
    await page.locator('.reply-form button[type="submit"]').click();
    await page.waitForSelector('.reply-form', { state: 'detached', timeout: 5000 });
    state = await demoData(page);
    created = state.posts.find((post) => post.body === 'Ответ на depth 2');
    check(created && created.depth === 2 && created.parent_id === 'post-pavel-maria-reply', 'ответ на depth 2 создал неверную глубину/parent');
    const siblingDepth2 = pavelReply.locator('.post--reply', { hasText: 'Ответ на depth 2' });
    check((await siblingDepth2.count()) === 1, 'ответ на depth 2 не стал соседом');
    check((await page.locator('.replies .replies .replies').count()) === 0, 'в DOM появился третий уровень .replies');

    // Отмена ответа очищает черновик.
    await mRoot.locator(':scope > .post__actions .text-action').filter({ hasText: 'Ответить' }).click();
    await page.locator('.reply-form textarea').fill('Отменённый ответ');
    await page.locator('.reply-form').locator('button', { hasText: 'Отмена' }).click();
    check((await page.locator('.reply-form').count()) === 0, '«Отмена» не закрыла форму ответа');
    check((await drafts(page)).reply == null, '«Отмена» не очистила черновик ответа');

    // Новая тема: ошибки, черновик, длинный текст и отправка.
    await resetDemo(page);
    await page.goto(`${baseUrl}/club/kino-club/screenings/active?tab=posts`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.screening-compose', { timeout: 10000 });
    const composePost = page.locator('.screening-compose', { hasText: '＋ Написать пост' });
    check((await composePost.count()) === 1, 'нет кнопки «＋ Написать пост»');
    await composePost.click();
    check((await page.locator('.screening-compose').count()) === 0, 'кнопка «Написать пост» не скрылась при открытой форме');
    const composer = page.locator('form.composer');
    check((await composer.locator('.field-label').textContent()).trim() === 'Написать пост', 'неверная метка формы поста');
    check((await composer.locator('textarea').getAttribute('placeholder')) === 'Что вы думаете о фильме?', 'неверный placeholder формы поста');
    await composer.locator('button[type="submit"]').click();
    check((await composer.locator('.field-error').textContent()).trim() === 'Введите текст.', 'пустой пост без ошибки');
    const longText = 'я'.repeat(2001);
    await composer.locator('textarea').fill(longText);
    await composer.locator('button[type="submit"]').click();
    check((await composer.locator('.field-error').textContent()).trim() === 'Текст слишком длинный.', 'длинный пост без ошибки «Текст слишком длинный.»');
    check((await composer.locator('textarea').inputValue()).length === 2001, 'длинный текст не сохранился в поле');
    await page.reload({ waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('form.composer', { timeout: 10000 });
    check((await page.locator('form.composer textarea').inputValue()).length === 2001, 'черновик поста не пережил reload');
    await page.locator('form.composer textarea').fill('Новый пост Марии');
    await page.locator('form.composer button[type="submit"]').click();
    await page.waitForSelector('form.composer', { state: 'detached', timeout: 5000 });
    const firstOrdinary = page.locator('.post-list > .post:not(.thread-root)').first();
    check((await firstOrdinary.textContent()).includes('Новый пост Марии'), 'новый пост не стал первым');
    check(await firstOrdinary.evaluate((el) => el.classList.contains('post--own')), 'у нового поста нет .post--own');
    check((await firstOrdinary.locator('.review__meta').textContent()).trim() === '25 дек · 12:00', 'неверная дата нового поста');
    check((await page.locator('.post-list__head .meta').nth(1).textContent()).trim() === '13 постов', 'счётчик постов не вырос после нового поста');
    check((await drafts(page)).post === '', 'черновик поста не очищен');
  });

  await runBehavior(browser, baseUrl, allViolations, 'показ T-15: вопросы, голоса, черновики и архив', async (page) => {
    const drafts = (p) => p.evaluate(() => JSON.parse(localStorage.getItem('anoir.screening.drafts.v1') || '{}'));
    await resetDemo(page);
    await page.goto(`${baseUrl}/club/kino-club/screenings/active?tab=questions`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.post.question', { timeout: 10000 });
    check((await page.locator('.post-list__head .meta').nth(0).textContent()).trim() === 'По числу голосов', 'нет подписи «По числу голосов»');
    check((await page.locator('.post-list__head .meta').nth(1).textContent()).trim() === '4 вопроса', 'неверный счётчик вопросов');
    const questionCards = page.locator('.post.question');
    const texts = await questionCards.locator('.post__text').allTextContents();
    check(texts.length === 4, 'на вкладке вопросов не 4 карточки');
    check(texts[0].includes('возвращается именно на мост') && texts[1].includes('Часы в кадре') && texts[2].includes('сцену в бассейне') && texts[3].includes('называется «После полуночи»'), `неверный порядок вопросов: ${JSON.stringify(texts)}`);
    check((await page.locator('.post.question .post__actions .text-action').count()) === 0, 'у вопроса есть кнопка «Ответить»');
    const bridge = questionCards.nth(0);
    const bridgeVote = bridge.locator('.voice-btn');
    check(await bridgeVote.evaluate((el) => el.classList.contains('is-voted')) && (await bridgeVote.getAttribute('aria-label')) === 'Вы проголосовали, голосов: 9', 'неверное состояние голоса за question-bridge');
    await bridgeVote.click();
    check((await questionCards.nth(0).locator('.voice-btn b').textContent()).trim() === '8', 'голос за bridge не 9 → 8');
    check((await questionCards.nth(0).locator('.voice-btn').getAttribute('aria-pressed')) === 'false', 'aria-pressed bridge не false');
    let votes = await page.evaluate(() => JSON.parse(localStorage.getItem('anoir.demo.v1')).data.question_votes);
    check(!votes.some((vote) => vote.question_id === 'question-bridge' && vote.user_id === 'maria'), 'голос bridge не удалён из question_votes');
    await questionCards.nth(0).locator('.voice-btn').click();
    check((await questionCards.nth(0).locator('.voice-btn b').textContent()).trim() === '9', 'голос bridge не вернулся 8 → 9');
    const clockCard = questionCards.filter({ hasText: 'Часы в кадре' });
    await clockCard.locator('.voice-btn').click();
    check((await clockCard.locator('.voice-btn b').textContent()).trim() === '8', 'голос clock не 7 → 8');
    await page.reload({ waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.post.question', { timeout: 10000 });
    const reloadedClock = page.locator('.post.question', { hasText: 'Часы в кадре' });
    check((await reloadedClock.locator('.voice-btn b').textContent()).trim() === '8' && await reloadedClock.locator('.voice-btn').evaluate((el) => el.classList.contains('is-voted')), 'голос за вопрос не пережил reload');

    // Удалённый вопрос исчезает из списка и счётчика.
    await page.evaluate(() => {
      const state = JSON.parse(localStorage.getItem('anoir.demo.v1'));
      state.data.questions.find((question) => question.id === 'question-clock').deleted_at = '2026-12-25T09:00:00Z';
      localStorage.setItem('anoir.demo.v1', JSON.stringify(state));
    });
    await page.reload({ waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.post.question', { timeout: 10000 });
    check((await page.locator('.post.question').count()) === 3, 'удалённый вопрос остался в списке');
    check((await page.locator('.post-list__head .meta').nth(1).textContent()).trim() === '3 вопроса', 'удалённый вопрос учтён в счётчике');

    // Создание вопроса: ошибки, черновик, отправка и голос.
    await resetDemo(page);
    await page.goto(`${baseUrl}/club/kino-club/screenings/active?tab=questions`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.screening-compose', { timeout: 10000 });
    await page.locator('.screening-compose', { hasText: '＋ Задать вопрос' }).click();
    check((await page.locator('.screening-compose').count()) === 0, 'кнопка «Задать вопрос» не скрылась');
    const composer = page.locator('form.composer');
    check((await composer.locator('.field-label').textContent()).trim() === 'Задать вопрос', 'неверная метка формы вопроса');
    check((await composer.locator('textarea').getAttribute('placeholder')) === 'Что хотите спросить у ведущего?', 'неверный placeholder вопроса');
    check((await composer.locator('.composer__hint').textContent()).trim() === 'Ведущий ответит сразу на все вопросы в одном материале показа.', 'неверная подсказка формы вопроса');
    await composer.locator('button[type="submit"]').click();
    check((await composer.locator('.field-error').textContent()).trim() === 'Введите текст.', 'пустой вопрос без ошибки');
    await composer.locator('textarea').fill('в'.repeat(2001));
    await composer.locator('button[type="submit"]').click();
    check((await composer.locator('.field-error').textContent()).trim() === 'Текст слишком длинный.', 'длинный вопрос без ошибки');
    await page.reload({ waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('form.composer', { timeout: 10000 });
    check((await page.locator('form.composer textarea').inputValue()).length === 2001, 'черновик вопроса не пережил reload');
    await page.locator('form.composer textarea').fill('  Новый вопрос Марии?  ');
    await page.locator('form.composer button[type="submit"]').click();
    await page.waitForSelector('form.composer', { state: 'detached', timeout: 5000 });
    check((await page.locator('.post-list__head .meta').nth(1).textContent()).trim() === '5 вопросов', 'счётчик вопросов не стал 5 вопросов');
    const newQuestion = page.locator('.post.question', { hasText: 'Новый вопрос Марии?' });
    check((await newQuestion.count()) === 1, 'новый вопрос не появился');
    check(await newQuestion.evaluate((el) => el.classList.contains('post--own')), 'у нового вопроса нет .post--own');
    const newName = (await newQuestion.locator('.review__name').textContent()).replace(/\s+/g, ' ').trim();
    check(newName === 'Мария К. · вы', `неверный автор вопроса: ${newName}`);
    check((await newQuestion.locator('.review__meta').textContent()).trim() === '25 дек · 12:00', 'неверная дата нового вопроса');
    check((await newQuestion.locator('.voice-btn b').textContent()).trim() === '0', 'у нового вопроса не 0 голосов');
    check((await drafts(page)).question === '', 'черновик вопроса не очищен');
    let state = await demoData(page);
    const created = state.questions.find((question) => question.body === 'Новый вопрос Марии?');
    check(created && created.created_at === '2026-12-25T09:00:00Z' && created.votes_count === 0 && created.user_id === 'maria', 'новый вопрос сохранился неверно');
    await newQuestion.locator('.voice-btn').click();
    check((await page.locator('.post.question', { hasText: 'Новый вопрос Марии?' }).locator('.voice-btn b').textContent()).trim() === '1', 'нельзя сразу голосовать за новый вопрос');

    // Архив: чтение без мутаций.
    await resetDemo(page);
    await page.goto(`${baseUrl}/club/kino-club/screenings/active?tab=posts`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.thread-root', { timeout: 10000 });
    await page.evaluate(() => {
      const state = JSON.parse(localStorage.getItem('anoir.demo.v1'));
      state.data.club_screenings.find((screening) => screening.id === 'active').status = 'archive';
      localStorage.setItem('anoir.demo.v1', JSON.stringify(state));
    });
    await page.reload({ waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.notice', { timeout: 10000 });
    const beforeArchive = await page.evaluate(() => localStorage.getItem('anoir.demo.v1'));
    check((await page.locator('.notice__label').textContent()).trim() === 'Показ в архиве', 'в архиве active нет .notice');
    check((await page.locator('.notice__text').textContent()).trim() === 'Новые посты, ответы и голоса закрыты. Обсуждение и вопросы остаются для чтения.', 'неверный текст notice архива');
    check((await page.locator('.thread-root').count()) === 1, 'в архиве не читается корень');
    check((await page.locator('.thread-root .post__back').count()) === 1, 'в архиве пропала ссылка «← К посту в ленте»');
    check((await page.locator('.screening-compose, .composer, .reply-form, .voice-btn').count()) === 0, 'в архиве есть активные формы или голосующие кнопки');
    check((await page.locator('button, a').filter({ hasText: /^(Ответить|Написать пост|Задать вопрос)$/ }).count()) === 0, 'в архиве есть кнопки ответа/создания');
    const archiveMaria = page.locator('.post-list > .post', { hasText: 'Финал сработал только на втором просмотре' });
    const archiveCount = archiveMaria.locator(':scope > .post__actions .voice-count');
    check((await archiveCount.count()) === 1 && (await archiveCount.getAttribute('aria-label')) === 'Голосов: 6', 'в архиве у поста неверный .voice-count');
    check((await archiveCount.textContent()).trim() === '6', 'в архиве число голосов не 6');
    await page.locator('.tabs__btn').nth(2).click();
    await page.waitForSelector('.post.question', { timeout: 10000 });
    check((await page.locator('.notice__label').textContent()).trim() === 'Показ в архиве', 'на вопросах архива нет .notice');
    check((await page.locator('.post.question').count()) === 4, 'в архиве не читаются вопросы');
    check((await page.locator('.post.question .voice-btn, .screening-compose, .composer').count()) === 0, 'в архиве вопросов есть активные элементы');
    const archiveBridge = page.locator('.post.question', { hasText: 'возвращается именно на мост' });
    check((await archiveBridge.locator('.voice-count').getAttribute('aria-label')) === 'Голосов: 9', 'в архиве у вопроса неверный .voice-count');
    const afterArchive = await page.evaluate(() => localStorage.getItem('anoir.demo.v1'));
    check(beforeArchive === afterArchive, 'просмотр архива изменил localStorage');

    // Ширина 320 и остальные ширины/темы без горизонтальной прокрутки.
    await resetDemo(page);
    await page.setViewportSize({ width: 320, height: 844 });
    await page.goto(`${baseUrl}/club/kino-club/screenings/active?tab=posts&theme=light`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.thread-root', { timeout: 10000 });
    await page.locator('.post-list > .thread-root .replies-more').click();
    const overflowPosts = await page.evaluate(() => ({ scroll: document.documentElement.scrollWidth, inner: window.innerWidth }));
    check(overflowPosts.scroll <= overflowPosts.inner + 1, `горизонтальная прокрутка постов на 320: ${JSON.stringify(overflowPosts)}`);
    const clipped = await page.evaluate(() => {
      const bad = [];
      for (const el of document.querySelectorAll('.post--reply, .post__text, .thread-root__title')) {
        const rect = el.getBoundingClientRect();
        if (rect.width > 0 && (rect.left < -1 || rect.right > window.innerWidth + 1)) bad.push(el.className || el.tagName);
      }
      return bad;
    });
    check(clipped.length === 0, `вложенные ответы обрезаны на 320: ${JSON.stringify(clipped)}`);
    await page.goto(`${baseUrl}/club/kino-club/screenings/active?tab=questions&theme=dark`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.post.question', { timeout: 10000 });
    const overflowQuestions = await page.evaluate(() => ({ scroll: document.documentElement.scrollWidth, inner: window.innerWidth }));
    check(overflowQuestions.scroll <= overflowQuestions.inner + 1, `горизонтальная прокрутка вопросов на 320: ${JSON.stringify(overflowQuestions)}`);
    for (const width of [360, 390, 430]) {
      await page.setViewportSize({ width, height: 844 });
      for (const theme of ['light', 'dark']) {
        for (const tab of ['posts', 'questions']) {
          await page.goto(`${baseUrl}/club/kino-club/screenings/active?tab=${tab}&theme=${theme}`, { waitUntil: 'networkidle', timeout: 30000 });
          await page.waitForSelector(tab === 'posts' ? '.thread-root' : '.post.question', { timeout: 10000 });
          const size = await page.evaluate(() => ({ scroll: document.documentElement.scrollWidth, inner: window.innerWidth }));
          check(size.scroll <= size.inner + 1, `горизонтальная прокрутка ${tab} ${theme} на ${width}: ${JSON.stringify(size)}`);
        }
      }
    }
    await page.setViewportSize({ width: 390, height: 844 });
    await resetDemo(page);
  });

  await runBehavior(browser, baseUrl, allViolations, 'профиль: карточка, строки и заглушка поддержки', async (page) => {
    await resetDemo(page);
    await page.goto(`${baseUrl}/profile?theme=light`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.profile-hero', { timeout: 10000 });
    check(
      (await page.locator('.page-head h1').first().textContent())?.trim() === 'Профиль',
      'на /profile нет заголовка «Профиль»',
    );
    check((await page.locator('.topbar .brand').count()) === 1, 'на /profile нет бренда в верхней панели');
    const profileIcon = page.locator('.topbar .iconbtn[aria-label="Профиль"]');
    check((await profileIcon.count()) === 1, 'на /profile нет иконки профиля');
    check((await profileIcon.getAttribute('aria-current')) === 'page', 'у иконки профиля на /profile нет aria-current="page"');
    check((await page.locator('.tab.is-active').textContent()).trim() === 'Моя полка', 'на /profile не активна вкладка «Моя полка»');
    check(await page.evaluate(() => document.body.classList.contains('theme-light')), 'на /profile нет theme-light');

    const hero = page.locator('.auth-card.profile-hero');
    check((await hero.count()) === 1, 'на /profile нет .auth-card.profile-hero');
    check((await hero.locator('.auth-card__eyebrow').textContent()).trim() === 'Мой профиль', 'неверная метка профиля');
    const avatar = hero.locator('.profile-hero__avatar');
    check((await avatar.count()) === 1, 'нет заглушки аватара профиля');
    check((await avatar.textContent()).trim() === 'М', `заглушка аватара не «М»: ${await avatar.textContent()}`);
    const avatarBox = await avatar.evaluate((el) => {
      const rect = el.getBoundingClientRect();
      return { width: rect.width, height: rect.height };
    });
    check(Math.abs(avatarBox.width - 56) <= 1 && Math.abs(avatarBox.height - 56) <= 1, `аватар профиля не 56×56: ${JSON.stringify(avatarBox)}`);
    check((await hero.locator('.profile-hero__name').textContent()).trim() === 'Мария К.', 'неверное имя в профиле');
    check(
      (await hero.locator('.profile-hero__meta').textContent()).trim() === '@maria_k · 5 фильмов',
      `неверная мета профиля: ${(await hero.locator('.profile-hero__meta').textContent()).trim()}`,
    );
    check(
      (await hero.locator('.profile-hero__bio').textContent()).trim() === 'Смотрю медленно, записываю мысли. Люблю тихое кино и разговоры после.',
      'неверное описание в профиле',
    );

    const rows = page.locator('.list-card .list-row');
    check((await rows.count()) === 3, 'в списке профиля не три строки');
    const subscriptionRow = page.locator('.list-row', { hasText: 'Моя подписка' });
    check((await subscriptionRow.locator('.list-row__meta').textContent()).trim() === 'Активна · до 14 января', 'неверная подпись подписки');
    check((await subscriptionRow.getAttribute('href')) === '/demo', 'строка «Моя подписка» ведёт не на /demo');
    const settingsRow = page.locator('a.list-row', { hasText: 'Настройки' });
    check((await settingsRow.getAttribute('href')) === '/settings', 'строка «Настройки» ведёт не на /settings');
    check((await settingsRow.locator('.list-row__meta').textContent()).trim() === 'Профиль, уведомления, поддержка', 'неверная подпись строки «Настройки»');
    const supportRow = page.locator('button.list-row', { hasText: 'Поддержка' });
    check((await supportRow.count()) === 1 && (await supportRow.getAttribute('type')) === 'button', 'строка «Поддержка» не кнопка type=button');
    check((await supportRow.locator('.list-row__meta').textContent()).trim() === 'Написать в Telegram-бот', 'неверная подпись поддержки');
    const profileText = await page.locator('main').textContent();
    check(!profileText.includes('Выйти'), 'в профиле есть кнопка «Выйти»');
    check((await page.locator('.profile-actions').count()) === 0, 'в профиле есть .profile-actions');

    const checkSheet = async () => {
      const sheet = page.locator('.sheet[role="dialog"][aria-modal="true"]');
      check((await sheet.count()) === 1, 'заглушка поддержки не открылась');
      check((await sheet.locator('.sheet__title').textContent()).trim() === 'Поддержка', 'неверный заголовок поддержки');
      check((await sheet.locator('.sheet__close').getAttribute('aria-label')) === 'Закрыть', 'у крестика поддержки нет aria-label');
      const lead = (await sheet.locator('.page-lead').textContent()).trim();
      check(lead.includes('В демо') && lead.includes('Telegram-бот'), `неверное пояснение поддержки: ${lead}`);
      check((await sheet.locator('.notice__label').textContent()).trim() === 'Текст обращения', 'нет метки «Текст обращения»');
      const contextText = await sheet.locator('.notice__text').innerText();
      check(contextText.includes('Тема: Поддержка'), `нет темы в контексте поддержки: ${contextText}`);
      check(contextText.includes('user_id: maria'), `нет user_id: maria в контексте поддержки: ${contextText}`);
    };
    const openSupport = async () => {
      await supportRow.click();
      await page.waitForSelector('.sheet[role="dialog"]', { timeout: 5000 });
    };
    const waitSheetClosed = async () => {
      await page.waitForSelector('.sheet', { state: 'detached', timeout: 5000 });
    };

    await openSupport();
    await checkSheet();
    await page.locator('.sheet__close').click();
    await waitSheetClosed();
    await openSupport();
    await page.locator('.sheet__actions button', { hasText: 'Закрыть' }).click();
    await waitSheetClosed();
    await openSupport();
    await page.locator('.sheet-scrim').click({ position: { x: 5, y: 5 } });
    await waitSheetClosed();
    await openSupport();
    await page.keyboard.press('Escape');
    await waitSheetClosed();
    await openSupport();
    await checkSheet();
    await page.keyboard.press('Escape');
    await waitSheetClosed();

    await settingsRow.click();
    await page.waitForURL((url) => url.pathname === '/settings', { timeout: 5000 });
    await page.waitForSelector('.settings-form', { timeout: 5000 });
    check((await page.locator('.actionbar__title').textContent()).trim() === 'Настройки', 'переход по «Настройки» не открыл /settings');
    await page.locator('.back').click();
    await page.waitForURL((url) => url.pathname === '/profile', { timeout: 5000 });
    await page.waitForSelector('.profile-hero', { timeout: 5000 });
  });

  await runBehavior(browser, baseUrl, allViolations, 'настройки: поля, переключатели, ошибки и сохранение', async (page) => {
    const png = Buffer.from(
      'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAusB9Y9Z1i8AAAAASUVORK5CYII=',
      'base64',
    );
    const switchRow = (label) => page.locator('.switch-row', { hasText: label }).locator('.switch');
    const switchState = async (label) => {
      const sw = switchRow(label);
      return {
        checked: await sw.getAttribute('aria-checked'),
        on: await sw.evaluate((el) => el.classList.contains('is-on')),
      };
    };
    const checkSwitches = async (expected) => {
      const labels = ['Новый фильм', 'Конец обсуждения', 'Выход материала', 'Окончание подписки'];
      for (let i = 0; i < labels.length; i += 1) {
        const state = await switchState(labels[i]);
        const value = expected[i] ? 'true' : 'false';
        check(state.checked === value && state.on === expected[i], `неверное состояние переключателя «${labels[i]}»: ${JSON.stringify(state)}`);
      }
    };

    await resetDemo(page);
    await page.goto(`${baseUrl}/settings?theme=light`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.settings-form', { timeout: 10000 });
    check((await page.locator('.actionbar__title').textContent()).trim() === 'Настройки', 'на /settings нет заголовка «Настройки»');
    check((await page.locator('.back').count()) === 1, 'на /settings нет кнопки «Назад»');
    check((await page.locator('.topbar').count()) === 0, 'на /settings осталась верхняя панель');
    check((await page.locator('.tab.is-active').textContent()).trim() === 'Моя полка', 'на /settings не активна «Моя полка»');
    check((await page.locator('#settings-name').inputValue()) === 'Мария К.', 'имя не предзаполнено');
    check(
      (await page.locator('#settings-bio').inputValue()) === 'Смотрю медленно, записываю мысли. Люблю тихое кино и разговоры после.',
      'описание не предзаполнено',
    );
    check((await page.locator('#settings-email').inputValue()) === 'maria@example.ru', 'email не предзаполнен');
    const avatarPreview = page.locator('.avatar-card__img');
    check((await avatarPreview.textContent()).trim() === 'М', 'заглушка аватара в настройках не «М»');
    const settingsAvatarBox = await avatarPreview.evaluate((el) => {
      const rect = el.getBoundingClientRect();
      return { width: rect.width, height: rect.height };
    });
    check(Math.abs(settingsAvatarBox.width - 56) <= 1 && Math.abs(settingsAvatarBox.height - 56) <= 1, `аватар настроек не 56×56: ${JSON.stringify(settingsAvatarBox)}`);
    check((await page.locator('.avatar-card__hint').textContent()).trim() === 'Своё фото: JPG или PNG.', 'неверная подсказка аватара');
    check((await page.locator('.switch[role="switch"]').count()) === 4, 'в настройках не 4 переключателя');
    await checkSwitches([true, true, false, true]);
    check(!(await page.locator('main').textContent()).includes('Выйти'), 'в настройках есть кнопка «Выйти»');

    // Поддержка из настроек не сбрасывает несохранённые поля.
    await page.locator('#settings-name').fill('Черновик Имени');
    await switchRow('Выход материала').click();
    await page.locator('.settings-account button', { hasText: 'Поддержка' }).click();
    await page.waitForSelector('.sheet[role="dialog"]', { timeout: 5000 });
    check((await page.locator('.sheet .notice__text').innerText()).includes('user_id: maria'), 'в поддержке из настроек нет user_id');
    await page.locator('.sheet__actions button', { hasText: 'Закрыть' }).click();
    await page.waitForSelector('.sheet', { state: 'detached', timeout: 5000 });
    check((await page.locator('#settings-name').inputValue()) === 'Черновик Имени', 'поддержка сбросила несохранённое имя');
    check((await switchState('Выход материала')).checked === 'true', 'поддержка сбросила несохранённый переключатель');

    // Ошибки формы.
    await resetDemo(page);
    await page.goto(`${baseUrl}/settings`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.settings-form', { timeout: 10000 });
    const beforeRaw = await page.evaluate(() => localStorage.getItem('anoir.demo.v1'));
    await page.locator('#settings-name').fill('');
    await page.locator('#settings-email').fill('maria@');
    await page.locator('#settings-bio').fill('я'.repeat(501));
    await switchRow('Выход материала').click();
    await page.locator('.settings-form button[type="submit"]').click();
    await page.waitForSelector('#name-error', { timeout: 5000 });
    check((await page.locator('#name-error').textContent()).trim() === 'Введите имя.', 'нет ошибки имени');
    check((await page.locator('#email-error').textContent()).trim() === 'Проверьте адрес: нужен формат имя@домен.ру.', 'нет ошибки email');
    check((await page.locator('#bio-error').textContent()).trim() === 'Описание слишком длинное.', 'нет ошибки описания');
    for (const [selector, errorId] of [
      ['#settings-name', 'name-error'],
      ['#settings-email', 'email-error'],
      ['#settings-bio', 'bio-error'],
    ]) {
      const field = page.locator(selector);
      check(await field.evaluate((el) => el.classList.contains('is-error')), `поле ${selector} без .is-error`);
      check((await field.getAttribute('aria-invalid')) === 'true', `поле ${selector} без aria-invalid="true"`);
      check((await field.getAttribute('aria-describedby')) === errorId, `поле ${selector} без aria-describedby=${errorId}`);
    }
    check((await page.locator('#settings-name').inputValue()) === '', 'ошибка сбросила имя');
    check((await page.locator('#settings-email').inputValue()) === 'maria@', 'ошибка сбросила email');
    check((await page.locator('#settings-bio').inputValue()).length === 501, 'ошибка сбросила описание');
    check((await switchState('Выход материала')).checked === 'true', 'ошибка сбросила переключатель');
    check((await page.evaluate(() => localStorage.getItem('anoir.demo.v1'))) === beforeRaw, 'ошибка формы изменила localStorage');

    await page.locator('#settings-name').fill('Мария');
    await page.locator('#settings-email').fill('maria@example.ru');
    await page.locator('#settings-bio').fill('Короткое описание');
    check((await page.locator('.field-error').count()) === 0, 'ошибки не снялись при вводе');
    check((await page.locator('#settings-name').getAttribute('aria-invalid')) === null, 'aria-invalid не снят при вводе');

    // Сохранение с аватаром, переключателями и полями.
    await resetDemo(page);
    await page.goto(`${baseUrl}/settings`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.settings-form', { timeout: 10000 });
    await switchRow('Новый фильм').click();
    await switchRow('Выход материала').click();
    await switchRow('Окончание подписки').click();
    await page.locator('#settings-avatar-input').setInputFiles({
      name: 'avatar.png',
      mimeType: 'image/png',
      buffer: png,
    });
    await page.waitForSelector('img.avatar-card__img[alt="Предпросмотр аватара"]', { timeout: 5000 });
    const previewSrc = await page.locator('img.avatar-card__img').getAttribute('src');
    check(previewSrc && previewSrc.startsWith('data:image/png'), `предпросмотр аватара не data:image/png: ${previewSrc}`);
    check((await page.locator('#settings-avatar-input').inputValue()) === '', 'value файла не сброшен после выбора');
    await page.locator('#settings-name').fill('Мария Иванова');
    await page.locator('#settings-bio').fill('Новое описание профиля.');
    await page.locator('#settings-email').fill('maria.new@example.ru');
    await page.locator('.settings-form button[type="submit"]').click();
    await page.waitForSelector('.notice[role="status"]', { timeout: 5000 });
    check((await page.locator('.notice[role="status"] .notice__label').textContent()).trim() === 'Сохранено', 'нет метки «Сохранено»');
    check((await page.locator('.notice[role="status"] .notice__text').textContent()).trim() === 'Изменения профиля сохранены.', 'неверный текст сохранения');
    let data = await demoData(page);
    let maria = data.users.find((user) => user.id === 'maria');
    check(maria.display_name === 'Мария Иванова', `display_name не сохранён: ${maria.display_name}`);
    check(maria.bio === 'Новое описание профиля.', `bio не сохранён: ${maria.bio}`);
    check(maria.email === 'maria.new@example.ru', `email не сохранён: ${maria.email}`);
    check(
      JSON.stringify(maria.notification_settings) ===
        JSON.stringify({ new_film: false, deadline: true, material: true, subscription_ending: false }),
      `notification_settings не сохранены: ${JSON.stringify(maria.notification_settings)}`,
    );
    check(typeof maria.avatar_url === 'string' && maria.avatar_url.startsWith('data:image/png'), `avatar_url не data:image/png: ${maria.avatar_url}`);

    await page.reload({ waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.settings-form', { timeout: 10000 });
    check((await page.locator('#settings-name').inputValue()) === 'Мария Иванова', 'имя не пережило reload');
    check((await page.locator('#settings-bio').inputValue()) === 'Новое описание профиля.', 'описание не пережило reload');
    check((await page.locator('#settings-email').inputValue()) === 'maria.new@example.ru', 'email не пережил reload');
    await checkSwitches([false, true, true, false]);
    const reloadedPreview = await page.locator('img.avatar-card__img').getAttribute('src');
    check(reloadedPreview && reloadedPreview.startsWith('data:image/png'), 'превью аватара не пережило reload');

    await page.goto(`${baseUrl}/profile`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.profile-hero', { timeout: 10000 });
    check((await page.locator('.profile-hero__name').textContent()).trim() === 'Мария Иванова', '/profile не показал новое имя');
    check((await page.locator('.profile-hero__bio').textContent()).trim() === 'Новое описание профиля.', '/profile не показал новое описание');
    const heroPhoto = page.locator('img.profile-hero__avatar');
    check((await heroPhoto.count()) === 1 && (await heroPhoto.getAttribute('alt')) === 'Фото профиля', '/profile не показал фото аватара');
    const heroPhotoBox = await heroPhoto.evaluate((el) => {
      const rect = el.getBoundingClientRect();
      return { width: rect.width, height: rect.height };
    });
    check(Math.abs(heroPhotoBox.width - 56) <= 1 && Math.abs(heroPhotoBox.height - 56) <= 1, `фото профиля не 56×56: ${JSON.stringify(heroPhotoBox)}`);
    await page.reload({ waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.profile-hero', { timeout: 10000 });
    check((await page.locator('.profile-hero__name').textContent()).trim() === 'Мария Иванова', '/profile не сохранил имя после reload');
    check((await page.locator('img.profile-hero__avatar').count()) === 1, '/profile не сохранил фото после reload');

    // Неверный и большой файл.
    await resetDemo(page);
    await page.goto(`${baseUrl}/settings`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.settings-form', { timeout: 10000 });
    check((await page.locator('span.avatar-card__img').textContent()).trim() === 'М', 'после сброса нет заглушки «М»');
    await page.locator('#settings-avatar-input').setInputFiles({
      name: 'note.txt',
      mimeType: 'text/plain',
      buffer: Buffer.from('не картинка'),
    });
    await page.waitForSelector('#avatar-error', { timeout: 5000 });
    check((await page.locator('#avatar-error').textContent()).trim() === 'Нужен файл JPG или PNG.', 'неверная ошибка типа файла');
    check((await page.locator('span.avatar-card__img').textContent()).trim() === 'М', 'неверный файл изменил предпросмотр');
    await page.locator('#settings-avatar-input').setInputFiles({
      name: 'big.png',
      mimeType: 'image/png',
      buffer: Buffer.alloc(2 * 1024 * 1024 + 1, 1),
    });
    await page.waitForFunction(() => document.querySelector('#avatar-error')?.textContent?.trim() === 'Файл больше 2 МБ.', null, { timeout: 5000 });
    check((await page.locator('span.avatar-card__img').textContent()).trim() === 'М', 'большой файл изменил предпросмотр');
    await page.locator('#settings-avatar-input').setInputFiles({
      name: 'small.png',
      mimeType: 'image/png',
      buffer: png,
    });
    await page.waitForSelector('img.avatar-card__img', { timeout: 5000 });
    const validAfterError = await page.locator('img.avatar-card__img').getAttribute('src');
    check(validAfterError && validAfterError.startsWith('data:image/png'), 'валидный PNG после ошибок не показал предпросмотр');
    check((await page.locator('#avatar-error').count()) === 0, 'ошибка аватара не снялась после валидного файла');

    // Сброс демо возвращает профиль.
    await resetDemo(page);
    await page.goto(`${baseUrl}/settings`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.settings-form', { timeout: 10000 });
    check((await page.locator('#settings-name').inputValue()) === 'Мария К.', 'сброс не вернул имя');
    check((await page.locator('#settings-email').inputValue()) === 'maria@example.ru', 'сброс не вернул email');
    check(
      (await page.locator('#settings-bio').inputValue()) === 'Смотрю медленно, записываю мысли. Люблю тихое кино и разговоры после.',
      'сброс не вернул описание',
    );
    await checkSwitches([true, true, false, true]);
    check((await page.locator('span.avatar-card__img').textContent()).trim() === 'М', 'сброс не вернул заглушку аватара');
    data = await demoData(page);
    maria = data.users.find((user) => user.id === 'maria');
    check(maria.avatar_url === 'М', 'сброс не вернул avatar_url «М»');

    // Смена имени без фото меняет букву заглушки.
    await page.locator('#settings-name').fill('иван');
    check((await page.locator('span.avatar-card__img').textContent()).trim() === 'И', 'буква заглушки не меняется по имени из поля');
    await page.locator('#settings-name').fill('Мария К.');
    await page.goto(`${baseUrl}/settings`, { waitUntil: 'networkidle', timeout: 30000 });
    await page.waitForSelector('.settings-form', { timeout: 10000 });
    await page.locator('.back').click();
    await page.waitForURL((url) => url.pathname === '/profile', { timeout: 5000 });
    await page.waitForSelector('.profile-hero', { timeout: 5000 });
    await page.locator('a.list-row', { hasText: 'Настройки' }).click();
    await page.waitForURL((url) => url.pathname === '/settings', { timeout: 5000 });
    await page.waitForSelector('.settings-form', { timeout: 5000 });
    await page.locator('.back').click();
    await page.waitForURL((url) => url.pathname === '/profile', { timeout: 5000 });
    await page.waitForSelector('.profile-hero', { timeout: 5000 });
    const bodyClass = await page.evaluate(() => document.body.className);
    check(bodyClass.includes('theme-light'), `после ухода с /settings сломалась тема: ${bodyClass}`);
  });

}

async function main() {
  build();
  fs.mkdirSync(SCREENS_DIR, { recursive: true });
  const { server, port } = await startServer();
  const baseUrl = `http://127.0.0.1:${port}`;
  const browser = await chromium.launch({ headless: true });
  const allViolations = [];
  const screenshotRoutes = new Set();

  try {
    for (const route of routes) {
      for (const theme of THEMES) {
        for (const width of WIDTHS) {
          const context = await browser.newContext({
            viewport: { width, height: HEIGHT },
            deviceScaleFactor: 1,
          });
          const page = await context.newPage();
          const where = `${route} · ${theme} · ${width}px`;
          const add = (message) => allViolations.push(`[${where}] ${message}`);

          const consoleErrors = [];
          page.on('console', (msg) => {
            if (msg.type() === 'error') consoleErrors.push(msg.text());
          });
          page.on('pageerror', (err) => consoleErrors.push(err.message));
          page.on('request', (req) => {
            const url = req.url();
            if (!url.startsWith('http://') && !url.startsWith('https://')) return;
            const parsed = new URL(url);
            if (!isLocalHost(parsed.hostname)) {
              add(`запрос к внешнему домену: ${url}`);
            }
          });
          page.on('response', (res) => {
            if (res.status() >= 400) add(`HTTP ${res.status()} для ${res.url()}`);
          });

          const url = `${baseUrl}${withTheme(route, theme)}`;
          try {
            await page.goto(url, { waitUntil: 'networkidle', timeout: 30000 });
            await page.waitForSelector('.actionbar__title, .page-head h1, .profile-head__name', { timeout: 10000 });
            await page.evaluate(() => document.fonts.ready);

            const heading = (await page.locator('.actionbar__title, .page-head h1, .profile-head__name').first().textContent())?.trim();
            if (!heading) add('пустой заголовок .actionbar__title, .page-head h1 или .profile-head__name');

            const bodyClass = await page.evaluate(() => document.body.className);
            if (!bodyClass.includes(`theme-${theme}`)) {
              add(`на <body> нет theme-${theme}: "${bodyClass}"`);
            }

            const fontStatus = await page.evaluate(() => document.fonts.status);
            if (fontStatus !== 'loaded') add(`шрифты не загружены: status=${fontStatus}`);

            await page.evaluate(() => window.scrollTo(0, 0));
            for (const message of await auditPage(page)) add(message);

            for (const message of consoleErrors) add(`ошибка консоли: ${message}`);

            if (width === 390) {
              await page.evaluate(() => window.scrollTo(0, 0));
              await page.evaluate(() => document.fonts.ready);
              const file = path.join(SCREENS_DIR, screenshotName(route, theme));
              await page.screenshot({ path: file, fullPage: false });
              screenshotRoutes.add(path.relative(ROOT, file));
              console.log(`✓ снимок ${path.relative(ROOT, file)}`);
            }
          } catch (error) {
            add(`исключение: ${error instanceof Error ? error.message : String(error)}`);
          } finally {
            await context.close();
          }
        }
      }
    }

    // Снимки вкладок «Обсуждение» и «Вопросы» показа S-09 в обеих темах.
    if (routes.includes('/club/kino-club/screenings/active')) {
      const shots = [
        ['posts', 'light', 'club-kino-club-screenings-active-posts-mobile.png'],
        ['posts', 'dark', 'club-kino-club-screenings-active-posts-dark-mobile.png'],
        ['questions', 'light', 'club-kino-club-screenings-active-questions-mobile.png'],
        ['questions', 'dark', 'club-kino-club-screenings-active-questions-dark-mobile.png'],
      ];
      for (const [tab, theme, filename] of shots) {
        const shotContext = await browser.newContext({ viewport: { width: 390, height: HEIGHT }, deviceScaleFactor: 1 });
        const shotPage = await shotContext.newPage();
        try {
          await shotPage.goto(`${baseUrl}/club/kino-club/screenings/active?tab=${tab}&theme=${theme}`, { waitUntil: 'networkidle', timeout: 30000 });
          await shotPage.waitForSelector(tab === 'posts' ? '.thread-root' : '.post.question', { timeout: 10000 });
          await shotPage.evaluate(() => window.scrollTo(0, 0));
          await shotPage.evaluate(() => document.fonts.ready);
          const file = path.join(SCREENS_DIR, filename);
          await shotPage.screenshot({ path: file, fullPage: false });
          screenshotRoutes.add(path.relative(ROOT, file));
          console.log(`✓ снимок ${path.relative(ROOT, file)}`);
        } catch (error) {
          allViolations.push(`[снимок ${filename}] исключение: ${error instanceof Error ? error.message : String(error)}`);
        } finally {
          await shotContext.close();
        }
      }
    }

    // Снимки форм нового поста и вопроса на показе S-09 в обеих темах.
    if (routes.includes('/club/kino-club/screenings/active')) {
      const formShots = [
        ['posts', 'light', 'club-kino-club-screenings-active-post-form-mobile.png'],
        ['posts', 'dark', 'club-kino-club-screenings-active-post-form-dark-mobile.png'],
        ['questions', 'light', 'club-kino-club-screenings-active-question-form-mobile.png'],
        ['questions', 'dark', 'club-kino-club-screenings-active-question-form-dark-mobile.png'],
      ];
      for (const [tab, theme, filename] of formShots) {
        const shotContext = await browser.newContext({ viewport: { width: 390, height: HEIGHT }, deviceScaleFactor: 1 });
        const shotPage = await shotContext.newPage();
        try {
          await shotPage.goto(`${baseUrl}/club/kino-club/screenings/active?tab=${tab}&theme=${theme}`, { waitUntil: 'networkidle', timeout: 30000 });
          await shotPage.waitForSelector('.screening-compose', { timeout: 10000 });
          await shotPage.locator('.screening-compose').click();
          await shotPage.waitForSelector('form.composer', { timeout: 10000 });
          await shotPage.evaluate(() => window.scrollTo(0, 0));
          await shotPage.evaluate(() => document.fonts.ready);
          const file = path.join(SCREENS_DIR, filename);
          await shotPage.screenshot({ path: file, fullPage: false });
          screenshotRoutes.add(path.relative(ROOT, file));
          console.log(`✓ снимок ${path.relative(ROOT, file)}`);
        } catch (error) {
          allViolations.push(`[снимок ${filename}] исключение: ${error instanceof Error ? error.message : String(error)}`);
        } finally {
          await shotContext.close();
        }
      }
    }

    // Снимки заглушки поддержки на /profile S-31 в обеих темах.
    if (routes.includes('/profile')) {
      const supportShots = [
        ['light', 'profile-support-mobile.png'],
        ['dark', 'profile-support-dark-mobile.png'],
      ];
      for (const [theme, filename] of supportShots) {
        const shotContext = await browser.newContext({ viewport: { width: 390, height: HEIGHT }, deviceScaleFactor: 1 });
        const shotPage = await shotContext.newPage();
        try {
          await shotPage.goto(`${baseUrl}/profile?theme=${theme}`, { waitUntil: 'networkidle', timeout: 30000 });
          await shotPage.waitForSelector('.profile-hero', { timeout: 10000 });
          await shotPage.locator('button.list-row', { hasText: 'Поддержка' }).click();
          await shotPage.waitForSelector('section.sheet[role="dialog"]', { timeout: 10000 });
          await shotPage.evaluate(() => window.scrollTo(0, 0));
          await shotPage.evaluate(() => document.fonts.ready);
          const file = path.join(SCREENS_DIR, filename);
          await shotPage.screenshot({ path: file, fullPage: false });
          screenshotRoutes.add(path.relative(ROOT, file));
          console.log(`✓ снимок ${path.relative(ROOT, file)}`);
        } catch (error) {
          allViolations.push(`[снимок ${filename}] исключение: ${error instanceof Error ? error.message : String(error)}`);
        } finally {
          await shotContext.close();
        }
      }
    }

    // Снимки состояния ошибки формы настроек S-21 в обеих темах.
    if (routes.includes('/settings')) {
      const shots = [
        ['light', 'settings-error-mobile.png'],
        ['dark', 'settings-error-dark-mobile.png'],
      ];
      for (const [theme, filename] of shots) {
        const shotContext = await browser.newContext({ viewport: { width: 390, height: HEIGHT }, deviceScaleFactor: 1 });
        const shotPage = await shotContext.newPage();
        try {
          await shotPage.goto(`${baseUrl}/settings?theme=${theme}`, { waitUntil: 'networkidle', timeout: 30000 });
          await shotPage.waitForSelector('.settings-form', { timeout: 10000 });
          await shotPage.locator('#settings-name').fill('');
          await shotPage.locator('#settings-email').fill('maria@');
          await shotPage.locator('#settings-bio').fill('я'.repeat(501));
          await shotPage.locator('.settings-form button[type="submit"]').click();
          await shotPage.waitForSelector('#email-error', { timeout: 5000 });
          await shotPage.evaluate(() => window.scrollTo(0, 0));
          await shotPage.evaluate(() => document.fonts.ready);
          const file = path.join(SCREENS_DIR, filename);
          await shotPage.screenshot({ path: file, fullPage: false });
          screenshotRoutes.add(path.relative(ROOT, file));
          console.log(`✓ снимок ${path.relative(ROOT, file)}`);
        } catch (error) {
          allViolations.push(`[снимок ${filename}] исключение: ${error instanceof Error ? error.message : String(error)}`);
        } finally {
          await shotContext.close();
        }
      }
    }

    // Сохранённый выбор темы и приоритет параметра ?theme=.
    const themeContext = await browser.newContext({ viewport: { width: 390, height: HEIGHT } });
    const themePage = await themeContext.newPage();
    try {
      await themePage.goto(`${baseUrl}/`, { waitUntil: 'networkidle', timeout: 30000 });
      await themePage.evaluate(() => localStorage.setItem('anoir.theme', 'dark'));
      await themePage.goto(`${baseUrl}/`, { waitUntil: 'networkidle', timeout: 30000 });
      await themePage.waitForSelector('.page-head h1', { timeout: 10000 });
      const storedClass = await themePage.evaluate(() => document.body.className);
      if (!storedClass.includes('theme-dark')) {
        allViolations.push(
          `[тема] сохранённый выбор dark не применён: <body class="${storedClass}">`,
        );
      }
      await themePage.goto(`${baseUrl}/?theme=light`, { waitUntil: 'networkidle', timeout: 30000 });
      await themePage.waitForSelector('.page-head h1', { timeout: 10000 });
      const queryClass = await themePage.evaluate(() => document.body.className);
      if (!queryClass.includes('theme-light')) {
        allViolations.push(
          `[тема] ?theme=light не главнее сохранённого выбора: <body class="${queryClass}">`,
        );
      }
    } catch (error) {
      allViolations.push(
        `[тема] исключение: ${error instanceof Error ? error.message : String(error)}`,
      );
    } finally {
      await themeContext.close();
    }
    await behaviorChecks(browser, baseUrl, allViolations);
  } finally {
    await browser.close();
    await new Promise((resolve) => server.close(resolve));
  }

  if (allViolations.length > 0) {
    console.error(`\nНайдено нарушений: ${allViolations.length}`);
    for (const violation of allViolations) console.error(`  ✗ ${violation}`);
    process.exit(1);
  }
  console.log(`\n✓ Проверено маршрутов: ${routes.length}, тем: ${THEMES.length}, ширин: ${WIDTHS.length}`);
  console.log(`✓ Снимков: ${screenshotRoutes.size}`);
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
