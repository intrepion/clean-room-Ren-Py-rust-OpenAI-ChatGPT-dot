import {RuntimeFactory,type Call,testRoutes} from './author-ide';
import {setImage,type Asset} from './assets';
import {StoryAudio} from './audio';
import {RigCanvas} from './rig';
import {readDialogue, renderLine, renderPage} from './story-presentation';
import {combined,type StudioProject,type Sprite} from './studio-model';
export const el=(id:string)=>document.getElementById(id)!;
export const btn=(id:string)=>el(id) as HTMLButtonElement;
export const input=(id:string)=>el(id) as HTMLInputElement;
export const select=(id:string)=>el(id) as HTMLSelectElement;
export function makeButton(text:string,action:()=>void){const button=document.createElement('button');button.type='button';button.textContent=text;button.addEventListener('click',action);return button;}
export function drawSprites(root:HTMLElement,assets:Asset[],sprites:Sprite[]){
 root.replaceChildren(...sprites.map(s=>{
  const node=document.createElement('div');node.className='studio-sprite';node.dataset.slot=s.slot;node.dataset.character=s.id;node.dataset.pose=s.pose;
  node.style.left=s.slot==='right'?'auto':(s.slot==='left'?4+s.x:50+s.x)+'%';
  node.style.right=s.slot==='right'?(4-s.x)+'%':'auto';node.style.bottom=(-s.y)+'%';
  node.style.transform=(s.slot==='center'?'translateX(-50%) ':'')+'scale('+s.scale/100+')';node.style.opacity=String(s.opacity/100);
  const image=document.createElement('img');image.alt='';setImage(image,assets.find(a=>a.kind==='sprite'&&a.id===s.id&&a.pose===s.pose));
  const label=document.createElement('span');label.textContent=s.id+' / '+s.pose+(image.hidden?' (unmapped)':'');node.append(image,label);
  return node;
 }));
}
export class StudioPreview{
 private runtime:Call|null=null;private loaded:StudioProject|null=null;private generation=0;private view='';
 private stale=false;private timer=0;private routeBusy=false;private cancel=false;
 private audio=new StoryAudio({music:el('studio-preview-music') as HTMLAudioElement,sound:el('studio-preview-sound') as HTMLAudioElement,voice:el('studio-preview-voice') as HTMLAudioElement},message=>el('studio-preview-audio-status').textContent=message);
 private rig=new RigCanvas(el('studio-preview-rig') as HTMLCanvasElement);
 constructor(private factory:RuntimeFactory,private current:()=>StudioProject,private locate:(id:string)=>void,private diagnose:(e:unknown,project:StudioProject)=>string){
  btn('studio-preview-start').addEventListener('click',()=>void this.start());
  btn('studio-preview-close').addEventListener('click',()=>this.close());
  btn('studio-preview-next').addEventListener('click',()=>this.act(1));
  btn('studio-preview-back').addEventListener('click',()=>this.act(3));
  btn('studio-preview-locate').addEventListener('click',()=>{if(this.runtime&&!this.stale)this.locate(this.runtime(25).split('\t')[0]);});
  input('studio-preview-auto').addEventListener('change',()=>{if(this.stale)this.changed();});
  input('studio-preview-audio').addEventListener('change',()=>{this.audio.setEnabled(input('studio-preview-audio').checked);if(this.runtime&&!this.stale)this.audio.sync(this.runtime(13),this.loaded!.assets,false);});
  this.audio.volume('music',.7);this.audio.volume('sound',.7);
  document.addEventListener('visibilitychange',()=>{if(document.hidden)this.audio.setEnabled(false);else if(input('studio-preview-audio').checked&&!this.stale){this.audio.setEnabled(true);if(this.runtime)this.audio.sync(this.runtime(13),this.loaded!.assets,false);}});
  btn('studio-test-routes').addEventListener('click',()=>void this.routeTest());
  btn('studio-cancel-routes').addEventListener('click',()=>{this.cancel=true;});
  this.controls();
 }
 private status(message:string){el('studio-preview-status').textContent=message;}
 changed(){
  if(!this.loaded&&!this.runtime&&!this.stale)return;
  clearTimeout(this.timer);this.generation++;this.stale=true;btn('studio-preview-start').disabled=false;this.audio.setEnabled(false);
  this.rig.update('0',[],false,()=> '0');
  this.status('Draft changed; previous preview is paused. Start it again to test this revision.');
  this.controls();
  if(input('studio-preview-auto').checked)this.timer=window.setTimeout(()=>void this.start(),180);
 }
 private async start(){
  clearTimeout(this.timer);const generation=++this.generation,project=this.current();
  btn('studio-preview-start').disabled=true;this.stale=true;this.controls();this.status('Preparing the independent preview…');
  try{
   const call=await this.factory.create(combined(project)),view=call(0,0,combined(project));
   if(generation!==this.generation)return;
   if(project!==this.current()){this.changed();return;}
   this.loaded=project;this.runtime=call;this.view=view;this.stale=false;
   this.audio.setEnabled(input('studio-preview-audio').checked);
   el('studio-preview-body').hidden=false;this.render(false);this.status('Preview ready. Player progress is untouched.');
  }catch(e){if(generation===this.generation)this.status('Preview could not start: '+this.diagnose(e,project));}
  finally{if(generation===this.generation){btn('studio-preview-start').disabled=false;this.controls();}}
 }
 private close(){
  this.generation++;clearTimeout(this.timer);this.runtime=null;this.loaded=null;this.stale=false;this.view='';
  this.audio.setEnabled(false);this.rig.update('0',[],false,()=> '0');el('studio-preview-body').hidden=true;
  btn('studio-preview-start').disabled=false;this.status('Preview closed.');this.controls();
 }
 private act(op:number,arg=0){
  if(!this.runtime||this.stale)return;
  try{this.view=this.runtime(op,arg);this.render(op===1||op===2);this.status('Preview running. Player progress is untouched.');}
  catch(e){this.status('Preview stopped at an invalid interaction: '+String(e));}
 }
 private controls(){
  const available=!!this.runtime&&!this.stale,[kind,,back]=this.view.split('\n');
  btn('studio-preview-close').disabled=!this.runtime&&!this.stale;
  btn('studio-preview-next').disabled=!available||kind!=='dialogue';
  btn('studio-preview-back').disabled=!available||back!=='1';
  btn('studio-preview-locate').disabled=!available;
  for(const node of el('studio-preview-choices').querySelectorAll('button'))node.disabled=!available;
 }
 private render(forward:boolean){
  const call=this.runtime!,project=this.loaded!,assets=project.assets,[kind,bg,,...parts]=this.view.split('\n'),[scene]=call(25).split('\t');
  el('studio-preview-scene').textContent=scene+' · '+bg;
  setImage(el('studio-preview-bg') as HTMLImageElement,assets.find(a=>a.kind==='background'&&a.id===bg));
  const transform=new Map(call(14).split('\n').slice(1).map(row=>{const [slot,...values]=row.split('|');return [slot,values.map(Number)];}));
  const sprites=call(11).split('\n').slice(1).map(row=>{const [slot,id,pose]=row.split('|'),[x,y,scale,opacity]=transform.get(slot)??[0,0,100,100];return {slot:slot as Sprite['slot'],id,pose,x,y,scale,opacity};});
  drawSprites(el('studio-preview-sprites'),assets,sprites);
  this.rig.update(call(19,0xffffffff),assets,forward,ms=>call(19,ms));
  const presentation=readDialogue(call(28));
  renderPage(el('studio-preview-page'),presentation.paragraphs);
  const [,title,prompt]=call(15).split('\n');
  el('studio-preview-speaker').textContent=kind==='dialogue'?parts[0]:kind==='choices'?(title||'Choose a route'):'Ending';
  renderLine(el('studio-preview-line'),kind==='dialogue'?parts[1]||'':kind==='choices'?(prompt||'Select a choice.'):'The draft preview is finished.',kind==='dialogue'?presentation.spans:[]);
  el('studio-preview-choices').replaceChildren(...(kind==='choices'?parts.map((p,i)=>makeButton(p,()=>this.act(2,i))):[]));
  const video=call(20);el('studio-preview-video').hidden=!video;
  if(video)el('studio-preview-video').textContent='Video cue: '+video.split('|')[2]+' (large media playback is in the full player).';
  this.audio.sync(call(13),assets,forward);this.controls();
 }
 private async routeTest(){
  if(this.routeBusy)return;this.routeBusy=true;this.cancel=false;const project=this.current(),story=combined(project);
  btn('studio-test-routes').disabled=true;btn('studio-cancel-routes').disabled=false;el('studio-route-status').textContent='Testing branches…';el('studio-route-results').replaceChildren();
  try{
   const call=await this.factory.create(story),result=await testRoutes(call,story,()=>this.cancel);
   const verdict=result.cancelled?'Cancelled':result.limited?'Incomplete':result.failed?'Failed':'Passed';
   el('studio-route-status').textContent=verdict+' · '+result.complete+' endings · '+result.failed+' failures · '+result.limited+' limited · '+result.steps+' transitions'+(project!==this.current()?' · earlier draft':'');
   el('studio-route-results').replaceChildren(...result.outcomes.map(text=>{const li=document.createElement('li');li.textContent=text;return li;}));
  }catch(e){el('studio-route-status').textContent=this.diagnose(e,project);}
  finally{this.routeBusy=false;btn('studio-test-routes').disabled=false;btn('studio-cancel-routes').disabled=true;}
 }
}
