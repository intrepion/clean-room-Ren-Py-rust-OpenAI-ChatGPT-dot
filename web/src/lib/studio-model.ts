// Studio edits the existing portable project, not a second story format.
import {readAssets,type Asset} from './assets';
import {readGallery,type GalleryEntry} from './player-profile';
import {parseAuthoringWire} from './authoring';
export type StudioFile={name:string;source:string};
export type StudioProject={format:'storyloom-project-v3';title:string;files:StudioFile[];activeFile:string;assets:Asset[];gallery?:GalleryEntry[]};
export type Graph=ReturnType<typeof parseAuthoringWire>;
export type Scene=Graph['scenes'][number];
export type Row={file:number;index:number;line:number;raw:string;verb:string;rest:string;fields:string[];scene:string|null;global:boolean};
export type Patch={file:number;index:number;remove:number;lines:string[]};
export type Sprite={id:string;pose:string;slot:'left'|'center'|'right';x:number;y:number;scale:number;opacity:number};
export const SOURCE_LIMIT=512*1024,PROJECT_LIMIT=4*1024*1024,FILE_COUNT=128;
const encoder=new TextEncoder();
export const combined=(project:StudioProject)=>project.files.map(f=>f.source).join('\n');
export const identifier=(value:string)=>/^[A-Za-z0-9_-]{1,64}$/.test(value);
export const fileName=(value:string)=>/^[A-Za-z0-9][A-Za-z0-9_.-]{0,58}\.loom$/.test(value);
const globalVerbs=new Set(['character','translate','rig','rig-layer','rig-clip','rig-key','rig-opacity','ui-template','template-style','template-widget','template-place','template-embed']);
export const dialogueVerbs=new Set(['say','speak','say-rich','say-format']);
const terminalVerbs=new Set(['choice','go','end','return']);
export const blankProject=():StudioProject=>({format:'storyloom-project-v3',title:'Untitled story',files:[{name:'story.loom',source:'scene start|room\nend\n'}],activeFile:'story.loom',assets:[]});
export function readStudioProject(data:unknown):StudioProject{
 if(!data||typeof data!=='object'||Array.isArray(data))throw Error('Invalid project file.');
 const raw=data as Omit<Partial<StudioProject>,'format'>&{source?:unknown;format?:string};
 const p=raw.format==='storyloom-project-v1'&&typeof raw.source==='string'?{format:'storyloom-project-v3',title:raw.title,files:[{name:'story.loom',source:raw.source}],activeFile:'story.loom',assets:[],gallery:raw.gallery}:raw.format==='storyloom-project-v2'?{...raw,format:'storyloom-project-v3',assets:[]}:raw;
 if(p.format!=='storyloom-project-v3'||typeof p.title!=='string'||!p.title.isWellFormed()||p.title.length>120||!Array.isArray(p.files)||p.files.length<1||p.files.length>FILE_COUNT||typeof p.activeFile!=='string')throw Error('Invalid project format or title.');
 const names=new Set<string>();
 for(const f of p.files){
  if(!f||typeof f.name!=='string'||!fileName(f.name)||typeof f.source!=='string'||!f.source.isWellFormed()||names.has(f.name.toLowerCase()))throw Error('Invalid or duplicate source file name.');
  names.add(f.name.toLowerCase());
 }
 const project:StudioProject={format:'storyloom-project-v3',title:p.title,files:p.files.map(f=>({name:f.name,source:f.source})),activeFile:p.activeFile,assets:readAssets(p.assets),...(p.gallery===undefined?{}:{gallery:readGallery(p.gallery)})};
 if(!project.files.some(f=>f.name===project.activeFile)||encoder.encode(combined(project)).length>SOURCE_LIMIT||encoder.encode(JSON.stringify(project)).length>PROJECT_LIMIT)throw Error('Project source or portable file exceeds its limit.');
 return project;
}
export function field(value:string,label:string,max=8192){
 const text=value.trim();
 if(!text||!text.isWellFormed()||/[|\r\n\u0000]/.test(text)||encoder.encode(text).length>max)throw Error(label+' must be nonempty, within its size limit, and contain no pipe or line break.');
 return text;
}
export function idField(value:string,label:string){
 if(!identifier(value))throw Error(label+' must use 1–64 letters, digits, underscores or hyphens.');
 return value;
}
// This is a lossless line index of validated source. The Rust parser supplies
// exact scene headers and grammar authority; script bodies are never treated
// as visual editor commands, even if their text looks like a scene or choice.
export function rows(project:StudioProject,graph:Graph):Row[]{
 const headers=new Map(graph.scenes.map(scene=>[scene.line,scene.id]));
 let current:string|null=null,line=0,script=false;
 const output:Row[]=[];
 for(let file=0;file<project.files.length;file++){
  const lines=project.files[file].source.split('\n');
  for(let index=0;index<lines.length;index++){
   line++;
   const raw=lines[index],trim=raw.trim(),header=headers.get(line);
   if(header)current=header;
   const divider=trim.indexOf(' ');
   let verb=divider<0?trim:trim.slice(0,divider),rest=divider<0?'':trim.slice(divider+1),global=globalVerbs.has(verb);
   if(script){verb='script-body';rest='';global=false;if(trim==='script-end')script=false;}
   else if(trim==='script-begin'){script=true;verb='script-begin';rest='';}
   output.push({file,index,line,raw,verb,rest,fields:rest.split('|').map(v=>v.trim()),scene:current,global});
  }
 }
 return output;
}
export const sceneRows=(index:Row[],scene:string)=>index.filter(row=>row.scene===scene&&!row.global&&row.verb!=='scene');
export const headerRow=(index:Row[],scene:string)=>index.find(row=>row.verb==='scene'&&row.scene===scene)!;
export const choices=(index:Row[],scene:string)=>sceneRows(index,scene).filter(row=>row.verb==='choice');
export const dialogues=(index:Row[],scene:string)=>sceneRows(index,scene).filter(row=>dialogueVerbs.has(row.verb));
export function beats(index:Row[],scene:string){
 const result:Row[]=[];
 let choice=false;
 for(const row of sceneRows(index,scene)){
  if(row.verb==='choice'){if(!choice)result.push(row);choice=true;}
  else if(dialogueVerbs.has(row.verb)||terminalVerbs.has(row.verb))result.push(row);
 }
 return result;
}
export const characters=(index:Row[])=>index.filter(row=>row.verb==='character');
export const replace=(row:Row,line:string):Patch=>({file:row.file,index:row.index,remove:1,lines:[line]});
export const remove=(row:Row):Patch=>({file:row.file,index:row.index,remove:1,lines:[]});
export const before=(row:Row,lines:string[]):Patch=>({file:row.file,index:row.index,remove:0,lines});
export const after=(row:Row,lines:string[]):Patch=>({file:row.file,index:row.index+1,remove:0,lines});
export function patchProject(project:StudioProject,patches:Patch[]):StudioProject{
 const files=project.files.map(f=>({...f}));
 for(const [file,f] of files.entries()){
  const lines=f.source.split('\n'),edits=patches.filter(p=>p.file===file).sort((a,b)=>b.index-a.index);
  let end=lines.length;
  for(const edit of edits){
   if(edit.index<0||edit.index+edit.remove>end)throw Error('Overlapping or stale source edit.');
   lines.splice(edit.index,edit.remove,...edit.lines);end=edit.index;
  }
  f.source=lines.join('\n');
 }
 return {...project,files};
}
export function addScene(project:StudioProject,id:string,bg:string):StudioProject{
 idField(id,'Scene ID');idField(bg,'Background ID');
 const file=project.files.length-1,text=project.files[file].source;
 return {...project,files:project.files.map((f,i)=>i===file?{...f,source:text+(text.endsWith('\n')?'':'\n')+'\nscene '+id+'|'+bg+'\nend\n'}:f)};
}
export function addDialogue(project:StudioProject,at:Row,verb:string,speaker:string,text:string):StudioProject{
 if(!dialogueVerbs.has(verb))throw Error('Unknown dialogue style.');
 return patchProject(project,[before(at,[verb+' '+field(speaker,'Speaker',80)+'|'+field(text,'Dialogue')])]);
}
export function renameScene(project:StudioProject,index:Row[],oldId:string,newId:string){
 idField(newId,'New scene ID');if(oldId==='start'&&newId!==oldId)throw Error('The start scene cannot be renamed.');
 const header=headerRow(index,oldId),patches:Patch[]=[replace(header,'scene '+newId+'|'+header.fields[1])];
 for(const row of index){
  if(row.global)continue;
  if((row.verb==='go'||row.verb==='call')&&row.rest.trim()===oldId)patches.push(replace(row,row.verb+' '+newId));
  const target=row.verb==='choice'?1:row.verb==='when'?2:row.verb==='when-num'?3:-1;
  if(target>=0&&row.fields[target]===oldId){const fields=[...row.fields];fields[target]=newId;patches.push(replace(row,row.verb+' '+fields.join('|')));}
 }
 const next=patchProject(project,patches);
 if(next.gallery)next.gallery=next.gallery.map(entry=>entry.scene===oldId?{...entry,scene:newId}:entry);
 return next;
}
export function deleteScene(project:StudioProject,index:Row[],graph:Graph,id:string){
 if(id==='start')throw Error('The start scene cannot be deleted.');
 if(graph.scenes.some(s=>s.id!==id&&s.edges.some(e=>e.target===id))||project.gallery?.some(e=>e.scene===id))throw Error('Remove incoming routes or gallery references before deleting this scene.');
 const owned=sceneRows(index,id).filter(row=>row.raw.trim()&&!row.raw.trim().startsWith('#')||row.verb==='script-body');
 return patchProject(project,[remove(headerRow(index,id)),...owned.map(remove)]);
}
export function setTerminal(project:StudioProject,index:Row[],scene:string,verb:string,target:string){
 if(!['end','return','go'].includes(verb))throw Error('Select a valid scene exit.');
 const terminals=sceneRows(index,scene).filter(r=>terminalVerbs.has(r.verb));
 const first=terminals[0];if(!first)throw Error('Scene exit not found.');
 const line=verb==='go'?'go '+idField(target,'Destination'):verb;
 return patchProject(project,[replace(first,line),...terminals.slice(1).map(remove)]);
}
export function addChoice(project:StudioProject,index:Row[],scene:string,label:string,target:string){
 const line='choice '+field(label,'Choice label',256)+'|'+idField(target,'Destination');
 const current=choices(index,scene);
 if(current.length)return patchProject(project,[after(current[current.length-1],[line])]);
 const exit=sceneRows(index,scene).find(r=>terminalVerbs.has(r.verb));
 if(!exit)throw Error('Scene exit not found.');
 return patchProject(project,[replace(exit,line)]);
}
export function sceneSprites(index:Row[],scene:string,beat:Row):Sprite[]{
 const visible=new Map<string,Sprite>();
 for(const row of sceneRows(index,scene)){
  if(row.line>=beat.line)break;
  if(row.verb==='show'){
   const [id,pose,slot]=row.fields;
   if(slot!=='left'&&slot!=='center'&&slot!=='right')continue;
   for(const [old,sprite] of visible)if(sprite.id===id)visible.delete(old);
   visible.set(slot,{id,pose,slot,x:0,y:0,scale:100,opacity:100});
  }else if(row.verb==='hide'){
   for(const [slot,sprite] of visible)if(sprite.id===row.rest.trim())visible.delete(slot);
  }else if(row.verb==='transform'){
   const [id,...values]=row.fields;
   for(const sprite of visible.values())if(sprite.id===id){
    const [x,y,scale,opacity]=values.map(Number);Object.assign(sprite,{x,y,scale,opacity});
   }
  }
 }
 return [...visible.values()];
}
export function placeSprite(project:StudioProject,beat:Row,sprite:Sprite){
 for(const v of [sprite.id,sprite.pose])idField(v,'Sprite identifier');
 if(!['left','center','right'].includes(sprite.slot))throw Error('Choose a valid position.');
 for(const [v,min,max] of [[sprite.x,-100,100],[sprite.y,-100,100],[sprite.scale,25,200],[sprite.opacity,0,100]])if(!Number.isInteger(v)||v<min||v>max)throw Error('Sprite transform outside allowed bounds.');
 return patchProject(project,[before(beat,['show '+sprite.id+'|'+sprite.pose+'|'+sprite.slot,'transform '+sprite.id+'|'+sprite.x+'|'+sprite.y+'|'+sprite.scale+'|'+sprite.opacity])]);
}
export type Cue={row:Row;beat:number;channel:string;asset:string;stop:boolean};
export function audioCues(index:Row[],scene:string,interactions:Row[]):Cue[]{
 return sceneRows(index,scene).filter(r=>r.verb==='play'||r.verb==='stop').map(row=>({
  row,beat:interactions.findIndex(b=>b.line>row.line),channel:row.verb==='stop'?row.rest.trim():row.fields[0],asset:row.verb==='stop'?'':row.fields[1],stop:row.verb==='stop'
 }));
}
export async function openStudioDb():Promise<IDBDatabase>{
 return new Promise((resolve,reject)=>{const request=indexedDB.open('storyloom-studio-v1',1);request.onupgradeneeded=()=>request.result.createObjectStore('drafts');request.onerror=()=>reject(Error('Studio local storage unavailable.'));request.onsuccess=()=>resolve(request.result);request.onblocked=()=>reject(Error('Close another Studio tab and try again.'));});
}
export async function loadDraft(base:string):Promise<unknown>{
 const db=await openStudioDb();
 try{return await new Promise((resolve,reject)=>{const tx=db.transaction('drafts','readonly'),request=tx.objectStore('drafts').get(base);tx.oncomplete=()=>resolve(request.result);tx.onerror=()=>reject(Error('Could not read Studio draft.'));tx.onabort=()=>reject(Error('Could not read Studio draft.'));});}finally{db.close();}
}
export async function storeDraft(base:string,project:StudioProject,backup?:StudioProject):Promise<void>{
 const db=await openStudioDb();
 try{await new Promise<void>((resolve,reject)=>{const tx=db.transaction('drafts','readwrite');const store=tx.objectStore('drafts');if(backup)store.put(backup,base+'|previous');store.put(project,base);tx.oncomplete=()=>resolve();tx.onerror=()=>reject(Error('Could not save Studio draft. Export your current project before continuing.'));tx.onabort=()=>reject(Error('Could not save Studio draft.'));});}finally{db.close();}
}
