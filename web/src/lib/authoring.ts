// Host presentation of parser-validated authoring metadata. Never evaluate story
// conditions or duplicate the Rust language grammar in the browser.
type StoryFile = {name:string;source:string};
type Edge = {target:string;kind:string;label:string};
type Scene = {id:string;background:string;line:number;reachable:boolean;ending:boolean;edges:Edge[]};
type TranslationKey = {text:string;covered:Set<string>};
type Report = {scenes:Scene[];locales:string[];texts:TranslationKey[]};
const localePattern=/^[A-Za-z0-9_-]{1,64}$/;
const PAGE_SIZE=16;
const MISSING_PREVIEW=12;
function fromHex(hex:string):string {
 const bytes=new Uint8Array(hex.length/2);
 for(let i=0;i<bytes.length;i++)bytes[i]=parseInt(hex.slice(i*2,i*2+2),16);
 return new TextDecoder('utf-8',{fatal:true}).decode(bytes);
}
export function parseAuthoringWire(wire:string):Report {
 const scenes=new Map<string,Scene>(),locales:string[]=[],texts:TranslationKey[]=[];
 for(const line of wire.trimEnd().split('\n')){
  if(!line)continue;
  // Do not trim rows: an empty final locale field is significant.
  const [tag,a,b,c,d,e]=line.split('\t');
  if(tag==='L')locales.push(a);
  else if(tag==='S')scenes.set(a,{id:a,background:b,line:Number(c),reachable:d==='1',ending:e==='1',edges:[]});
  else if(tag==='E')scenes.get(a)!.edges.push({target:b,kind:c,label:fromHex(d)});
  else if(tag==='T')texts.push({text:fromHex(a),covered:new Set((b||'').split(',').filter(Boolean))});
  else throw Error('Unexpected authoring report.');
 }
 // Readable scene order is source order, except start is always shown first.
 return {scenes:Array.from(scenes.values()).sort((a,b)=>a.id==='start'?-1:b.id==='start'?1:a.line-b.line),locales,texts};
}
export function sourceLocation(files:StoryFile[],line:number):{name:string;line:number}|null {
 for(const file of files){const count=file.source.split('\n').length;if(line<=count)return {name:file.name,line};line-=count;}
 return null;
}
export function missingTemplate(locale:string,texts:TranslationKey[]):string {
 if(!localePattern.test(locale)||locale==='default')throw Error('Enter a valid target locale.');
 const missing=texts.filter(key=>!key.covered.has(locale));
 return '# Storyloom translation template for '+locale+'\n# Replace TODO with translated text and remove the leading #.\n# Existing keys were omitted; this is a draft, not a new language catalog yet.\n'+missing.map(key=>'# translate '+locale+'|'+key.text+'|TODO').join('\n')+'\n';
}
const element=(id:string)=>document.getElementById(id)!;
function button(text:string,action:()=>void){const b=document.createElement('button');b.type='button';b.textContent=text;b.addEventListener('click',action);return b;}
function p(text:string,className:string){const node=document.createElement('p');node.className=className;node.textContent=text;return node;}
type Host = {files:()=>StoryFile[]; analyze:(files:StoryFile[])=>Promise<string>; jump:(name:string,line:number)=>void; diagnose:(error:unknown,files:StoryFile[])=>string};
export class AuthorTools {
 private report:Report|null=null;
 private snapshot='';
 private page=0;
 private running=false;
 private status=element('author-analysis-status');
 private results=element('author-analysis-results');
 private analyzeButton=element('analyze-draft') as HTMLButtonElement;
 private filter=element('author-map-filter') as HTMLSelectElement;
 private search=element('author-map-search') as HTMLInputElement;
 private previous=element('author-map-prev') as HTMLButtonElement;
 private next=element('author-map-next') as HTMLButtonElement;
 private locale=element('author-locale') as HTMLInputElement;
 private exportButton=element('author-export-translations') as HTMLButtonElement;
 constructor(private host:Host){
  this.analyzeButton.addEventListener('click',()=>void this.analyze());
  this.filter.addEventListener('change',()=>{this.page=0;this.renderMap();});
  this.search.addEventListener('input',()=>{this.page=0;this.renderMap();});
  this.previous.addEventListener('click',()=>{this.page--;this.renderMap();});
  this.next.addEventListener('click',()=>{this.page++;this.renderMap();});
  this.locale.addEventListener('input',()=>this.renderTranslations());
  this.exportButton.addEventListener('click',()=>this.exportTranslations());
 }
 ready(){this.analyzeButton.disabled=false;this.status.textContent='Ready to analyze.';}
 private signature(files:StoryFile[]){return JSON.stringify(files);}
 draftChanged(){
  if(this.report&&this.snapshot!==this.signature(this.host.files())){
   this.report=null;this.results.hidden=true;this.status.textContent='Draft changed. Analyze again for current routes and translations.';
  }
 }
 private async analyze(){
  if(this.running)return;
  this.running=true;this.analyzeButton.disabled=true;this.results.hidden=true;this.report=null;
  const files=this.host.files().map(f=>({...f})),signature=this.signature(files);
  this.status.textContent='Analyzing the draft…';
  try{
   const wire=await this.host.analyze(files);
   if(signature!==this.signature(this.host.files()))throw Error('Draft changed during analysis. Analyze again.');
   this.report=parseAuthoringWire(wire);this.snapshot=signature;this.page=0;this.search.value='';this.filter.value='all';
   element('author-languages').replaceChildren(...this.report.locales.map(locale=>{const option=document.createElement('option');option.value=locale;return option;}));
   const unreachable=this.report.scenes.filter(s=>!s.reachable).length,ending=this.report.scenes.filter(s=>s.ending).length;
   element('author-map-summary').textContent=this.report.scenes.length+' scenes · '+unreachable+' unreachable · '+ending+' ending scenes';
   this.renderMap();this.renderTranslations();this.results.hidden=false;
   this.status.textContent='Draft structure validated. Playing story unchanged.';
  }catch(e){this.status.textContent=this.host.diagnose(e,files);}
  finally{this.running=false;this.analyzeButton.disabled=false;}
 }
 private visibleScenes(){
  const query=this.search.value.trim().toLowerCase();
  return (this.report?.scenes||[]).filter(s=>
   (this.filter.value==='all'||(this.filter.value==='ending'?s.ending:!s.reachable))&&
   (s.id.toLowerCase().includes(query)||s.background.toLowerCase().includes(query)));
 }
 private focusScene(id:string){
  this.filter.value='all';this.search.value='';
  const index=this.visibleScenes().findIndex(s=>s.id===id);
  if(index<0)return;
  this.page=Math.floor(index/PAGE_SIZE);this.renderMap();
  document.getElementById('author-route-'+id)?.focus();
 }
 private renderMap(){
  const scenes=this.visibleScenes(),last=Math.max(0,Math.ceil(scenes.length/PAGE_SIZE)-1);
  this.page=Math.max(0,Math.min(this.page,last));
  this.previous.disabled=this.page===0;this.next.disabled=this.page===last;
  const cards=scenes.slice(this.page*PAGE_SIZE,(this.page+1)*PAGE_SIZE).map(scene=>{
   const article=document.createElement('article');article.className='route-card';article.id='author-route-'+scene.id;article.tabIndex=-1;article.dataset.unreachable=String(!scene.reachable);
   const heading=document.createElement('div');heading.className='route-heading';
   const title=document.createElement('h3');title.textContent=scene.id;
   heading.append(title,p(scene.id==='start'?'Start':!scene.reachable?'Unreachable':scene.ending?'Ending':'Scene','route-label'));
   const location=sourceLocation(this.host.files(),scene.line);
   article.append(heading,p('Background: '+scene.background,'route-subtitle'));
   if(location)article.append(button('Edit '+location.name+':'+location.line,()=>this.host.jump(location.name,location.line)));
   for(const edge of scene.edges){
    const target=button('',()=>this.focusScene(edge.target));target.className='route-edge';target.dataset.kind=edge.kind;
    const destination=document.createElement('strong');destination.textContent='→ '+edge.target;
    target.append(destination,document.createTextNode(edge.kind+': '+edge.label));article.append(target);
   }
   if(scene.ending)article.append(p('Can end here','route-label'));
   return article;
  });
  element('author-map').replaceChildren(...cards);
  element('author-map-page').textContent=scenes.length?'Scenes '+(this.page*PAGE_SIZE+1)+'–'+Math.min(scenes.length,(this.page+1)*PAGE_SIZE)+' of '+scenes.length:'No matching scenes.';
 }
 private renderTranslations(){
  const valid=localePattern.test(this.locale.value)&&this.locale.value!=='default';
  const total=this.report?.texts.length||0;
  const missing=(this.report?.texts||[]).filter(key=>!key.covered.has(this.locale.value));
  element('author-translation-summary').textContent=valid?(total-missing.length)+' of '+total+' unique keys translated · '+missing.length+' missing':'Enter a valid target locale.';
  element('author-missing-text').replaceChildren(...(valid?missing.slice(0,MISSING_PREVIEW):[]).map(key=>{const li=document.createElement('li');li.textContent=key.text;return li;}));
  this.exportButton.disabled=!valid||!this.report||!missing.length;
 }
 private exportTranslations(){
  if(!this.report)return;
  const locale=this.locale.value;
  const blob=new Blob([missingTemplate(locale,this.report.texts)],{type:'text/plain;charset=utf-8'});
  const url=URL.createObjectURL(blob),link=document.createElement('a');
  link.href=url;link.download='translations-'+locale+'.loom';link.click();setTimeout(()=>URL.revokeObjectURL(url),0);
 }
}
