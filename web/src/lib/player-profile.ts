// Player profile is local presentation/progression data, never part of the
// deterministic story journal. Exact read keys prevent skipping unread text.
export type Profile = {seen:string[];unlocked:string[]};
const MAX_SEEN=8192,MAX_SEEN_BYTES=750_000;
export const emptyProfile=():Profile=>({seen:[],unlocked:[]});
const id=(s:unknown):s is string=>typeof s==='string'&&/^[a-zA-Z0-9_-]{1,64}$/.test(s);
export function readProfile(raw:string|null):Profile{
 if(!raw||raw.length>MAX_SEEN_BYTES+20_000)return emptyProfile();
 try{
  const p=JSON.parse(raw);
  if(!p||!Array.isArray(p.seen)||!Array.isArray(p.unlocked))return emptyProfile();
  return mergeProfile(emptyProfile(),p.seen.filter((s:unknown)=>typeof s==='string'),p.unlocked.filter(id));
 }catch{return emptyProfile();}
}
export function mergeProfile(previous:Profile,seen:string[],unlocked:string[]):Profile{
 const nextSeen=new Set(previous.seen), nextUnlocked=new Set(previous.unlocked);
 let size=JSON.stringify(previous.seen).length;
 for(const key of seen){if(!key||key.length>8192||nextSeen.has(key))continue;
  const cost=JSON.stringify(key).length+1;if(nextSeen.size>=MAX_SEEN||size+cost>MAX_SEEN_BYTES)break;
  nextSeen.add(key);size+=cost;
 }
 for(const value of unlocked){if(id(value)&&nextUnlocked.size<256)nextUnlocked.add(value);}
 return {seen:[...nextSeen],unlocked:[...nextUnlocked]};
}
export function readKey(scene:string,speaker:string,line:string){return JSON.stringify([scene,speaker,line]);}
export type GalleryEntry={id:string;title:string;description:string;background:string;unlock:string;scene?:string};
export function readGallery(value:unknown):GalleryEntry[]{
 if(!Array.isArray(value)||value.length>64)throw Error('Invalid gallery.');
 const ids=new Set<string>();
 return value.map(e=>{
  if(!e||!id(e.id)||ids.has(e.id)||e.unlock!=='unlock_'+e.id||!id(e.background)||typeof e.title!=='string'||!e.title||e.title.length>120||typeof e.description!=='string'||e.description.length>500||e.scene!==undefined&&!id(e.scene))throw Error('Invalid gallery entry.');
  ids.add(e.id);return {id:e.id,title:e.title,description:e.description,background:e.background,unlock:e.unlock,scene:e.scene};
 });
}
export function unlockedEntries(entries:GalleryEntry[],inspector:string):string[]{
 const vars=new Set(inspector.split('\n').filter(s=>s.startsWith('V\t')&&s.endsWith('\tyes')).map(s=>s.split('\t')[1]));
 return entries.filter(e=>vars.has(e.unlock)).map(e=>e.id);
}
