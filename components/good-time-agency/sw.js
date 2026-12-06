/* Woody Phangan Community — PWA service worker.
 * Shell + static assets cached for offline use; API calls NEVER cached.
 * Bump CACHE when the shell strategy changes (assets are hashed per build). */
const CACHE = 'woody-pwa-v2';
const SHELL = [
  '/',
  '/index.html',
  '/install',
  '/manifest.json',
  '/assets/pwa/icon-192.png',
  '/assets/pwa/icon-512.png',
  '/assets/pwa/icon-maskable-512.png'
];

self.addEventListener('install', (event) => {
  event.waitUntil((async () => {
    const cache = await caches.open(CACHE);
    await cache.addAll(SHELL).catch(() => undefined);
    // Precache the hashed WASM/JS/CSS referenced by the live document. Trunk
    // renames them every build, so discover them from index.html at install
    // time rather than hardcoding stale hashes here.
    try {
      const res = await fetch('/index.html');
      const html = await res.text();
      const hashed = [];
      const re = /(?:src|href)="(\/[^"]+\.(?:wasm|js|css))"/g;
      let m;
      while ((m = re.exec(html)) !== null) {
        if (hashed.indexOf(m[1]) === -1) hashed.push(m[1]);
      }
      await cache.addAll(hashed).catch(() => undefined);
    } catch (e) { /* best effort */ }
    await self.skipWaiting();
  })());
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches.keys()
      .then((keys) => Promise.all(
        keys.filter((key) => key.indexOf('woody-pwa-') === 0 && key !== CACHE)
          .map((key) => caches.delete(key))
      ))
      .then(() => self.clients.claim())
  );
});

// The page asks the waiting worker to activate as soon as it is installed.
self.addEventListener('message', (event) => {
  if (event.data && event.data.type === 'SKIP_WAITING') self.skipWaiting();
});

self.addEventListener('fetch', (event) => {
  const req = event.request;
  if (req.method !== 'GET') return;
  const url = new URL(req.url);
  if (url.origin !== self.location.origin) return;

  // Never cache user data or bookings — always live.
  if (url.pathname.indexOf('/api/') === 0) return;

  // Navigations: fresh document when online, cached shell offline.
  if (req.mode === 'navigate') {
    event.respondWith(
      fetch(req)
        .then((res) => {
          // Some WebViews/proxies return 502/503 instead of rejecting when
          // offline — treat any non-OK document as a cache miss.
          if (!res || !res.ok) return caches.match('/index.html');
          const copy = res.clone();
          caches.open(CACHE).then((cache) => cache.put('/index.html', copy));
          return res;
        })
        .catch(() => caches.match('/index.html'))
    );
    return;
  }

  // Hashed WASM/JS/CSS, fonts, images, uploads: cache-first. The hashes
  // change per build so a cached asset is immutable; the document is
  // network-first, which is what pulls in the new hashes after a deploy.
  event.respondWith(
    caches.match(req).then((cached) => {
      if (cached) return cached;
      return fetch(req)
        .then((res) => {
          if (!res || !res.ok) return cached || res;
          if (res.status === 200 && res.type === 'basic') {
            const copy = res.clone();
            caches.open(CACHE).then((cache) => cache.put(req, copy));
          }
          return res;
        })
        .catch(() => cached);
    })
  );
});
