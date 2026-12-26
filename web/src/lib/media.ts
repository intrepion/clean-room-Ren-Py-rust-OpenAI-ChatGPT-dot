// SLB1: bounded, pathless, content-addressed source/media bundles.
import type { Asset } from './assets';
import {parseVideo,videoIndices} from './video';
export const BUNDLE_LIMIT=256*1024*1024;
const MANIFEST_LIMIT=1024*1024,BLOB_LIMIT=64*1024*1024,ENTRY_LIMIT=4096;
export type LibraryAsset=Pick<Asset,'id'|'pose'>&{kind:Asset['kind']|'video';sha256:string;blob:Blob};
export type MediaBundle={revision:string;project:unknown;assets:LibraryAsset[];file:Blob};
const mime=(kind:LibraryAsset['kind'])=>kind==='video'?'video/x-msvideo':kind==='audio'?'audio/wav':'image/png';
const validId=(v:unknown):v is string=>typeof v==='string'&&/^[A-Za-z0-9_-]{1,64}$/.test(v);
const validHash=(v:unknown):v is string=>typeof v==='string'&&/^[a-f0-9]{64}$/.test(v);
const readList=(v:unknown):unknown[]=>{if(!Array.isArray(v)||v.length>ENTRY_LIMIT)throw Error('Invalid manifest list.');return v;};
const record=(v:unknown):Record<string,unknown>=>{if(!v||typeof v!=='object'||Array.isArray(v))throw Error('Invalid manifest entry.');return v as Record<string,unknown>;};
export async function sha256(bytes:ArrayBuffer):Promise<string>{
 return Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',bytes)),b=>b.toString(16).padStart(2,'0')).join('');
}
function tag(bytes:Uint8Array,a:number,b:number){return String.fromCharCode(...bytes.subarray(a,b));}
function verifyHeader(data:ArrayBuffer,kind:LibraryAsset['kind'],blob?:Blob) {
 if(kind==='video'){const index=parseVideo(data);if(blob)videoIndices.set(blob,index);return;}
 const b=new Uint8Array(data),v=new DataView(data);
 if(kind==='audio'){
  if(b.length<44||tag(b,0,4)!=='RIFF'||tag(b,8,16)!=='WAVEfmt '||tag(b,36,40)!=='data'||v.getUint32(4,true)!==b.length-8||v.getUint32(16,true)!==16||v.getUint16(20,true)!==1||v.getUint16(34,true)!==16)throw Error('Invalid PCM WAV header.');
  const channels=v.getUint16(22,true),rate=v.getUint32(24,true),block=channels*2,payload=b.length-44;
  if(channels<1||channels>2||rate<8000||rate>48000||v.getUint16(32,true)!==block||v.getUint32(28,true)!==rate*block||v.getUint32(40,true)!==payload||!payload||payload%block)throw Error('Invalid PCM WAV length or parameters.');
 }else{
  if(b.length<33||![137,80,78,71,13,10,26,10].every((x,i)=>b[i]===x)||v.getUint32(8)!==13||tag(b,12,16)!=='IHDR')throw Error('Invalid PNG header.');
  const w=v.getUint32(16),h=v.getUint32(20);
  if(!w||!h||w>2048||h>2048)throw Error('PNG dimensions exceed limit.');
  for(let i=8;i+12<=b.length;){const n=v.getUint32(i);if(n>b.length-i-12)break;if(tag(b,i+4,i+8)==='acTL')throw Error('Animated PNG is not supported.');i+=n+12;}
 }
}
export async function parseMediaBundle(file:Blob):Promise<MediaBundle>{
 if(file.size<8||file.size>BUNDLE_LIMIT)throw Error('Invalid bundle header or size.');
 const h=await file.slice(0,8).arrayBuffer();
 if(tag(new Uint8Array(h),0,4)!=='SLB1')throw Error('Invalid bundle header.');
 const len=new DataView(h).getUint32(4);
 if(!len||len>MANIFEST_LIMIT||8+len>file.size)throw Error('Invalid manifest size.');
 const raw=await file.slice(8,8+len).arrayBuffer(),revision=await sha256(raw);
 const m=record(JSON.parse(new TextDecoder('utf-8',{fatal:true}).decode(raw)));
 if(m.format!=='storyloom-media-v1'||record(m.project).format!=='storyloom-project-v2')throw Error('Unsupported manifest format.');
 const refs=new Map<string,{kind:LibraryAsset['kind'];ids:{id:string;pose:string}[]}>();
 const keys=new Set<string>();
 for(const item of readList(m.assets)){
  const a=record(item),kind=a.kind as LibraryAsset['kind'];
  if(!['audio','sprite','background','video'].includes(kind)||!validId(a.id)||typeof a.pose!=='string'||(kind==='sprite'?!validId(a.pose):a.pose!=='')||!validHash(a.sha256))throw Error('Invalid asset metadata.');
  const key=kind+'|'+a.id+'|'+a.pose;
  if(keys.has(key))throw Error('Duplicate asset mapping.');keys.add(key);
  const ref=refs.get(a.sha256);
  if(ref){
   if(mime(ref.kind)!==mime(kind))throw Error('Incompatible blob kinds.');
   ref.ids.push({id:key,pose:a.pose});
  }else refs.set(a.sha256,{kind,ids:[{id:key,pose:a.pose}]});
 }
 let offset=8+len;
 const assets:LibraryAsset[]=[],seen=new Set<string>();
 for(const item of readList(m.blobs)){
  const desc=record(item),hash=desc.sha256,size=desc.size;
  if(!validHash(hash)||seen.has(hash)||typeof size!=='number'||!Number.isSafeInteger(size)||size<1||size>BLOB_LIMIT)throw Error('Invalid or duplicate blob descriptor.');
  const ref=refs.get(hash);
  if(!ref)throw Error('Unreferenced blob.');
  if(offset+size>file.size)throw Error('Truncated blob.');
  const blob=file.slice(offset,offset+size,mime(ref.kind)),data=await blob.arrayBuffer();
  if(await sha256(data)!==hash)throw Error('Blob digest mismatch.');
  verifyHeader(data,ref.kind,blob);
  for(const {id:key,pose} of ref.ids){const [kind,id]=key.split('|');assets.push({kind:kind as LibraryAsset['kind'],id,pose,sha256:hash,blob});}
  seen.add(hash);offset+=size;
 }
 if(seen.size!==refs.size||offset!==file.size)throw Error('Missing blob or trailing bytes.');
 assets.sort((a,b)=>{const x=a.kind+'|'+a.id+'|'+a.pose,y=b.kind+'|'+b.id+'|'+b.pose;return x<y?-1:x>y?1:0;});
 return {revision,project:m.project,assets,file};
}

