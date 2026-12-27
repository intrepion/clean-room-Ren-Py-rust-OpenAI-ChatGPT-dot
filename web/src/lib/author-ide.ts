import {assetKey,setImage,type Asset} from "./assets";
import {sha256} from "./media";
import {sourceLocation} from "./authoring";

type File = {name:string;source:string};
type Snapshot = {files:File[];assets:Asset[]};
type Runtime = {memory:WebAssembly.Memory;input_buffer:(length:number)=>number;execute:(op:number,arg:number)=>number;output_ptr:()=>number;output_len:()=>number};
type Location = {name:string;line:number};
type Sprite = {slot:string;id:string;pose:string;transform:number[]};
type View = {kind:string;background:string;rollback:boolean;details:string[]};
type Host = {
 snapshot:()=>Snapshot;
 jump:(file:string,line:number)=>void;
 patch:(location:Location,lines:string[],replace:boolean)=>void;
 manage:(asset:Asset)=>void;
 diagnose:(e:unknown,files:File[])=>string;
};
export type Call = (op:number,arg?:number,input?:string)=>string;
const MAX_INPUT=512*1024+32*1024+22;
const slots=['left','center','right'];
const MAX_ROUTE_DEPTH=128,MAX_ROUTE_TRANSITIONS=512,MAX_ROUTE_PENDING=64;
const idPattern=/^[A-Za-z0-9_-]{1,64}$/;
const get=(id:string)=>document.getElementById(id)!;
const btn=(id:string)=>get(id) as HTMLButtonElement;
const select=(id:string)=>get(id) as HTMLSelectElement;
const input=(id:string)=>get(id) as HTMLInputElement;
const source=(snapshot:Snapshot)=>snapshot.files.map(f=>f.source).join('\n');
const clone=(snapshot:Snapshot):Snapshot=>({files:snapshot.files.map(f=>({...f})),assets:snapshot.assets.map(a=>({...a}))});
function same(a:Snapshot,b:Snapshot){
 return a.files.length===b.files.length&&a.files.every((f,i)=>f.name===b.files[i].name&&f.source===b.files[i].source)
 &&a.assets.length===b.assets.length&&a.assets.every((asset,i)=>assetKey(asset)===assetKey(b.assets[i])&&asset.data===b.assets[i].data);
}
const delay=()=>new Promise<void>(resolve=>setTimeout(resolve,0));
function parseView(output:string):View {
 const [kind,background,rollback,...details]=output.split('\n');
 return {kind,background,rollback:rollback==='1',details};
}
function position(call:Call){
 const [scene,header,line]=call(26).split('\t');
 return {scene,header:Number(header),line:Number(line)};
}
function button(text:string,click:()=>void){const node=document.createElement('button');node.type='button';node.textContent=text;node.addEventListener('click',click);return node;}
function integer(id:string,minimum:number,maximum:number){
 const field=input(id),value=field.valueAsNumber;
 if(!Number.isInteger(value)||value<minimum||value>maximum)throw Error('Enter a whole number from '+minimum+' to '+maximum+'.');
 return value;
}
function options(node:HTMLSelectElement,values:{value:string;label:string}[],fallback:string){
 const old=node.value;
 node.replaceChildren(...values.map(item=>new Option(item.label,item.value)));
 if(values.some(v=>v.value===old))node.value=old;else node.value=fallback;
}
export class RuntimeFactory {
 private modules=new Map<boolean,Promise<WebAssembly.Module>>();
 async create(story:string):Promise<Call>{
  const scripted=/^[^\S\r\n]*(?:script(?: |$)|script-begin[^\S\r\n]*$)/m.test(story);
  let module=this.modules.get(scripted);
  if(!module){
   module=this.load(scripted);
   this.modules.set(scripted,module);
   module.catch(()=>this.modules.delete(scripted));
  }
  const runtime=(await WebAssembly.instantiate(await module,{})).exports as unknown as Runtime;
  const encoder=new TextEncoder(),decoder=new TextDecoder();
  return (op,arg=0,input)=>{
   if(input!==undefined){
    const bytes=encoder.encode(input);
    if(bytes.length>MAX_INPUT)throw Error('Preview input exceeds size limit.');
    const ptr=runtime.input_buffer(bytes.length);
    if(!ptr&&bytes.length)throw Error('Preview input allocation failed.');
    new Uint8Array(runtime.memory.buffer,ptr,bytes.length).set(bytes);
   }
   const result=runtime.execute(op,arg);
   const output=decoder.decode(new Uint8Array(runtime.memory.buffer,runtime.output_ptr(),runtime.output_len()));
   if(result)throw Error(output);
   return output;
  };
 }
 private async load(scripted:boolean){
  const base=document.body.dataset.base!;
  const url=new URL(base+'generated/'+(scripted?'runtime-script.wasm':'runtime.wasm'),location.origin).href;
  let cache:Cache|undefined,response:Response|undefined;
  const hash=document.body.dataset.scriptRuntimeHash!;
  if(scripted){try{cache=await caches.open('storyloom-script-'+base+'-'+hash);response=await cache.match(url);}catch{}}
  if(!response){response=await fetch(url);if(!response.ok)throw Error('Draft runtime unavailable; connect once to load it.');}
  const bytes=await response.arrayBuffer();
  if(bytes.byteLength>16*1024*1024||(scripted&&await sha256(bytes)!==hash))throw Error('Draft runtime integrity check failed.');
  if(cache){try{await cache.put(url,new Response(bytes,{headers:{'Content-Type':'application/wasm'}}));}catch{}}
  return WebAssembly.compile(bytes);
 }
}
type RouteResult={complete:number;failed:number;limited:number;steps:number;cancelled:boolean;outcomes:string[]};
export async function testRoutes(call:Call,story:string,cancel:()=>boolean):Promise<RouteResult>{
 const result:RouteResult={complete:0,failed:0,limited:0,steps:0,cancelled:false,outcomes:[]};
 // Saved tokens belong only to this disposable engine. At most 64 pending
 // alternatives, each bounded by 128 actions; never retain full engine clones.
 const pending:{save:string;choice:number;path:string;depth:number}[]=[];
 const record=(line:string)=>{if(result.outcomes.length<64)result.outcomes.push(line);};
 let view:View;
 try{view=parseView(call(0,0,story));}catch(e){result.failed++;record('Start: '+String(e));return result;}
 let path='start',depth=0,finished=false;
 while(true){
  if(cancel()){result.cancelled=true;break;}
  if(result.steps>=MAX_ROUTE_TRANSITIONS){result.limited+=pending.length+(finished?0:1);break;}
  if(finished){
   const branch=pending.pop();if(!branch)break;
   path=branch.path;depth=branch.depth;
   try{call(5,0,branch.save);view=parseView(call(2,branch.choice));result.steps++;finished=false;}
   catch(e){result.steps++;result.failed++;record(path+': '+String(e));continue;}
  }
  if(result.steps>=MAX_ROUTE_TRANSITIONS&&view.kind!=='end'){result.limited+=pending.length+1;break;}
  if(view.kind==='end'){
   result.complete++;record(path+' → '+position(call).scene+' (ending)');finished=true;
  }else if(depth>=MAX_ROUTE_DEPTH){
   result.limited++;record(path+' (depth limit)');finished=true;
  }else if(view.kind==='choices'){
   const save=call(4);
   for(let i=view.details.length-1;i>0;i--){
    if(pending.length>=MAX_ROUTE_PENDING){result.limited++;continue;}
    pending.push({save,choice:i,path:path+'/'+(i+1),depth:depth+1});
   }
   path+='/1';depth++;result.steps++;
   try{view=parseView(call(2,0));}catch(e){result.failed++;record(path+': '+String(e));finished=true;}
  }else if(view.kind==='dialogue'){
   depth++;result.steps++;
   try{view=parseView(call(1));}catch(e){result.failed++;record(path+': '+String(e));finished=true;}
  }else{result.limited++;record(path+' (unsupported interaction)');finished=true;}
  // Give the page a chance to paint and let the author cancel.
  await delay();
 }
 return result;
}
export class AuthorIde {
 private factory=new RuntimeFactory();
 private call:Call|null=null;
 private loaded:Snapshot|null=null;
 private requested:Snapshot|null=null;
 private generation=0;
 private timer=0;
 private running=false;
 private pause=false;
 private routeRunning=false;
 private cancelRoutes=false;
 private breakpoints=new Map<string,Location>();
 private refs:string[][]=[];
 private sprites:Sprite[]=[];
 private view:View|null=null;
 constructor(private host:Host){
  btn('ide-start').addEventListener('click',()=>void this.reload());
  btn('ide-close').addEventListener('click',()=>this.close());
  input('ide-hot-reload').addEventListener('change',()=>this.draftChanged());
  btn('ide-step').addEventListener('click',()=>this.act(1));
  btn('ide-back').addEventListener('click',()=>this.act(3));
  btn('ide-continue').addEventListener('click',()=>void this.continueRun());
  btn('ide-pause').addEventListener('click',()=>{this.pause=true;});
  btn('ide-source').addEventListener('click',()=>{if(this.call&&this.loaded){const loc=sourceLocation(this.loaded.files,position(this.call).line);if(loc&&this.fresh())this.host.jump(loc.name,loc.line);}});
  btn('ide-breakpoint').addEventListener('click',()=>{if(this.call&&this.loaded){const loc=sourceLocation(this.loaded.files,position(this.call).line);if(loc)this.toggleBreakpoint(loc);}});
  btn('ide-add-breakpoint').addEventListener('click',()=>this.safely(()=>this.toggleBreakpoint({name:select('ide-breakpoint-file').value,line:integer('ide-breakpoint-line',1,512*1024)})));
  select('ide-slot').addEventListener('change',()=>this.selectSlot(select('ide-slot').value));
  btn('ide-apply-background').addEventListener('click',()=>this.safely(()=>this.editBackground()));
  btn('ide-apply-sprite').addEventListener('click',()=>this.safely(()=>this.editSprite()));
  btn('ide-hide-sprite').addEventListener('click',()=>this.safely(()=>this.hideSprite()));
  input('ide-asset-search').addEventListener('input',()=>this.renderInventory());
  btn('ide-test-routes').addEventListener('click',()=>void this.runRoutes());
  btn('ide-cancel-routes').addEventListener('click',()=>{this.cancelRoutes=true;});
 }
 ready(){btn('ide-start').disabled=false;btn('ide-test-routes').disabled=false;input('ide-hot-reload').disabled=false;get('ide-status').textContent='Ready to preview the draft.';}
 private fresh(){return !!this.loaded&&same(this.loaded,this.host.snapshot());}
 private status(text:string){get('ide-status').textContent=text;}
 private safely(work:()=>void){try{work();}catch(e){this.status(String(e));}}
 draftChanged(){
  if(!this.loaded&&!this.requested)return;
  if(!this.fresh()){
   this.pause=true;this.updateControls();
   this.status('Draft edited. Preview still shows its previous revision.');
   if(input('ide-hot-reload').checked&&!this.running){
    clearTimeout(this.timer);this.timer=window.setTimeout(()=>void this.reload(),400);
   }
  }
 }
 private close(){
  this.generation++;clearTimeout(this.timer);this.pause=true;this.call=null;this.loaded=null;this.requested=null;this.view=null;this.breakpoints.clear();
  get('ide-preview').hidden=true;btn('ide-close').disabled=true;btn('ide-start').disabled=false;
  this.status('Preview closed. Playing story and saves unchanged.');
 }
 private async reload(replay?:{actions:string;scene:string;view:string}){
  clearTimeout(this.timer);this.pause=true;
  const generation=++this.generation,snapshot=clone(this.host.snapshot());this.requested=snapshot;
  btn('ide-start').disabled=true;btn('ide-close').disabled=false;this.updateControls();this.status('Preparing an isolated preview…');
  try{
   const call=await this.factory.create(source(snapshot));
   const story=source(snapshot);
   let first=call(0,0,story),restored=false;
   const refs=call(27,0,story).split('\n').filter(Boolean).map(row=>row.split('\t'));
   if(replay&&replay.actions.length<=MAX_ROUTE_DEPTH){
    try{
     for(const char of replay.actions)call(char==='a'?1:2,char==='a'?0:char.charCodeAt(0)-65);
     const current=call(7);
     if(position(call).scene===replay.scene&&JSON.stringify(parseView(current).details)===JSON.stringify(parseView(replay.view).details)&&parseView(current).kind===parseView(replay.view).kind){first=current;restored=true;}
     else first=call(6);
    }catch{first=call(6);}
   }
   if(generation!==this.generation)return;
   if(!same(snapshot,this.host.snapshot())){this.status('Draft changed during reload. Start preview again.');return;}
   if(!this.loaded||source(this.loaded)!==story)this.breakpoints.clear();
   this.loaded=snapshot;this.call=call;this.refs=refs;this.view=parseView(first);
   this.render();
   get('ide-preview').hidden=false;
   this.status(restored?'Stage updated at the same preview interaction. Playing story unchanged.':'Preview ready from the beginning. Playing story and saves unchanged.');
  }catch(e){if(generation===this.generation)this.status('Preview not replaced: '+this.host.diagnose(e,snapshot.files));}
  finally{if(generation===this.generation){this.requested=null;btn('ide-start').disabled=false;this.updateControls();}}
 }
 private act(op:number,arg=0){
  if(this.running||this.requested||!this.call||!this.fresh())return;
  this.safely(()=>{this.view=parseView(this.call!(op,arg));this.render();this.status('Preview stepped.');});
 }
 private async continueRun(){
  if(this.running||this.requested||!this.call||!this.fresh())return;
  this.running=true;this.pause=false;this.updateControls();
  const call=this.call;
  try{
   let steps=0;
   while(this.call===call&&!this.pause&&this.fresh()&&this.view?.kind==='dialogue'&&steps<128){
    this.view=parseView(call(1));steps++;
    const pos=sourceLocation(this.loaded!.files,position(call).line);
    if(pos&&this.breakpoints.has(pos.name+':'+pos.line)){this.status('Paused at breakpoint.');break;}
    if(this.view.kind!=='dialogue'){this.status('Paused at '+this.view.kind+'.');break;}
    this.status(steps===128?'Paused at the 128-step limit.':'Continuing…');
    if(steps%8===0)await delay();
   }
   if(this.call===call){if(this.pause)this.status('Preview paused.');this.render();}
  }catch(e){if(this.call===call){this.status(String(e));this.render();}}
  finally{this.running=false;this.updateControls();if(input('ide-hot-reload').checked)this.draftChanged();}
 }
 private toggleBreakpoint(loc:Location){
  if(!this.fresh()||!this.loaded)throw Error('Reload the draft preview first.');
  const file=this.loaded.files.find(f=>f.name===loc.name);
  if(!file||loc.line<1||loc.line>file.source.split('\n').length)throw Error('Breakpoint is outside the source file.');
  const key=loc.name+':'+loc.line;
  if(this.breakpoints.has(key))this.breakpoints.delete(key);else this.breakpoints.set(key,loc);
  this.renderBreakpoints();
  this.status('Breakpoints pause on settled dialogue, choice, and ending lines.');
 }
 private renderBreakpoints(){
  get('ide-breakpoints').replaceChildren(...[...this.breakpoints].map(([key,loc])=>{
   const li=document.createElement('li');li.append(document.createTextNode(key+' '),button('Remove',()=>this.toggleBreakpoint(loc)));return li;
  }));
 }
 private render(){
  if(!this.call||!this.loaded||!this.view)return;
  const pos=position(this.call),loc=sourceLocation(this.loaded.files,pos.line);
  get('ide-location').textContent=pos.scene+' · '+(loc?loc.name+':'+loc.line:'unknown source');
  get('ide-speaker').textContent=this.view.kind==='dialogue'?this.view.details[0]:this.view.kind==='choices'?'Choose a route':'Ending';
  get('ide-line').textContent=this.view.kind==='dialogue'?this.view.details.slice(1).join('\n'):this.view.kind==='choices'?'Select a choice to keep debugging.':'The preview has finished.';
  get('ide-choices').replaceChildren(...(this.view.kind==='choices'?this.view.details.map((label,i)=>button(label,()=>this.act(2,i))):[]));
  const transforms=new Map(this.call(14).split('\n').slice(1).map(row=>{const [slot,...values]=row.split('|');return [slot,values.map(Number)];}));
  this.sprites=this.call(11).split('\n').slice(1).map(row=>{const [slot,id,pose]=row.split('|');return {slot,id,pose,transform:transforms.get(slot)??[0,0,100,100]};});
  this.renderStage();
  const variables=this.call(10).split('\n').filter(row=>row.startsWith('V\t')).flatMap(row=>{
   const [,key,...value]=row.split('\t'),term=document.createElement('dt'),definition=document.createElement('dd');term.textContent=key;definition.textContent=value.join('\t');return [term,definition];
  });
  get('ide-variables').replaceChildren(...variables);
  options(select('ide-breakpoint-file'),this.loaded.files.map(f=>({value:f.name,label:f.name})),loc?.name||this.loaded.files[0].name);
  this.renderBreakpoints();this.renderInventory();this.updateControls();
 }
 private renderStage(){
  const assets=this.loaded!.assets,bg=this.view!.background;
  setImage(get('ide-background-image') as HTMLImageElement,assets.find(a=>a.kind==='background'&&a.id===bg));
  get('ide-background-name').textContent='Background: '+bg;
  const backgrounds=[...new Set([bg,...assets.filter(a=>a.kind==='background').map(a=>a.id)])].map(id=>({value:id,label:id}));
  options(select('ide-background'),backgrounds,bg);
  const spriteOptions=assets.filter(a=>a.kind==='sprite').map(a=>({value:assetKey(a),label:a.id+' / '+a.pose}));
  options(select('ide-sprite'),spriteOptions,spriteOptions[0]?.value||'');
  get('ide-slots').replaceChildren(...slots.map(slot=>{
   const sprite=this.sprites.find(s=>s.slot===slot),node=button('',()=>this.selectSlot(slot));node.dataset.slot=slot;node.setAttribute('aria-pressed',String(select('ide-slot').value===slot));
   if(sprite){const img=document.createElement('img');img.alt='';setImage(img,assets.find(a=>a.kind==='sprite'&&a.id===sprite.id&&a.pose===sprite.pose));const [x,y,scale,opacity]=sprite.transform;
    img.style.transform='translate('+x+'%,'+y+'%) scale('+scale/100+')';img.style.opacity=String(opacity/100);node.append(img);}
   const name=document.createElement('span');name.textContent=slot+(sprite?' · '+sprite.id+' / '+sprite.pose:' · empty');node.append(name);return node;
  }));
 }
 private selectSlot(slot:string){
  select('ide-slot').value=slot;
  const present=this.sprites.find(s=>s.slot===slot);
  if(present){const key='sprite|'+present.id+'|'+present.pose;if([...select('ide-sprite').options].some(o=>o.value===key))select('ide-sprite').value=key;['ide-x','ide-y','ide-scale','ide-opacity'].forEach((id,i)=>input(id).value=String(present.transform[i]));}
  for(const node of get('ide-slots').querySelectorAll('button'))node.setAttribute('aria-pressed',String(node.dataset.slot===slot));
  this.updateControls();
 }
 private renderInventory(){
  if(!this.loaded)return;
  const mapped=new Map(this.loaded.assets.map(a=>[assetKey(a),a]));
  const refs=new Set(this.refs.map(([kind,id,pose])=>kind+'|'+id+'|'+(pose||'')));
  const all=[...new Set([...mapped.keys(),...refs])].sort();
  const missing=all.filter(k=>!mapped.has(k)).length,unused=all.filter(k=>!refs.has(k)).length;
  get('ide-asset-summary').textContent=mapped.size+' mappings · '+missing+' references without a mapping · '+unused+' mappings without script references';
  const query=input('ide-asset-search').value.toLowerCase().trim();
  get('ide-assets').replaceChildren(...all.map(key=>{
   const asset=mapped.get(key),message=key.replaceAll('|',' / ')+' · '+(asset?(refs.has(key)?'mapped':'no script reference'):'no mapping');
   if(!message.toLowerCase().includes(query))return null;
   const li=document.createElement('li');li.textContent=message;
   if(asset)li.append(' ',button('Manage',()=>this.host.manage(asset)));return li;
  }).filter((item):item is HTMLLIElement=>item!==null).slice(0,256));
 }
 private updateControls(){
  const available=!!this.call&&this.fresh()&&!this.requested&&!this.running;
  btn('ide-step').disabled=!available||this.view?.kind!=='dialogue';
  btn('ide-back').disabled=!available||!this.view?.rollback;
  btn('ide-continue').disabled=!available||this.view?.kind!=='dialogue';
  btn('ide-pause').disabled=!this.running;
  for(const id of ['ide-source','ide-breakpoint','ide-add-breakpoint','ide-apply-background'])btn(id).disabled=!available;
  btn('ide-apply-sprite').disabled=!available||!select('ide-sprite').options.length;
  btn('ide-hide-sprite').disabled=!available||!this.sprites.some(s=>s.slot===select('ide-slot').value);
  for(const node of get('ide-choices').querySelectorAll('button'))node.disabled=!available;
 }
 private patch(line:number,lines:string[],replace:boolean){
  if(this.requested||!this.call||!this.loaded||!this.fresh())throw Error('The draft changed. Reload the preview first.');
  const loc=sourceLocation(this.loaded.files,line);if(!loc)throw Error('Source location unavailable.');
  // A stage edit may rerun the preview's own accepted actions; this is never
  // a migration or restore of the actual player journal across revisions.
  const replay={actions:this.call(4).slice(21),scene:position(this.call).scene,view:this.call(7)};
  this.host.patch(loc,lines,replace);void this.reload(replay);
 }
 private editBackground(){
  const bg=select('ide-background').value;
  if(!idPattern.test(bg)||!this.call)throw Error('Select a valid background identifier.');
  const pos=position(this.call);
  this.patch(pos.header,['scene '+pos.scene+'|'+bg],true);
 }
 private editSprite(){
  const [,id,pose]=select('ide-sprite').value.split('|'),slot=select('ide-slot').value;
  if(!this.call||!idPattern.test(id||'')||!idPattern.test(pose||'')||!slots.includes(slot))throw Error('Select a valid sprite and position.');
  const values=[integer('ide-x',-100,100),integer('ide-y',-100,100),integer('ide-scale',25,200),integer('ide-opacity',0,100)];
  this.patch(position(this.call).line,['show '+id+'|'+pose+'|'+slot,'transform '+id+'|'+values.join('|')],false);
 }
 private hideSprite(){
  const sprite=this.sprites.find(s=>s.slot===select('ide-slot').value);
  if(!this.call||!sprite)throw Error('No sprite in the selected slot.');
  this.patch(position(this.call).line,['hide '+sprite.id],false);
 }
 private async runRoutes(){
  if(this.routeRunning)return;
  this.routeRunning=true;this.cancelRoutes=false;btn('ide-test-routes').disabled=true;btn('ide-cancel-routes').disabled=false;
  const snapshot=clone(this.host.snapshot()),story=source(snapshot),status=get('ide-route-status');
  get('ide-route-results').replaceChildren();status.textContent='Testing routes in an isolated runtime…';
  try{
   const call=await this.factory.create(story),result=await testRoutes(call,story,()=>this.cancelRoutes);
   const verdict=result.cancelled?'Cancelled':result.limited?'Incomplete (budget reached)':result.failed?'Failed':'Passed';
   status.textContent=verdict+' · '+result.complete+' endings · '+result.failed+' failures · '+result.limited+' limited · '+result.steps+' transitions'+(same(snapshot,this.host.snapshot())?'':' · tested earlier draft');
   get('ide-route-results').replaceChildren(...result.outcomes.map(outcome=>{const li=document.createElement('li');li.textContent=outcome;return li;}));
  }catch(e){status.textContent='Route test could not run: '+this.host.diagnose(e,snapshot.files);}
  finally{this.routeRunning=false;btn('ide-test-routes').disabled=false;btn('ide-cancel-routes').disabled=true;}
 }
}
