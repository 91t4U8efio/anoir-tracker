// Service worker демо ANOIR: кэширует оболочку и статику для работы без сети.
// Пути относительные: при будущем базовом пути всё разрешается от scope.

const CACHE_NAME = 'anoir-demo-v2';
const SHELL_PATH = './';
const SHELL_URL = new URL(SHELL_PATH, self.registration.scope).href;
const SCOPE_URL = self.registration.scope;

const STATIC_PATHS = [
  'manifest.json',
  'icons/icon.svg',
  'icons/icon-192.png',
  'icons/icon-512.png',
  'icons/icon-maskable-512.png',
  'icons/apple-touch-icon.png',
  'fonts/golos-text-400-cyrillic.woff2',
  'fonts/golos-text-400-latin.woff2',
  'fonts/golos-text-500-cyrillic.woff2',
  'fonts/golos-text-500-latin.woff2',
  'fonts/golos-text-600-cyrillic.woff2',
  'fonts/golos-text-600-latin.woff2',
  'fonts/golos-text-700-cyrillic.woff2',
  'fonts/golos-text-700-latin.woff2',
  'fonts/jetbrains-mono-cyrillic-400-normal.woff2',
  'fonts/jetbrains-mono-cyrillic-600-normal.woff2',
  'fonts/jetbrains-mono-latin-400-normal.woff2',
  'fonts/jetbrains-mono-latin-600-normal.woff2',
  'fonts/oswald-cyrillic-500-normal.woff2',
  'fonts/oswald-cyrillic-600-normal.woff2',
  'fonts/oswald-cyrillic-700-normal.woff2',
  'fonts/oswald-latin-500-normal.woff2',
  'fonts/oswald-latin-600-normal.woff2',
  'fonts/oswald-latin-700-normal.woff2',
  'demo-posters/before-midnight.jpg',
  'demo-posters/before-sunrise.jpg',
  'demo-posters/before-sunset.jpg',
  'demo-posters/certified-copy.jpg',
  'demo-posters/collateral.jpg',
  'demo-posters/cycle-past-midnight.jpg',
  'demo-posters/drive.jpg',
  'demo-posters/se7en.jpg',
  'demo-posters/zodiac.jpg',
  'demo-photos/curator.jpg',
];

function resolvePath(path, base = SCOPE_URL) {
  return new URL(path, base).href;
}

function isCacheableResponse(response) {
  return Boolean(
    response &&
      response.ok &&
      response.status >= 200 &&
      response.status < 300 &&
      response.type !== 'opaqueredirect',
  );
}

async function fetchAndCache(cache, url, { required = false } = {}) {
  try {
    const response = await fetch(new Request(url, { cache: 'reload' }));
    if (!isCacheableResponse(response)) {
      throw new Error(`HTTP ${response ? response.status : 'error'}`);
    }
    await cache.put(url, response.clone());
    return response;
  } catch (error) {
    if (required) throw error;
    console.warn('[sw] не удалось закэшировать', url, error);
    return null;
  }
}

function extractHtmlAssets(html, baseUrl) {
  const cleaned = html.replace(/<base\b[^>]*>/gi, '');
  const re = /(?:src|href)\s*=\s*["']([^"']+)["']/gi;
  const urls = new Set();
  let match;
  while ((match = re.exec(cleaned)) !== null) {
    const value = match[1].trim();
    if (
      !value ||
      value.startsWith('#') ||
      value.startsWith('data:') ||
      value.startsWith('blob:') ||
      value.startsWith('mailto:') ||
      value.startsWith('javascript:')
    ) {
      continue;
    }
    try {
      const url = new URL(value, baseUrl).href;
      if (new URL(url).origin === self.location.origin) urls.add(url);
    } catch (error) {
      // Некорректный URL пропускаем.
    }
  }
  return [...urls];
}

function extractWasmUrls(scriptText, scriptUrl) {
  const re = /[A-Za-z0-9_./-]+\.wasm/g;
  const urls = new Set();
  let match;
  while ((match = re.exec(scriptText)) !== null) {
    try {
      const url = new URL(match[0], scriptUrl).href;
      if (new URL(url).origin === self.location.origin) urls.add(url);
    } catch (error) {
      // Некорректный URL пропускаем.
    }
  }
  return [...urls];
}

self.addEventListener('install', (event) => {
  event.waitUntil(
    (async () => {
      const cache = await caches.open(CACHE_NAME);
      const shellResponse = await fetchAndCache(cache, SHELL_URL, { required: true });
      const html = await shellResponse.text();

      const staticUrls = STATIC_PATHS.map((item) => resolvePath(item));
      await Promise.all(staticUrls.map((url) => fetchAndCache(cache, url)));

      const assetUrls = extractHtmlAssets(html, SHELL_URL);
      const scripts = [];
      await Promise.all(
        assetUrls.map(async (url) => {
          const pathname = new URL(url).pathname.toLowerCase();
          const isCode = /\.(?:js|mjs|css)$/.test(pathname);
          const response = await fetchAndCache(cache, url, { required: isCode });
          if (response && /\.(?:js|mjs)$/.test(pathname)) {
            scripts.push({ url, text: await response.text() });
          }
        }),
      );

      const wasmUrls = new Set(
        assetUrls.filter((url) => new URL(url).pathname.toLowerCase().endsWith('.wasm')),
      );
      for (const script of scripts) {
        for (const url of extractWasmUrls(script.text, script.url)) {
          wasmUrls.add(url);
        }
      }
      const wasmResults = await Promise.all(
        [...wasmUrls].map((url) => fetchAndCache(cache, url).then((response) => Boolean(response))),
      );
      if (wasmUrls.size > 0 && !wasmResults.some(Boolean)) {
        throw new Error('Не удалось закэшировать WASM');
      }

      await self.skipWaiting();
    })(),
  );
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    (async () => {
      const keys = await caches.keys();
      await Promise.all(
        keys.filter((key) => key !== CACHE_NAME).map((key) => caches.delete(key)),
      );
      await self.clients.claim();
    })(),
  );
});

self.addEventListener('fetch', (event) => {
  const { request } = event;
  if (request.method !== 'GET') return;

  const url = new URL(request.url);
  if (url.origin !== self.location.origin) return;
  if (url.pathname.endsWith('/sw.js')) return;

  if (request.mode === 'navigate') {
    event.respondWith(
      (async () => {
        try {
          const response = await fetch(request);
          if (isCacheableResponse(response)) return response;
        } catch (error) {
          // Сеть недоступна — отдаём закэшированную оболочку.
        }
        const cache = await caches.open(CACHE_NAME);
        const shell = await cache.match(SHELL_URL);
        if (shell) return shell;
        return fetch(request);
      })(),
    );
    return;
  }

  event.respondWith(
    (async () => {
      const cache = await caches.open(CACHE_NAME);
      const cached = await cache.match(request);
      if (cached) return cached;

      try {
        const response = await fetch(request);
        if (isCacheableResponse(response)) {
          await cache.put(request, response.clone());
        }
        return response;
      } catch (error) {
        return Response.error();
      }
    })(),
  );
});
