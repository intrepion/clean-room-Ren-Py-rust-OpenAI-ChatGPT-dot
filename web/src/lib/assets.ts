// Portable, bounded, local-only PNG image data.
export type Asset = {kind:'background'|'sprite';id:string;pose:string;data:string};
export const ASSET_LIMIT=256*1024, TOTAL_ASSET_LIMIT=512*1024;
export const assetKey=(a:Asset)=>a.kind+'|'+a.id+'|'+a.pose;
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
export function readAssets(value:unknown):Asset[]{
 if(value===undefined)return [];
 if(!Array.isArray(value)||value.length>16)throw new Error('Invalid asset collection.');
 const result:Asset[]=[];let total=0;const keys=new Set<string>();
 for(const raw of value){
  if(!raw||!['background','sprite'].includes(raw.kind)||typeof raw.id!=='string'||!validId(raw.id)||typeof raw.pose!=='string'||(raw.kind==='background'?raw.pose!=='':!validId(raw.pose))||typeof raw.data!=='string')throw new Error('Invalid asset metadata.');
  const asset:Asset={kind:raw.kind,id:raw.id,pose:raw.pose,data:raw.data};
  const key=assetKey(asset);if(keys.has(key))throw new Error('Duplicate asset mapping.');
  keys.add(key);total+=decodePng(asset.data).length;if(total>TOTAL_ASSET_LIMIT)throw new Error('Project PNG budget exceeded (512 KiB).');
  result.push(asset);
 }
 return result.sort((a,b)=>assetKey(a)<assetKey(b)?-1:assetKey(a)>assetKey(b)?1:0);
}
export async function verifyAssets(assets:Asset[]){
 for(const a of assets){const bytes=decodePng(a.data);try{const bitmap=await createImageBitmap(new Blob([bytes],{type:'image/png'}));bitmap.close();}catch{throw new Error('PNG could not be decoded: '+a.id);}}
}
export function setImage(image:HTMLImageElement,asset:Asset|undefined){
 if(!asset){image.hidden=true;image.removeAttribute('src');return;}
 const url='data:image/png;base64,'+asset.data;if(image.getAttribute('src')!==url)image.src=url;image.hidden=false;
}
