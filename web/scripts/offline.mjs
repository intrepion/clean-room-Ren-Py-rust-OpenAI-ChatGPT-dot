import { readdir, readFile, writeFile } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import { relative } from 'node:path';
const root=process.env.STORYLOOM_OUT_DIR||'dist';
async function walk(dir) {
  const files = [];
  for (const entry of await readdir(dir,{withFileTypes:true})) {
    const name = dir+'/'+entry.name;
    if(entry.isDirectory()) files.push(...await walk(name)); else files.push(name);
  }
  return files;
}
const files = (await walk(root)).filter(f=>!f.endsWith('/sw.js')&&!f.endsWith('.slb')&&!f.endsWith('/runtime-script.wasm')).sort();
const hash = createHash('sha256');
for(const f of files) hash.update('dist/'+relative(root,f).replaceAll('\\','/')).update(await readFile(f));
const version = hash.digest('hex').slice(0,16);
const assets = files.map(f=>'./'+relative(root,f).replaceAll('\\','/'));
await writeFile(root+'/sw.js',`
const prefix = 'storyloom-' + self.registration.scope + '-';
const cacheName = prefix + '${version}';
const assets = ${JSON.stringify(assets)};
self.addEventListener('install', event => event.waitUntil(caches.open(cacheName).then(c => c.addAll(assets)).then(() => self.skipWaiting())));
self.addEventListener('activate', event => event.waitUntil(caches.keys().then(keys => Promise.all(keys.filter(k => k.startsWith(prefix) && k !== cacheName).map(k => caches.delete(k)))).then(() => self.clients.claim())));
self.addEventListener('fetch', event => {
 const url = new URL(event.request.url);
 if(event.request.method !== 'GET' || !url.href.startsWith(self.registration.scope)) return;
 event.respondWith(caches.open(cacheName).then(async cache => {
   const hit = await cache.match(event.request);
   if(hit) return hit;
   if(event.request.mode === 'navigate') {
     // A directory URL and its index.html are the same static page. Resolve
     // the selected sample rather than falling back to the workbench offline.
     if(url.pathname.endsWith('/')) {
       const page = new URL(url.pathname + 'index.html', url.origin);
       const document = await cache.match(page.href);
       if(document) return document;
     }
     return (await cache.match('./index.html')) || fetch(event.request);
   }
   return fetch(event.request);
 }));
});
`);
