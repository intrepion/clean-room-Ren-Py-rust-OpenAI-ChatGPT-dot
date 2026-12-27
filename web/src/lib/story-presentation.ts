// Read-only presentation of settled Rust state. No DOM text is interpreted as HTML.
export type Span = {start:number;end:number;style:'em'|'strong'};
export function readDialogue(wire:string) {
 const [mode,styles,...page]=wire.split('\n');
 const spans:Span[]=[];
 for(const encoded of (styles||'').split(';')) {
  const [a,b,style]=encoded.split(','),start=Number(a),end=Number(b);
  if(Number.isInteger(start)&&Number.isInteger(end)&&start>=0&&end>start&&(style==='em'||style==='strong'))spans.push({start,end,style});
 }
 const paragraphs:{speaker:string;text:string}[]=[];
 for(let i=0;i+1<page.length;i+=2)paragraphs.push({speaker:page[i],text:page[i+1]});
 return {mode:mode==='novel'||mode==='bubble'?mode:'standard',spans,paragraphs};
}
export function renderLine(node:HTMLElement,text:string,spans:Span[]) {
 if(!spans.length){node.textContent=text;return;}
 // Rust supplies Unicode scalar offsets. Avoid treating UTF-16 code units as scalars.
 const chars=Array.from(text);let offset=0;
 node.replaceChildren();
 for(const span of spans){
  if(span.start<offset||span.start>=chars.length)continue;
  node.append(document.createTextNode(chars.slice(offset,span.start).join('')));
  const tag=document.createElement(span.style);tag.textContent=chars.slice(span.start,span.end).join('');node.append(tag);
  offset=span.end;
 }
 node.append(document.createTextNode(chars.slice(offset).join('')));
}
export function renderPage(node:HTMLElement, paragraphs:{speaker:string;text:string}[]) {
 node.replaceChildren(...paragraphs.map(({speaker,text})=>{
  const p=document.createElement('p');p.dir='auto';
  const who=document.createElement('strong');who.textContent=speaker+': ';
  p.append(who,document.createTextNode(text));return p;
 }));
 node.hidden=!paragraphs.length;
}
type Action = (choice:number)=>void;
// The offered labels and indices are authoritative choices. Neither keyboard
// text, drag events nor elapsed time can introduce an unvalidated action.
export function renderInputPuzzle(wrapper:HTMLElement,id:string,caption:string,labels:string[],first:number,count:number,choose:Action){
 const options=labels.slice(first,first+count);
 const normalized=options.map(text=>text.trim().toLowerCase());
 const label=document.createElement('label'),input=document.createElement('input'),list=document.createElement('datalist'),status=document.createElement('p'),submit=document.createElement('button');
 input.id='ui-entry-'+id;label.textContent=caption;label.htmlFor=input.id;
 input.type='text';input.maxLength=256;input.autocomplete='off';input.spellcheck=false;
 list.id=input.id+'-options';input.setAttribute('list',list.id);
 for(const answer of options){const option=document.createElement('option');option.value=answer;list.append(option);}
 status.setAttribute('role','status');status.id=input.id+'-status';input.setAttribute('aria-describedby',status.id);
 status.textContent='Available answers: '+options.join(', ');
 submit.type='button';submit.textContent='Submit answer';
 const accept=()=>{const answer=input.value.trim().toLowerCase();const matches=options.map((text,index)=>({text,index})).filter(({text})=>text.trim().toLowerCase()===answer);
  if(matches.length===1){choose(first+matches[0].index);return;}
  status.textContent='Choose exactly one available answer: '+options.join(', ');
 };
 submit.addEventListener('click',accept);input.addEventListener('keydown',e=>{if(e.key==='Enter'){e.preventDefault();e.stopPropagation();accept();}});
 wrapper.append(label,input,list,submit,status);
 // Translations can collapse distinct authored choices to identical labels.
 // Always preserve an explicit numbered path to each such choice.
 if(new Set(normalized).size<normalized.length){
  const alternatives=document.createElement('div');alternatives.className='match-targets';
  options.forEach((answer,index)=>{const button=document.createElement('button');button.type='button';button.textContent=(index+1)+'. '+answer;button.addEventListener('click',()=>choose(first+index));alternatives.append(button);});
  wrapper.append(alternatives);
 }

}
export function renderMatchingPuzzle(wrapper:HTMLElement,caption:string,labels:string[],first:number,count:number,choose:Action){
 const token=document.createElement('div'),targets=document.createElement('div');
 token.className='match-token';token.draggable=true;token.textContent=caption;
 token.setAttribute('aria-label',caption+'; drag to a target, or select a target directly.');
 targets.className='match-targets';let dragging=false;
 token.addEventListener('dragstart',event=>{dragging=true;event.dataTransfer?.setData('text/plain','storyloom-token');if(event.dataTransfer)event.dataTransfer.effectAllowed='move';});
 token.addEventListener('dragend',()=>{dragging=false;});
 for(let i=0;i<count;i++){
  const target=document.createElement('button');target.type='button';target.textContent=labels[first+i];target.dataset.matchTarget=String(first+i);
  target.addEventListener('click',()=>choose(first+i));
  target.addEventListener('dragover',event=>{if(dragging){event.preventDefault();if(event.dataTransfer)event.dataTransfer.dropEffect='move';}});
  target.addEventListener('drop',event=>{event.preventDefault();if(dragging){dragging=false;choose(first+i);}});
  targets.append(target);
 }
 wrapper.append(token,targets);
}
