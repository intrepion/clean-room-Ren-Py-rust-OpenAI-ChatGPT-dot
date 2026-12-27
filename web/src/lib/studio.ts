import {RuntimeFactory} from './author-ide';
import {assetKey,assetUrl,encodeBytes,readAssets,verifyAssets,setImage,type Asset} from './assets';
import {parseAuthoringWire,sourceLocation} from './authoring';
import {StudioPreview,drawSprites,el,btn,input,select,makeButton} from './studio-preview';
import {
 blankProject,readStudioProject,combined,field,idField,identifier,rows,sceneRows,headerRow,choices,dialogues,beats,characters,
 replace,remove,before,patchProject,addScene,addDialogue,renameScene,deleteScene,setTerminal,addChoice,sceneSprites,placeSprite,audioCues,
 loadDraft,storeDraft,PROJECT_LIMIT,type StudioProject,type Row,type Graph,type Scene,type Sprite
} from './studio-model';
const textArea=(id:string)=>el(id) as HTMLTextAreaElement;
const base=document.body.dataset.base!;
const svgNS='http://www.w3.org/2000/svg';
function make(tag:string,text?:string){const node=document.createElement(tag);if(text!==undefined)node.textContent=text;return node;}
function setOptions(id:string,values:{value:string;label:string}[],fallback?:string){
 const node=select(id),previous=node.value;
 node.replaceChildren(...values.map(v=>new Option(v.label,v.value)));
 if(values.some(v=>v.value===previous))node.value=previous;
 else if(fallback!==undefined)node.value=fallback;
}
function integer(id:string,min:number,max:number){const n=input(id).valueAsNumber;if(!Number.isInteger(n)||n<min||n>max)throw Error('Enter a whole number from '+min+' to '+max+'.');return n;}
function diagnose(e:unknown,project:StudioProject){
 const message=e instanceof Error?e.message:String(e),match=/^line (\d+): (.*)$/s.exec(message);
 if(!match)return message;
 const location=sourceLocation(project.files,Number(match[1]));
 return location?location.name+':'+location.line+': '+match[2]:message;
}
function download(project:StudioProject){
 const url=URL.createObjectURL(new Blob([JSON.stringify(project,null,2)+'\n'],{type:'application/json'})),link=document.createElement('a');
 link.href=url;link.download='storyloom-project.json';document.body.append(link);link.click();link.remove();setTimeout(()=>URL.revokeObjectURL(url),1000);
}
// A visual directed graph. Layout layers follow shortest paths from start.
// Unreachable nodes live in their own column; cycles/back edges are drawn too.
function graphLayout(graph:Graph,selected:string,query:string){
 const scenesById=new Map(graph.scenes.map(s=>[s.id,s])),depth=new Map([['start',0]]),queue=['start'];
 for(let i=0;i<queue.length;i++){const current=queue[i];for(const edge of scenesById.get(current)?.edges??[]){if(!depth.has(edge.target)){depth.set(edge.target,depth.get(current)!+1);queue.push(edge.target);}}}
 const matching=graph.scenes.filter(s=>s.id.toLowerCase().includes(query)||s.background.toLowerCase().includes(query));
 const displayed=matching.slice(0,96);
 const current=matching.find(s=>s.id===selected);if(current&&!displayed.includes(current))displayed[displayed.length-1]=current;
 let maxDepth=0;for(const scene of displayed){const d=depth.get(scene.id);if(d!==undefined)maxDepth=Math.max(maxDepth,Math.min(d,8));}
 const counts=new Map<number,number>(),positions=new Map<string,{x:number;y:number}>();
 let width=300,height=180;
 for(const scene of displayed){
  const d=depth.get(scene.id),column=d===undefined?maxDepth+1:Math.min(d,8),r=counts.get(column)??0;counts.set(column,r+1);
  const x=18+column*206,y=16+r*94;positions.set(scene.id,{x,y});width=Math.max(width,x+172);height=Math.max(height,y+92);
 }
 return {displayed,positions,width,height,total:matching.length};
}
export class Studio{
 private project=blankProject();private previous:StudioProject|null=null;
 private graph:Graph={scenes:[],locales:[],texts:[]};private index:Row[]=[];
 private selected='start';private selectedBeat=0;private editingDialogue:number|null=null;
 private busy=false;private ready=false;
 private factory=new RuntimeFactory();
 private preview=new StudioPreview(this.factory,()=>this.project,id=>this.selectScene(id),diagnose);
 private dragAsset:string|null=null;
 constructor(){
  const on=(id:string,action:()=>void)=>btn(id).addEventListener('click',()=>{if(this.ready)action();});
  on('studio-save-title',()=>void this.mutate(p=>({...p,title:field(input('studio-title').value,'Project title',120)}),'Project title saved.'));
  on('studio-new',()=>{if(confirm('Replace the current Studio draft with a blank project? The current draft becomes the recoverable previous draft.'))void this.mutate(()=>blankProject(),'Blank project created.',{backup:true,scene:'start'});});
  input('studio-import').addEventListener('change',()=>{const file=input('studio-import').files?.[0];input('studio-import').value='';if(file&&this.ready)void this.importFile(file);});
  on('studio-export',()=>this.safely(()=>{download(readStudioProject(this.project));this.status('Portable project exported.');}));
  on('studio-restore',()=>{if(this.previous)void this.mutate(()=>this.previous!,'Previous Studio draft restored.',{backup:true,scene:'start',verify:true});});
  on('studio-load-sample',()=>void this.loadSample());
  on('studio-add-scene',()=>this.safely(()=>{
   const id=idField(input('studio-new-scene').value.trim(),'Scene ID'),bg=idField(input('studio-new-background').value.trim(),'Background ID');
   void this.mutate(p=>addScene(p,id,bg),'Scene added.',{scene:id});
  }));
  select('studio-scene-select').addEventListener('change',()=>this.selectScene(select('studio-scene-select').value));
  input('studio-graph-search').addEventListener('input',()=>this.renderGraph());
  on('studio-rename-scene',()=>this.safely(()=>{
   const id=idField(input('studio-scene-name').value.trim(),'Scene ID');
   void this.mutate(p=>renameScene(p,this.index,this.selected,id),'Scene renamed and routes updated.',{scene:id});
  }));
  on('studio-delete-scene',()=>{const id=this.selected;if(confirm('Delete scene '+id+' and its own commands? Incoming routes must be removed first.'))void this.mutate(p=>deleteScene(p,this.index,this.graph,id),'Scene deleted.',{scene:'start'});});
  on('studio-save-character',()=>void this.mutate(p=>{
   const id=idField(input('studio-character-id').value.trim(),'Character ID'),name=field(input('studio-character-name').value,'Display name',80);
   const existing=characters(this.index).find(r=>r.fields[0]===id),line='character '+id+'|'+name;
   return patchProject(p,[existing?replace(existing,line):{file:0,index:0,remove:0,lines:[line]}]);
  },'Character saved.'));
  select('studio-beat').addEventListener('change',()=>{this.selectedBeat=Number(select('studio-beat').value);this.renderBeat();});
  select('studio-dialogue-style').addEventListener('change',()=>this.renderSpeakerHints());
  on('studio-add-dialogue',()=>void this.mutate(p=>addDialogue(p,this.beat(),select('studio-dialogue-style').value,input('studio-speaker').value,textArea('studio-dialogue-text').value),'Dialogue inserted.',{clearDialogue:true}));
  on('studio-apply-dialogue',()=>void this.mutate(p=>{
   const row=dialogues(this.index,this.selected).find(r=>r.line===this.editingDialogue);if(!row)throw Error('Select a dialogue line to edit.');
   return patchProject(p,[replace(row,select('studio-dialogue-style').value+' '+field(input('studio-speaker').value,'Speaker',80)+'|'+field(textArea('studio-dialogue-text').value,'Dialogue'))]);
  },'Dialogue updated.',{clearDialogue:true}));
  on('studio-add-choice',()=>void this.mutate(p=>addChoice(p,this.index,this.selected,input('studio-choice-label').value,select('studio-choice-target').value),'Choice branch added.',{clearChoice:true}));
  on('studio-set-exit',()=>{if(choices(this.index,this.selected).length&&!confirm('Replace every choice in this scene with the selected exit?'))return;void this.mutate(p=>setTerminal(p,this.index,this.selected,select('studio-exit-type').value,select('studio-exit-target').value),'Scene exit updated.');});
  on('studio-add-logic',()=>void this.mutate(p=>{
   const verb=select('studio-logic-verb').value;
   let command:string;
   if(verb==='call')command='call '+idField(select('studio-logic-target').value,'Destination');
   else{
    const key=idField(input('studio-logic-key').value.trim(),'Variable'),value=field(input('studio-logic-value').value,'Value',256);
    command=verb+' '+key+'|'+(verb==='when-num'?select('studio-logic-op').value+'|':'')+value+(['when','when-num'].includes(verb)?'|'+idField(select('studio-logic-target').value,'Destination'):'');
   }
   return patchProject(p,[before(this.beat(),[command])]);
  },'Story logic inserted.'));
  select('studio-asset-kind').addEventListener('change',()=>this.assetKindChanged());
  input('studio-asset-file').addEventListener('change',()=>{const file=input('studio-asset-file').files?.[0];input('studio-asset-file').value='';if(file&&this.ready)void this.importAsset(file);});
  input('studio-asset-search').addEventListener('input',()=>this.renderAssets());
  on('studio-set-background',()=>void this.mutate(p=>patchProject(p,[replace(headerRow(this.index,this.selected),'scene '+this.selected+'|'+idField(input('studio-background').value.trim(),'Background ID'))]),'Scene background updated.'));
  select('studio-position').addEventListener('change',()=>this.pickSlot(select('studio-position').value as Sprite['slot']));
  on('studio-place-sprite',()=>this.placeFromControls());
  on('studio-hide-sprite',()=>void this.mutate(p=>{
   const sprite=sceneSprites(this.index,this.selected,this.beat()).find(s=>s.slot===select('studio-position').value);
   if(!sprite)throw Error('No scene-local sprite in that position.');
   return patchProject(p,[before(this.beat(),['hide '+sprite.id])]);
  },'Sprite hidden at selected beat.'));
  const stage=el('studio-stage');
  stage.addEventListener('dragover',event=>{if(this.dragAsset){event.preventDefault();event.dataTransfer!.dropEffect='move';}});
  stage.addEventListener('drop',event=>{
   if(!this.dragAsset)return;event.preventDefault();
   const key=this.dragAsset;this.dragAsset=null;this.safely(()=>{
    const bounds=stage.getBoundingClientRect(),x=(event.clientX-bounds.left)/Math.max(1,bounds.width),slot=x<1/3?'left':x>2/3?'right':'center';
    select('studio-sprite').value=key;select('studio-position').value=slot;
    input('studio-x').value=String(Math.max(-100,Math.min(100,Math.round(100*x-(slot==='left'?21:slot==='right'?79:50)))));
    input('studio-y').value='0';input('studio-scale').value='100';input('studio-opacity').value='100';
    this.placeFromControls();
   });
  });
  on('studio-add-audio',()=>void this.mutate(p=>{
   const asset=idField(select('studio-audio-asset').value,'Audio asset'),channel=select('studio-audio-channel').value;
   if(!p.assets.some(a=>a.kind==='audio'&&a.id===asset))throw Error('Import an audio asset first.');
   return patchProject(p,[before(this.beat(),['play '+channel+'|'+asset])]);
  },'Audio cue added.'));
  on('studio-stop-audio',()=>void this.mutate(p=>patchProject(p,[before(this.beat(),['stop '+select('studio-audio-channel').value])]),'Stop cue added.'));
  select('studio-source-file').addEventListener('change',()=>this.loadSource(select('studio-source-file').value));
  on('studio-apply-source',()=>void this.mutate(p=>{
   const name=select('studio-source-file').value,source=textArea('studio-source').value;
   return {...p,activeFile:name,files:p.files.map(f=>f.name===name?{...f,source}:f)};
  },'Source validated and saved.'));
  on('studio-discard-source',()=>this.loadSource(select('studio-source-file').value));
 }
 private status(message:string){el('studio-status').textContent=message;}
 private safely(work:()=>void){try{work();}catch(e){this.status(diagnose(e,this.project));}}
 async init(){
  el('studio-main').setAttribute('aria-busy','true');
  try{
   const stored=await loadDraft(base);const project=stored===undefined?blankProject():readStudioProject(stored);
   if(stored!==undefined)await verifyAssets(project.assets);
   const graph=await this.analyze(project);
   if(stored===undefined)await storeDraft(base,project);
   const backup=await loadDraft(base+'|previous');if(backup!==undefined){try{this.previous=readStudioProject(backup);}catch{/* corrupt old draft never replaces current */}}
   this.project=project;this.graph=graph;this.index=rows(project,graph);this.status('Studio draft saved locally. Player saves are separate.');
  }catch(e){
   this.status('Could not open the local Studio draft: '+diagnose(e,this.project)+' No existing draft was overwritten.');
   try{this.graph=await this.analyze(this.project);this.index=rows(this.project,this.graph);}catch{el('studio-main').setAttribute('aria-busy','false');return;}
  }
  this.ready=true;el('studio-main').setAttribute('aria-busy','false');this.render();
  try{
   if('serviceWorker' in navigator){await navigator.serviceWorker.register(base+'sw.js',{scope:base});await navigator.serviceWorker.ready;el('studio-offline').textContent='Offline ready';}
   else el('studio-offline').textContent='Local studio ready';
  }catch{el('studio-offline').textContent='Local studio ready';}
 }
 private async analyze(project:StudioProject):Promise<Graph>{
  const story=combined(project),call=await this.factory.create(story);
  return parseAuthoringWire(call(24,0,story));
 }
 private async mutate(make:(project:StudioProject)=>StudioProject|Promise<StudioProject>,message:string,
 options:{backup?:boolean;scene?:string;verify?:boolean;clearDialogue?:boolean;clearChoice?:boolean}={}){
  if(this.busy||!this.ready)return;this.busy=true;el('studio-main').setAttribute('aria-busy','true');this.status('Validating edit…');
  let candidate=this.project;
  try{
   candidate=readStudioProject(await make(this.project));
   if(options.verify)await verifyAssets(candidate.assets);
   const graph=await this.analyze(candidate);
   await storeDraft(base,candidate,options.backup?this.project:undefined);
   if(options.backup)this.previous=this.project;
   this.project=candidate;this.graph=graph;this.index=rows(candidate,graph);
   if(options.scene){this.selected=options.scene;this.selectedBeat=0;}
   if(!graph.scenes.some(s=>s.id===this.selected)){this.selected='start';this.selectedBeat=0;}
   this.editingDialogue=null;
   if(options.clearDialogue)textArea('studio-dialogue-text').value='';
   if(options.clearChoice)input('studio-choice-label').value='';
   this.stopAudition();this.render();this.preview.changed();this.status(message+' Saved locally.');
  }catch(e){this.status('Edit not applied: '+diagnose(e,candidate));}
  finally{this.busy=false;el('studio-main').setAttribute('aria-busy','false');}
 }
 private async importFile(file:File){
  if(file.size>PROJECT_LIMIT){this.status('Import rejected: project exceeds portable size limit.');return;}
  if(!confirm('Replace the Studio draft with this portable project? The current Studio draft is recoverable. The player is not changed.'))return;
  await this.mutate(async()=>readStudioProject(JSON.parse(await file.text())),'Project imported.',{backup:true,scene:'start',verify:true});
 }
 private async loadSample(){
  const slug=select('studio-sample').value;if(!identifier(slug)){this.status('Choose an editable sample.');return;}
  if(!confirm('Load this sample into Studio? The current draft is saved as the recoverable previous draft.'))return;
  await this.mutate(async()=>{
   const response=await fetch(base+'generated/'+slug+'.json');if(!response.ok)throw Error('Sample unavailable.');
   const blob=await response.blob();if(blob.size>PROJECT_LIMIT)throw Error('Sample exceeds portable project limit.');
   return readStudioProject(JSON.parse(await blob.text()));
  },'Sample loaded into Studio.',{backup:true,scene:'start',verify:true});
 }
 private currentScene():Scene{return this.graph.scenes.find(s=>s.id===this.selected)!;}
 private interactions(){return beats(this.index,this.selected);}
 private beat():Row{const all=this.interactions();if(!all.length)throw Error('This scene has no editable beat. Use the source editor.');return all[Math.max(0,Math.min(this.selectedBeat,all.length-1))];}
 private selectScene(id:string){
  if(this.busy||!this.graph.scenes.some(s=>s.id===id))return;
  this.selected=id;this.selectedBeat=0;this.editingDialogue=null;this.stopAudition();this.renderGraph();this.renderScene();
 }
 private render(){
  input('studio-title').value=this.project.title;
  btn('studio-restore').disabled=!this.previous;
  this.renderGraph();this.renderCharacters();this.renderAssets();this.renderScene();
 }
 private renderGraph(){
  setOptions('studio-scene-select',this.graph.scenes.map(s=>({value:s.id,label:s.id})),this.selected);select('studio-scene-select').value=this.selected;
  const graph=this.graph,root=el('studio-graph'),query=input('studio-graph-search').value.trim().toLowerCase();
  el('studio-graph-count').textContent=graph.scenes.length+' scenes';
  const {displayed,positions,width,height,total}=graphLayout(graph,this.selected,query);
  el('studio-graph-status').textContent=displayed.length+' of '+total+' matching scenes · '+graph.scenes.filter(s=>!s.reachable).length+' structurally unreachable. Use the scene selector for any node.';
  root.style.width=width+'px';root.style.height=height+'px';root.replaceChildren();
  const svg=document.createElementNS(svgNS,'svg');svg.setAttribute('viewBox','0 0 '+width+' '+height);svg.setAttribute('aria-hidden','true');
  const defs=document.createElementNS(svgNS,'defs'),marker=document.createElementNS(svgNS,'marker');marker.id='studio-arrow';marker.setAttribute('markerWidth','8');marker.setAttribute('markerHeight','8');marker.setAttribute('refX','7');marker.setAttribute('refY','4');marker.setAttribute('orient','auto');
  const arrow=document.createElementNS(svgNS,'path');arrow.setAttribute('d','M0 0 L8 4 L0 8 Z');arrow.setAttribute('fill','#91b2c8');marker.append(arrow);defs.append(marker);svg.append(defs);
  for(const scene of displayed){
   const from=positions.get(scene.id)!;
   for(const edge of scene.edges){
    const to=positions.get(edge.target);if(!to)continue;
    const path=document.createElementNS(svgNS,'path');
    const startX=from.x+150,startY=from.y+35,endX=to.x,endY=to.y+35;
    if(edge.target===scene.id)path.setAttribute('d','M '+startX+' '+startY+' C '+(startX+38)+' '+startY+' '+(startX+38)+' '+(from.y-12)+' '+(from.x+75)+' '+from.y);
    else if(endX>startX)path.setAttribute('d','M '+startX+' '+startY+' C '+(startX+30)+' '+startY+' '+(endX-30)+' '+endY+' '+endX+' '+endY);
    else path.setAttribute('d','M '+startX+' '+startY+' C '+(startX+30)+' '+(startY+48)+' '+(endX-30)+' '+(endY+48)+' '+endX+' '+endY);
    path.setAttribute('fill','none');path.setAttribute('stroke','#91b2c8');path.setAttribute('stroke-width','1.8');path.setAttribute('marker-end','url(#studio-arrow)');
    if(edge.kind==='conditional'||edge.kind==='call')path.setAttribute('stroke-dasharray','5 4');
    const title=document.createElementNS(svgNS,'title');title.textContent=edge.kind+': '+edge.label+' → '+edge.target;path.append(title);svg.append(path);
   }
  }
  root.append(svg);
  for(const scene of displayed){
   const {x,y}=positions.get(scene.id)!;const node=makeButton('',()=>this.selectScene(scene.id));node.className='graph-node';node.dataset.scene=scene.id;node.dataset.selected=String(scene.id===this.selected);node.dataset.unreachable=String(!scene.reachable);node.dataset.ending=String(scene.ending);
   node.style.left=x+'px';node.style.top=y+'px';node.setAttribute('aria-pressed',String(scene.id===this.selected));node.title=scene.id+' · '+scene.background;
   node.append(make('strong',scene.id=== 'start'?'● '+scene.id:scene.ending?'○ '+scene.id:scene.id),make('small',!scene.reachable?'⚠ Unreachable':scene.background+' · '+scene.edges.length+' route(s)'));root.append(node);
  }
 }
 private renderCharacters(){
  const catalog=characters(this.index);el('studio-character-count').textContent=String(catalog.length);
  el('studio-character-list').replaceChildren(...catalog.map(row=>{
   const [id,name]=row.fields,li=make('li');li.append(make('strong',name+' ('+id+')'),' ');
   li.append(makeButton('Edit',()=>{input('studio-character-id').value=id;input('studio-character-name').value=name;input('studio-character-name').focus();}));
   li.append(' ',makeButton('Remove',()=>{if(confirm('Remove character '+id+'? Existing speak references must be valid.'))void this.mutate(p=>patchProject(p,[remove(row)]),'Character removed.');}));
   return li;
  }));
  this.renderSpeakerHints();
 }
 private renderSpeakerHints(){
  const alias=select('studio-dialogue-style').value==='speak',catalog=characters(this.index);
  const names=alias?catalog.map(r=>r.fields[0]):[...new Set(['Narrator',...catalog.map(r=>r.fields[1]),...this.index.filter(r=>['say','say-rich','say-format'].includes(r.verb)).map(r=>r.fields[0])])];
  el('studio-speaker-list').replaceChildren(...names.map(name=>{const option=document.createElement('option');option.value=name;return option;}));
 }
 private assetKindChanged(){
  const kind=select('studio-asset-kind').value;input('studio-asset-pose').disabled=kind!=='sprite';
  if(kind!=='sprite')input('studio-asset-pose').value='';else if(!input('studio-asset-pose').value)input('studio-asset-pose').value='neutral';
  input('studio-asset-file').accept=kind==='audio'?'.wav,audio/wav':'image/png,.png';
 }
 private async importAsset(file:File){
  await this.mutate(async p=>{
   const kind=select('studio-asset-kind').value as Asset['kind'],id=idField(input('studio-asset-id').value.trim(),'Asset ID'),pose=kind==='sprite'?idField(input('studio-asset-pose').value.trim(),'Sprite pose'):'';
   if(file.size>(kind==='audio'?1024*1024:256*1024))throw Error('Asset exceeds portable size limit.');
   const asset:Asset={kind,id,pose,data:encodeBytes(new Uint8Array(await file.arrayBuffer()))},assets=readAssets([...p.assets.filter(a=>assetKey(a)!==assetKey(asset)),asset]);
   await verifyAssets([asset]);return {...p,assets};
  },'Asset mapping imported.');
 }
 private renderAssets(){
  el('studio-asset-count').textContent=String(this.project.assets.length);
  const query=input('studio-asset-search').value.toLowerCase().trim(),assets=this.project.assets.filter(a=>assetKey(a).toLowerCase().includes(query));
  el('studio-asset-list').replaceChildren(...assets.map(asset=>{
   const key=assetKey(asset),card=make('div');card.className='asset-card';card.dataset.asset=key;
   if(asset.kind!=='audio'){const image=document.createElement('img');image.alt=asset.id;setImage(image,asset);card.append(image);}
   const content=make('div');content.append(make('strong',asset.id+(asset.pose?' / '+asset.pose:'')),make('small',asset.kind));const actions=make('div');actions.className='asset-actions';
   if(asset.kind==='sprite'){
    card.draggable=true;card.tabIndex=0;card.setAttribute('aria-label','Draggable sprite '+asset.id+' '+asset.pose);
    card.addEventListener('dragstart',event=>{this.dragAsset=key;event.dataTransfer?.setData('text/plain',key);if(event.dataTransfer)event.dataTransfer.effectAllowed='move';});
    card.addEventListener('dragend',()=>{this.dragAsset=null;});
    actions.append(makeButton('Select sprite',()=>{select('studio-sprite').value=key;select('studio-sprite').scrollIntoView({block:'nearest'});select('studio-sprite').focus();}));
   }else if(asset.kind==='background')actions.append(makeButton('Set scene',()=>{input('studio-background').value=asset.id;btn('studio-set-background').focus();}));
   else actions.append(makeButton('Audition',()=>this.audition(asset.id)));
   actions.append(makeButton('Replace',()=>{
    select('studio-asset-kind').value=asset.kind;this.assetKindChanged();input('studio-asset-id').value=asset.id;input('studio-asset-pose').value=asset.pose;
    const detail=input('studio-asset-file').closest('details');if(detail)detail.open=true;input('studio-asset-file').focus();
   }));
   actions.append(makeButton('Remove',()=>{if(confirm('Remove '+asset.id+' mapping from this Studio draft? Source references remain.'))void this.mutate(p=>({...p,assets:p.assets.filter(a=>assetKey(a)!==key)}),'Asset mapping removed.');}));
   content.append(actions);card.append(content);return card;
  }));
  if(!assets.length)el('studio-asset-list').append(make('p','No matching assets yet.'));
 }
 private renderScene(){
  const scene=this.currentScene();if(!scene)return;
  el('studio-current-scene').textContent=scene.id;
  const header=headerRow(this.index,scene.id);
  el('studio-scene-file').textContent=this.project.files[header.file].name+':'+(header.index+1);
  input('studio-scene-name').value=scene.id;btn('studio-rename-scene').disabled=scene.id==='start';btn('studio-delete-scene').disabled=scene.id==='start';
  input('studio-background').value=scene.background;
  const destinations=this.graph.scenes.map(s=>({value:s.id,label:s.id}));
  for(const id of ['studio-choice-target','studio-exit-target','studio-logic-target'])setOptions(id,destinations,'start');
  const terminals=sceneRows(this.index,this.selected).filter(row=>['choice','end','go','return'].includes(row.verb));
  const terminal=terminals[0];if(terminal&&terminal.verb!=='choice'){select('studio-exit-type').value=terminal.verb;if(terminal.verb==='go')select('studio-exit-target').value=terminal.rest.trim();}
  this.renderChoices();this.renderLogic();
  const all=this.interactions();this.selectedBeat=Math.max(0,Math.min(this.selectedBeat,all.length-1));
  const allOptions=all.map((row,i)=>({value:String(i),label:(i+1)+'. '+(row.verb==='choice'?'Choice group':row.verb==='end'?'End':row.verb==='go'?'Jump to '+row.rest:row.verb==='return'?'Return':row.fields[0]+': '+row.fields[1].slice(0,36))}));
  setOptions('studio-beat',allOptions,'0');select('studio-beat').value=String(this.selectedBeat);
  el('studio-background-list').replaceChildren(...[...new Set([scene.background,...this.project.assets.filter(a=>a.kind==='background').map(a=>a.id)])].map(id=>{const option=document.createElement('option');option.value=id;return option;}));
  setOptions('studio-sprite',this.project.assets.filter(a=>a.kind==='sprite').map(a=>({value:assetKey(a),label:a.id+' / '+a.pose})));
  setOptions('studio-audio-asset',this.project.assets.filter(a=>a.kind==='audio').map(a=>({value:a.id,label:a.id})));
  setOptions('studio-source-file',this.project.files.map(f=>({value:f.name,label:f.name})),this.project.files[header.file].name);
  this.loadSource(this.project.files[header.file].name);
  this.renderBeat();
 }
 private renderBeat(){
  this.renderDialogues();this.renderStage();this.renderTimeline();
 }
 private renderDialogues(){
  const all=this.interactions(),active=all[this.selectedBeat];
  el('studio-dialogue-list').replaceChildren(...dialogues(this.index,this.selected).map(row=>{
   const card=make('article');card.className='dialogue-card';card.dataset.selected=String(active?.line===row.line);card.dataset.line=String(row.line);
   card.append(make('strong',row.fields[0]+' · '+row.verb),make('p',row.fields[1]));
   const actions=make('div');actions.className='button-row';
   actions.append(makeButton('Select beat',()=>{this.selectedBeat=all.indexOf(row);select('studio-beat').value=String(this.selectedBeat);this.renderBeat();}),
    makeButton('Edit line',()=>{
     this.selectedBeat=all.indexOf(row);select('studio-beat').value=String(this.selectedBeat);this.editingDialogue=row.line;
     select('studio-dialogue-style').value=row.verb;input('studio-speaker').value=row.fields[0];textArea('studio-dialogue-text').value=row.fields[1];this.renderSpeakerHints();this.renderBeat();textArea('studio-dialogue-text').focus();
    }),
    makeButton('Remove line',()=>void this.mutate(p=>patchProject(p,[remove(row)]),'Dialogue removed.')));
   card.append(actions);return card;
  }));
  if(!dialogues(this.index,this.selected).length)el('studio-dialogue-list').append(make('p','No dialogue yet. Insert a line before the scene exit.'));
  btn('studio-apply-dialogue').disabled=this.editingDialogue===null;
 }
 private renderChoices(){
  const current=choices(this.index,this.selected),root=el('studio-choice-list');
  root.replaceChildren(...current.map(row=>{
   const li=make('li'),label=document.createElement('input'),destination=document.createElement('select');
   label.value=row.fields[0];label.setAttribute('aria-label','Choice label '+row.fields[0]);label.maxLength=256;
   destination.setAttribute('aria-label','Destination for '+row.fields[0]);destination.replaceChildren(...this.graph.scenes.map(s=>new Option(s.id,s.id)));destination.value=row.fields[1];
   li.append(label,destination,makeButton('Save choice',()=>void this.mutate(p=>patchProject(p,[replace(row,'choice '+field(label.value,'Choice label',256)+'|'+idField(destination.value,'Destination'))]),'Choice updated.')),
    makeButton('Remove choice',()=>void this.mutate(p=>patchProject(p,[current.length===1?replace(row,'end'):remove(row)]),'Choice removed.')));
   return li;
  }));
  if(!current.length){const terminal=sceneRows(this.index,this.selected).find(r=>['go','end','return'].includes(r.verb));root.append(make('li',terminal?.verb==='go'?'Jump to '+terminal.rest:terminal?.verb==='return'?'Return to caller':'Ending. Adding a branch replaces this exit.'));}
 }
 private renderLogic(){
  const root=el('studio-logic-list');root.replaceChildren(...sceneRows(this.index,this.selected).filter(r=>['set','add','when','when-num','call'].includes(r.verb)).map(row=>{
   const li=make('li',row.raw.trim()+' ');li.append(makeButton('Remove',()=>void this.mutate(p=>patchProject(p,[remove(row)]),'Logic command removed.')));return li;
  }));
 }
 private renderStage(){
  const scene=this.currentScene(),all=this.interactions(),root=el('studio-stage-slots');
  setImage(el('studio-stage-background') as HTMLImageElement,this.project.assets.find(a=>a.kind==='background'&&a.id===scene.background));
  el('studio-stage-bg-name').textContent='Background: '+scene.background;
  const sprites=all.length?sceneSprites(this.index,this.selected,this.beat()):[];
  drawSprites(root,this.project.assets,sprites);
  for(const slot of ['left','center','right'] as const){
   const node=makeButton(slot==='left'?'Left':slot==='center'?'Center':'Right',()=>this.pickSlot(slot));node.className='stage-slot';node.dataset.slot=slot;node.setAttribute('aria-pressed',String(select('studio-position').value===slot));node.setAttribute('aria-label','Select '+slot+' stage position');
   const sprite=sprites.find(s=>s.slot===slot);
   if(sprite){
    const asset=this.project.assets.find(a=>a.kind==='sprite'&&a.id===sprite.id&&a.pose===sprite.pose);
    if(asset){node.draggable=true;node.addEventListener('dragstart',event=>{this.dragAsset=assetKey(asset);event.dataTransfer?.setData('text/plain',this.dragAsset);if(event.dataTransfer)event.dataTransfer.effectAllowed='move';});node.addEventListener('dragend',()=>this.dragAsset=null);}
   }
   root.append(node);
  }
  btn('studio-hide-sprite').disabled=!sprites.some(s=>s.slot===select('studio-position').value);btn('studio-place-sprite').disabled=!this.project.assets.some(a=>a.kind==='sprite');
 }
 private pickSlot(slot:Sprite['slot']){
  select('studio-position').value=slot;
  const sprite=sceneSprites(this.index,this.selected,this.beat()).find(s=>s.slot===slot);
  if(sprite){
   const key='sprite|'+sprite.id+'|'+sprite.pose;if([...select('studio-sprite').options].some(o=>o.value===key))select('studio-sprite').value=key;
   input('studio-x').value=String(sprite.x);input('studio-y').value=String(sprite.y);input('studio-scale').value=String(sprite.scale);input('studio-opacity').value=String(sprite.opacity);
  }else{for(const id of ['studio-x','studio-y'])input(id).value='0';for(const id of ['studio-scale','studio-opacity'])input(id).value='100';}
  this.renderStage();
 }
 private placeFromControls(){
  this.safely(()=>{
   const asset=this.project.assets.find(a=>a.kind==='sprite'&&assetKey(a)===select('studio-sprite').value);
   if(!asset)throw Error('Select or import a sprite first.');
   const sprite:Sprite={id:asset.id,pose:asset.pose,slot:select('studio-position').value as Sprite['slot'],x:integer('studio-x',-100,100),y:integer('studio-y',-100,100),scale:integer('studio-scale',25,200),opacity:integer('studio-opacity',0,100)};
   void this.mutate(p=>placeSprite(p,this.beat(),sprite),'Sprite placed at selected beat.');
  });
 }
 private renderTimeline(){
  const interactions=this.interactions(),cues=audioCues(this.index,this.selected,interactions),root=el('studio-timeline');
  const start=Math.floor(this.selectedBeat/24)*24,visible=interactions.slice(start,start+24);
  root.style.gridTemplateColumns='100px '+visible.map(()=> 'minmax(100px,160px)').join(' ');root.replaceChildren(make('div','Beat'));
  for(const [i,beat] of visible.entries()){
   const n=start+i,button=makeButton(String(n+1)+'. '+(beat.verb==='choice'?'Choices':beat.verb==='end'?'End':beat.verb==='go'?'Jump':beat.verb==='return'?'Return':beat.fields[0]),()=>{this.selectedBeat=n;select('studio-beat').value=String(n);this.renderBeat();});
   button.className='timeline-cell';button.dataset.selected=String(n===this.selectedBeat);root.append(button);
  }
  for(const channel of ['music','sound','voice']){
   const heading=make('div',channel);heading.className='timeline-label';root.append(heading);
   for(let i=0;i<visible.length;i++){
    const n=start+i,cell=make('div');cell.className='timeline-cell';cell.dataset.selected=String(n===this.selectedBeat);
    for(const cue of cues.filter(c=>c.beat===n&&c.channel===channel)){
     const cueBtn=makeButton(cue.stop?'■ Stop':'▶ '+cue.asset,()=>{if(!cue.stop)this.audition(cue.asset);else this.stopAudition();});cueBtn.className='timeline-cue';
     const removeBtn=makeButton('Remove cue',()=>void this.mutate(p=>patchProject(p,[remove(cue.row)]),'Audio cue removed.'));removeBtn.className='timeline-cue-remove';cell.append(cueBtn,removeBtn);
    }
    root.append(cell);
   }
  }
  btn('studio-add-audio').disabled=!this.project.assets.some(a=>a.kind==='audio');
 }
 private audition(id:string){
  this.safely(()=>{
   const asset=this.project.assets.find(a=>a.kind==='audio'&&a.id===id);if(!asset)throw Error('No audio mapping for '+id+'.');
   const audio=el('studio-audition') as HTMLAudioElement;audio.src=assetUrl(asset,'audio/wav');audio.hidden=false;el('studio-audition-status').textContent='Auditioning '+id+'.';
   void audio.play().catch(()=>{el('studio-audition-status').textContent='Playback blocked; press Play in the audition control.';});
  });
 }
 private stopAudition(){
  const audio=el('studio-audition') as HTMLAudioElement;audio.pause();audio.removeAttribute('src');audio.load();audio.hidden=true;el('studio-audition-status').textContent='';
 }
 private loadSource(name:string){
  const file=this.project.files.find(f=>f.name===name);if(!file)return;select('studio-source-file').value=name;textArea('studio-source').value=file.source;
 }
}
