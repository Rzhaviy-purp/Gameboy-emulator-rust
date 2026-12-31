// Офлайн: сначала сеть (чтобы обновления приходили сразу), без сети берём сохранённую копию.
const CACHE='gb-v2';
const FILES=['./','index.html','gameboy.wasm','demo/tobu.gb','manifest.webmanifest','icon.svg','snow.js'];
self.addEventListener('install',e=>{e.waitUntil(caches.open(CACHE).then(c=>c.addAll(FILES)));self.skipWaiting()});
self.addEventListener('activate',e=>e.waitUntil(self.clients.claim()));
self.addEventListener('fetch',e=>{
  const r=e.request;
  if(r.method!=='GET'||new URL(r.url).origin!==location.origin)return;
  e.respondWith(fetch(r).then(res=>{
    if(res.ok){const copy=res.clone();e.waitUntil(caches.open(CACHE).then(c=>c.put(r.url.split('?')[0],copy)))}
    return res;
  }).catch(()=>caches.match(r,{ignoreSearch:true}).then(m=>m||Response.error())));
});
