import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
import { resolve, extname, sep } from 'node:path';
const base=process.env.STORYLOOM_BASE||'/';
const root=resolve(process.env.STORYLOOM_OUT_DIR||'dist');
const mime={'.html':'text/html; charset=utf-8','.js':'text/javascript; charset=utf-8','.css':'text/css; charset=utf-8','.wasm':'application/wasm','.loom':'text/plain; charset=utf-8'};
createServer(async(req,res)=>{
 try{
 const pathname=decodeURIComponent(new URL(req.url,'http://localhost').pathname);
 if(!pathname.startsWith(base)) {res.writeHead(404).end();return;}
 const relative=pathname.slice(base.length)||'index.html';
 const file=resolve(root,relative.endsWith('/')?relative+'index.html':relative);
 if(!file.startsWith(root+sep)){res.writeHead(404).end();return;}
 const data=await readFile(file);
 res.writeHead(200,{'Content-Type':mime[extname(file)]||'application/octet-stream','Cache-Control':'no-cache'}).end(data);
 }catch{res.writeHead(404).end();}
}).listen(4175,'127.0.0.1');