export type MediaCheckpoint={format:'storyloom-media-checkpoint-v1';revision:string;save:string};
export function readMediaCheckpoint(value:unknown):MediaCheckpoint {
 const p=record(value);
 if(p.format!=='storyloom-media-checkpoint-v1'||!validHash(p.revision)||typeof p.save!=='string'||p.save.length>32*1024+21||!/^SL1:[0-9a-f]{16}:[aA-P]*$/.test(p.save))throw Error('Invalid media checkpoint.');
 return {format:p.format,revision:p.revision,save:p.save};
}
function openDb():Promise<IDBDatabase>{
 return new Promise((resolve,reject)=>{
  const r=indexedDB.open('storyloom-media-v1',1);
  r.onupgradeneeded=()=>{r.result.createObjectStore('bundles');r.result.createObjectStore('latest');};
  r.onsuccess=()=>resolve(r.result);r.onerror=()=>reject(r.error);r.onblocked=()=>reject(Error('Media database is blocked.'));
 });
}
const key=(scope:string,revision:string)=>scope+'|'+revision;
export async function installMedia(scope:string,bundle:MediaBundle):Promise<void>{
 const db=await openDb();
 try{await new Promise<void>((resolve,reject)=>{
  const tx=db.transaction(['bundles','latest'],'readwrite');
  tx.oncomplete=()=>resolve();tx.onabort=()=>reject(tx.error||Error('Media storage aborted.'));
  try{tx.objectStore('bundles').put(bundle.file,key(scope,bundle.revision));
  tx.objectStore('latest').put(bundle.revision,scope);}catch(e){tx.abort();reject(e);}
 });}finally{db.close();}
}
async function get(store:'bundles'|'latest',k:string):Promise<unknown>{
 const db=await openDb();
 try{return await new Promise((resolve,reject)=>{const r=db.transaction(store).objectStore(store).get(k);r.onsuccess=()=>resolve(r.result);r.onerror=()=>reject(r.error);});}finally{db.close();}
}
export async function openInstalledMedia(scope:string,revision?:string):Promise<MediaBundle>{
 const id=revision??await get('latest',scope);
 if(!validHash(id))throw Error('No installed media library.');
 const file=await get('bundles',key(scope,id));
 if(!(file instanceof Blob))throw Error('Matching media library is not installed.');
 const bundle=await parseMediaBundle(file);
 if(bundle.revision!==id)throw Error('Stored media revision mismatch.');
 return bundle;
}

