/* 蓁宝学堂 service worker：离线应用壳 + 运行时缓存。
 * __CACHE_VERSION__ 在 Pages 构建时替换为本次提交号，保证每次部署更新缓存。 */
const CACHE_VERSION = "__CACHE_VERSION__";
const SHELL_CACHE = `eq-shell-${CACHE_VERSION}`;
const RUNTIME_CACHE = "eq-runtime-v1";

const SHELL_URLS = [
  "./",
  "./index.html",
  "./manifest.webmanifest",
  "./icons/icon-192.png",
  "./icons/icon-512.png",
  "./icons/icon-maskable-512.png",
  "./icons/apple-touch-icon.png",
];

const CDN_URLS = [
  "https://cdn.tailwindcss.com/3.4.17",
  "https://cdn.jsdelivr.net/npm/hanzi-writer@3.5.0/dist/hanzi-writer.min.js",
];

self.addEventListener("install", (event) => {
  event.waitUntil(
    (async () => {
      const cache = await caches.open(SHELL_CACHE);
      await Promise.all(
        SHELL_URLS.map(async (url) => {
          try {
            await cache.add(new Request(url, { cache: "reload" }));
          } catch (_) {}
        })
      );
      try {
        const res = await fetch("./precache-manifest.json", { cache: "reload" });
        if (res.ok) {
          const assets = await res.json();
          if (Array.isArray(assets)) {
            await Promise.all(
              assets.map(async (url) => {
                try {
                  await cache.add(new Request(url, { cache: "reload" }));
                } catch (_) {}
              })
            );
          }
        }
      } catch (_) {}
      await Promise.all(
        CDN_URLS.map(async (url) => {
          try {
            await cache.add(new Request(url, { mode: "no-cors", cache: "reload" }));
          } catch (_) {}
        })
      );
      await self.skipWaiting();
    })()
  );
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    (async () => {
      const keys = await caches.keys();
      await Promise.all(
        keys.map((key) => {
          if (key.startsWith("eq-shell-") && key !== SHELL_CACHE) {
            return caches.delete(key);
          }
          return undefined;
        })
      );
      await self.clients.claim();
    })()
  );
});

function isCacheable(res) {
  return !!res && (res.ok || res.type === "opaque");
}

async function matchRuntime(request) {
  const cache = await caches.open(RUNTIME_CACHE);
  return cache.match(request, { ignoreSearch: true });
}

async function cacheFirst(request, cacheName) {
  const cache = await caches.open(cacheName);
  const cached = await cache.match(request, { ignoreSearch: true });
  if (cached) return cached;
  try {
    const res = await fetch(request);
    if (isCacheable(res)) {
      cache.put(request, res.clone()).catch(() => {});
    }
    return res;
  } catch (_) {
    return Response.error();
  }
}

async function staleWhileRevalidate(request, cacheName) {
  const cache = await caches.open(cacheName);
  const cached = await cache.match(request, { ignoreSearch: true });
  const update = fetch(request)
    .then((res) => {
      if (isCacheable(res)) {
        cache.put(request, res.clone()).catch(() => {});
      }
      return res;
    })
    .catch(() => null);
  if (cached) {
    update.catch(() => {});
    return cached;
  }
  const res = await update;
  return res || Response.error();
}

// 音频/汉字字表/题库 JSON：首次按需下载并缓存；后续离线也能播放（不发 Range，缓存完整响应）。
async function cacheableMedia(request, url) {
  const cached = await matchRuntime(request);
  if (cached) return cached;
  try {
    const res = await fetch(url.href, { credentials: "same-origin" });
    if (isCacheable(res)) {
      const cache = await caches.open(RUNTIME_CACHE);
      cache.put(url.href, res.clone()).catch(() => {});
    }
    return res;
  } catch (_) {
    return Response.error();
  }
}

self.addEventListener("fetch", (event) => {
  const request = event.request;
  if (request.method !== "GET") return;
  const url = new URL(request.url);
  if (url.protocol !== "http:" && url.protocol !== "https:") return;

  // 页面导航：网络优先，断网时回退到缓存的离线壳。
  if (request.mode === "navigate") {
    event.respondWith(
      (async () => {
        try {
          return await fetch(request);
        } catch (_) {
          const shell = await caches.match("./index.html");
          if (shell) return shell;
          const cache = await caches.open(SHELL_CACHE);
          const root = await cache.match("./");
          return root || Response.error();
        }
      })()
    );
    return;
  }

  const sameOrigin = url.origin === self.location.origin;

  // 第三方 CDN（Tailwind、hanzi-writer）：缓存优先，离线仍保留样式与笔顺库。
  if (!sameOrigin) {
    event.respondWith(
      (async () => {
        const shell = await caches.open(SHELL_CACHE);
        const cached = await shell.match(request);
        if (cached) return cached;
        return staleWhileRevalidate(request, RUNTIME_CACHE);
      })()
    );
    return;
  }

  // 音频、汉字字表和题库 JSON：按需缓存，离线可回放。
  if (
    url.pathname.includes("/audio/") ||
    url.pathname.includes("/hanzi/") ||
    url.pathname.includes("/curriculum/")
  ) {
    event.respondWith(cacheableMedia(request, url));
    return;
  }

  // 应用壳静态资源（wasm / js / 图标）：缓存优先，未命中再走网络（stale-while-revalidate）。
  event.respondWith(
    (async () => {
      const shell = await caches.open(SHELL_CACHE);
      const cached = await shell.match(request, { ignoreSearch: true });
      if (cached) return cached;
      const rt = await matchRuntime(request);
      if (rt) return rt;
      return cacheFirst(request, RUNTIME_CACHE);
    })()
  );
});
