// Zylos Cockpit — Service Worker (F12: PWA offline para leitura de rastros)
//
// - Páginas: rede primeiro; sem rede, a última versão do app guardada.
// - Arquivos do build (wasm, js, css, fontes, ícones): o Trunk põe hash no nome, então
//   guardar e servir do cache é seguro.
// - API: as listas e os rastros de execução (`GET /api/v1/execucoes...`, `/custos`,
//   `/datasets`, `/experimentos`) vão à rede primeiro e ficam guardados; sem rede, o cockpit
//   mostra a última cópia. Streams (SSE), envios e todo o resto nunca passam pelo cache.

const VERSAO = 'zylos-v1';
const APP = `${VERSAO}-app`;
const API = `${VERSAO}-api`;
const MAX_API = 300;

self.addEventListener('install', (event) => {
  event.waitUntil(
    caches.open(APP).then((c) => c.addAll(['/', '/index.html', '/manifest.json']).catch(() => {}))
      .then(() => self.skipWaiting())
  );
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches.keys()
      .then((keys) => Promise.all(keys.filter((k) => !k.startsWith(VERSAO)).map((k) => caches.delete(k))))
      .then(() => self.clients.claim())
  );
});

function apiLegivel(url) {
  const p = url.pathname;
  if (!p.includes('/api/v1/')) return false;
  if (p.endsWith('/eventos') || p.includes('/agui/')) return false;
  return /\/api\/v1\/(execucoes(\/[^/]+(\/rastro)?)?|custos|datasets(\/[^/]+)?|experimentos(\/[^/]+)?)$/.test(p);
}

async function limitar(nome, max) {
  const c = await caches.open(nome);
  const chaves = await c.keys();
  for (let i = 0; i < chaves.length - max; i++) await c.delete(chaves[i]);
}

async function redePrimeiro(req, nome) {
  const c = await caches.open(nome);
  try {
    const r = await fetch(req);
    if (r.ok) {
      c.put(req, r.clone());
      if (nome === API) limitar(API, MAX_API);
    }
    return r;
  } catch (e) {
    const guardada = await c.match(req);
    if (guardada) return guardada;
    if (req.mode === 'navigate') {
      const app = (await c.match('/index.html')) || (await c.match('/'));
      if (app) return app;
    }
    return new Response(JSON.stringify({ title: 'Sem conexão', detail: 'Sem rede e sem cópia guardada.' }), {
      status: 503,
      headers: { 'content-type': 'application/problem+json' },
    });
  }
}

async function cacheprimeiro(req) {
  const c = await caches.open(APP);
  const guardada = await c.match(req);
  if (guardada) return guardada;
  const r = await fetch(req);
  if (r.ok) c.put(req, r.clone());
  return r;
}

self.addEventListener('fetch', (event) => {
  const req = event.request;
  if (req.method !== 'GET') return;
  const url = new URL(req.url);
  if (req.headers.get('accept') === 'text/event-stream') return;
  if (apiLegivel(url)) {
    event.respondWith(redePrimeiro(req, API));
    return;
  }
  if (url.origin !== self.location.origin) return;
  if (req.mode === 'navigate') {
    event.respondWith(redePrimeiro(req, APP));
    return;
  }
  if (/\.(wasm|js|css|woff2?|ttf|png|svg|ico|webp|json)$/.test(url.pathname)) {
    // Com hash no nome (o Trunk gera `-<hash>.`), o arquivo nunca muda: cache primeiro.
    const comHash = /-[0-9a-f]{12,}(_bg)?\.[a-z0-9]+$/.test(url.pathname);
    event.respondWith(comHash ? cacheprimeiro(req) : redePrimeiro(req, APP));
  }
});