export type LibraryDraftAsset=Pick<LibraryAsset,'kind'|'id'|'pose'|'blob'>;
export async function createMediaBundle(project:unknown,entries:LibraryDraftAsset[]):Promise<MediaBundle>{
 if(record(project).format!=='storyloom-project-v2'||entries.length>ENTRY_LIMIT)throw Error('Invalid media draft.');
 const keys=new Set<string>(),blobs=new Map<string,Blob>(),assets:Record<string,unknown>[]=[];
 let total=0;
 for(const entry of entries){
  if(!['audio','background','sprite','video'].includes(entry.kind)||!validId(entry.id)||(entry.kind==='sprite'?!validId(entry.pose):entry.pose!=='')||!(entry.blob instanceof Blob)||!entry.blob.size||entry.blob.size>BLOB_LIMIT)throw Error('Invalid media draft asset.');
  const k=entry.kind+'|'+entry.id+'|'+entry.pose;
  if(keys.has(k))throw Error('Duplicate asset mapping.');keys.add(k);
  const data=await entry.blob.arrayBuffer();verifyHeader(data,entry.kind);
  const hash=await sha256(data);
  if(!blobs.has(hash)){total+=entry.blob.size;if(total>BUNDLE_LIMIT)throw Error('Bundle exceeds size limit.');blobs.set(hash,entry.blob);}
  assets.push({kind:entry.kind,id:entry.id,pose:entry.pose,sha256:hash});
 }
 const manifest={format:'storyloom-media-v1',project,blobs:Array.from(blobs,([sha256,blob])=>({sha256,size:blob.size})),assets};
 const raw=new TextEncoder().encode(JSON.stringify(manifest)),header=new Uint8Array(8);
 header.set([83,76,66,49]);new DataView(header.buffer).setUint32(4,raw.length);
 if(raw.length>MANIFEST_LIMIT||8+raw.length+total>BUNDLE_LIMIT)throw Error('Bundle exceeds size limit.');
 return parseMediaBundle(new Blob([header,raw,...blobs.values()],{type:'application/octet-stream'}));
}

/** Explicit install fetch. A partial or oversized response never marks a library installed. */
export async function fetchMedia(url:string):Promise<MediaBundle>{
 const response=await fetch(url);
 if(!response.ok||!response.body||response.status!==200||Number(response.headers.get('content-length'))>BUNDLE_LIMIT)throw Error('Media download unavailable or too large.');
 const reader=response.body.getReader(),chunks:Uint8Array<ArrayBuffer>[]= [];let total=0;
 try{
  while(true){const {done,value}=await reader.read();if(done)break;total+=value.byteLength;if(total>BUNDLE_LIMIT){await reader.cancel();throw Error('Media download exceeds size limit.');}chunks.push(new Uint8Array(value));}
 }finally{reader.releaseLock();}
 return parseMediaBundle(new Blob(chunks,{type:'application/octet-stream'}));
}
