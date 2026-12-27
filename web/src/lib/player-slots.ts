// Independent slots, backed by transactional IndexedDB. The prior default
// localStorage checkpoint remains untouched and can still be loaded.
export const slots=['1','2','3','4','5','6','quick','auto'] as const;
export type Slot=typeof slots[number];
export type SlotSummary={scene:string;speaker:string;line:string;at:number;thumbnail?:string};
export type SlotValue={summary:SlotSummary;checkpoint:unknown};
function openDb():Promise<IDBDatabase>{
 return new Promise((resolve,reject)=>{
  const req=indexedDB.open('storyloom-player-slots-v1',1);
  req.onupgradeneeded=()=>{req.result.createObjectStore('slots');req.result.createObjectStore('summaries');};
  req.onsuccess=()=>resolve(req.result);req.onerror=()=>reject(req.error);req.onblocked=()=>reject(Error('Save database is blocked.'));
 });
}
function key(scope:string,slot:Slot){if(!slots.includes(slot))throw Error('Invalid slot.');return JSON.stringify([scope,slot]);}
export async function writeSlot(scope:string,slot:Slot,value:SlotValue){
 const db=await openDb();
 try{await new Promise<void>((resolve,reject)=>{
  const tx=db.transaction(['slots','summaries'],'readwrite');
  tx.oncomplete=()=>resolve();tx.onabort=()=>reject(tx.error||Error('Save failed.'));
  try{tx.objectStore('slots').put(value.checkpoint,key(scope,slot));tx.objectStore('summaries').put(value.summary,key(scope,slot));}
  catch(e){tx.abort();reject(e);}
 });}finally{db.close();}
}
async function get<T>(store:string,scope:string,slot:Slot):Promise<T|undefined>{
 const db=await openDb();
 try{return await new Promise((resolve,reject)=>{
  const tx=db.transaction(store,'readonly'),r=tx.objectStore(store).get(key(scope,slot));
  r.onsuccess=()=>resolve(r.result as T|undefined);r.onerror=()=>reject(r.error);
 });}finally{db.close();}
}
export const readSlot=(scope:string,slot:Slot)=>get<unknown>('slots',scope,slot);
export const readSlotSummary=(scope:string,slot:Slot)=>get<SlotSummary>('summaries',scope,slot);
