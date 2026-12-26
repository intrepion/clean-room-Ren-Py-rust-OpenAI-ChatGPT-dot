// Portable, bounded, local-only PNG and canonical PCM WAV data.
export type Asset = {kind:'background'|'sprite'|'audio';id:string;pose:string;data:string};
import type { LibraryAsset } from './media';
export type PlayableAsset=Asset|LibraryAsset;
const urls=new WeakMap<Blob,string>();
export function assetUrl(asset:PlayableAsset,mime:string):string {
 if('data' in asset)return 'data:'+mime+';base64,'+asset.data;
 let url=urls.get(asset.blob);
 if(!url){url=URL.createObjectURL(asset.blob);urls.set(asset.blob,url);}
 return url;
}
export function releaseMedia(assets:PlayableAsset[]){
 for(const asset of assets){if('blob' in asset){const url=urls.get(asset.blob);if(url){URL.revokeObjectURL(url);urls.delete(asset.blob);}}}
}
export const ASSET_LIMIT=256*1024, TOTAL_ASSET_LIMIT=512*1024, AUDIO_LIMIT=1024*1024, TOTAL_AUDIO_LIMIT=2*1024*1024;
export const assetKey=(a:Pick<PlayableAsset,'kind'|'id'|'pose'>)=>a.kind+'|'+a.id+'|'+a.pose;
const validId=(s:string)=>/^[A-Za-z0-9_-]{1,64}$/.test(s);
export function encodeBytes(bytes:Uint8Array):string {
 let result='';for(let i=0;i<bytes.length;i+=8192)result+=String.fromCharCode(...bytes.subarray(i,i+8192));
 return btoa(result);
}
export function decodePng(data:string):Uint8Array {
 if(data.length>Math.ceil(ASSET_LIMIT/3)*4||!(/^[A-Za-z0-9+/]*={0,2}$/.test(data)))throw new Error('PNG exceeds the size limit or has invalid data.');
 const decoded=atob(data);
 if(btoa(decoded)!==data||decoded.length>ASSET_LIMIT)throw new Error('PNG exceeds the size limit or is not canonical base64.');
 const bytes=Uint8Array.from(decoded,c=>c.charCodeAt(0));
 if(bytes.length<33||![137,80,78,71,13,10,26,10].every((b,i)=>bytes[i]===b)||String.fromCharCode(...bytes.slice(12,16))!=='IHDR')throw new Error('Invalid PNG header.');
 const view=new DataView(bytes.buffer);const width=view.getUint32(16),height=view.getUint32(20);
 if(view.getUint32(8)!==13||!width||!height||width>2048||height>2048||width*height>4_194_304)throw new Error('PNG dimensions exceed 2048 by 2048.');
 for(let i=8;i+12<=bytes.length;){
  const length=view.getUint32(i);
  if(length>bytes.length-i-12)break;
  if(String.fromCharCode(...bytes.slice(i+4,i+8))==='acTL')throw new Error('Animated PNG is not supported.');
  i+=length+12;
 }
 return bytes;
}
export function decodeWave(data:string):Uint8Array {
 if(data.length>Math.ceil(AUDIO_LIMIT/3)*4||!(/^[A-Za-z0-9+/]*={0,2}$/.test(data)))throw new Error('WAV exceeds the size limit or has invalid data.');
 const decoded=atob(data);
 if(btoa(decoded)!==data||decoded.length>AUDIO_LIMIT)throw new Error('WAV exceeds the size limit or is not canonical base64.');
 const bytes=Uint8Array.from(decoded,c=>c.charCodeAt(0));
 if(bytes.length<44)throw new Error('Truncated PCM WAV.');
 const view=new DataView(bytes.buffer),tag=(start:number,end:number)=>String.fromCharCode(...bytes.slice(start,end)),u16=(i:number)=>view.getUint16(i,true),u32=(i:number)=>view.getUint32(i,true);
 if(tag(0,4)!=='RIFF'||tag(8,16)!=='WAVEfmt '||u32(4)!==bytes.length-8||u32(16)!==16||u16(20)!==1||u16(34)!==16||tag(36,40)!=='data')throw new Error('Unsupported canonical PCM WAV header.');
 const channels=u16(22),rate=u32(24),block=channels*2,payload=bytes.length-44;
 if(channels<1||channels>2||rate<8000||rate>48000||u16(32)!==block||u32(28)!==rate*block||u32(40)!==payload||!payload||payload%block)throw new Error('Invalid PCM WAV parameters or length.');
 return bytes;
}
export function readAssets(value:unknown):Asset[]{
 if(value===undefined)return [];
 if(!Array.isArray(value)||value.length>128)throw new Error('Invalid asset collection.');
 const result:Asset[]=[];let total=0,audioTotal=0,imageCount=0;const keys=new Set<string>();
 for(const raw of value){
  if(!raw||!['background','sprite','audio'].includes(raw.kind)||typeof raw.id!=='string'||!validId(raw.id)||typeof raw.pose!=='string'||(raw.kind==='sprite'?!validId(raw.pose):raw.pose!=='')||typeof raw.data!=='string')throw new Error('Invalid asset metadata.');
  const asset:Asset={kind:raw.kind,id:raw.id,pose:raw.pose,data:raw.data};
  const key=assetKey(asset);if(keys.has(key))throw new Error('Duplicate asset mapping.');
  keys.add(key);if(asset.kind==='audio'){audioTotal+=decodeWave(asset.data).length;if(audioTotal>TOTAL_AUDIO_LIMIT)throw new Error('Project WAV budget exceeded (2 MiB).');}else{imageCount++;total+=decodePng(asset.data).length;if(imageCount>16||total>TOTAL_ASSET_LIMIT)throw new Error('Project PNG budget exceeded (16 files / 512 KiB).');}
  result.push(asset);
 }
 return result.sort((a,b)=>assetKey(a)<assetKey(b)?-1:assetKey(a)>assetKey(b)?1:0);
}
export async function verifyAssets(assets:Asset[]){
 for(const a of assets){if(a.kind==='audio'){decodeWave(a.data);continue;}const bytes=decodePng(a.data);try{const bitmap=await createImageBitmap(new Blob([bytes],{type:'image/png'}));bitmap.close();}catch{throw new Error('PNG could not be decoded: '+a.id);}}
}
export function setImage(image:HTMLImageElement,asset:PlayableAsset|undefined){
 if(!asset){image.hidden=true;image.removeAttribute('src');return;}
 const url=assetUrl(asset,'image/png');if(image.getAttribute('src')!==url)image.src=url;image.hidden=false;
}
