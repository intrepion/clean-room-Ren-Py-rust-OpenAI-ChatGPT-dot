// Strict, bounded single-stream baseline MJPEG AVI index, matching the Rust library.
import {setImage,type PlayableAsset} from './assets';
type Chunk={tag:string;start:number;end:number};
export type VideoIndex={width:number;height:number;duration:number;rate:number;scale:number;frames:Chunk[]};
export function parseVideo(data:ArrayBuffer):VideoIndex{
 const b=new Uint8Array(data),v=new DataView(data),tag=(p:number,n=4)=>String.fromCharCode(...b.subarray(p,p+n)),u=(p:number)=>v.getUint32(p,true);
 const require=(ok:boolean)=>{if(!ok)throw Error('Unsupported or malformed MJPEG AVI.');};
 function chunks(start:number,end:number):Chunk[]{
  const result:Chunk[]=[];
  while(start<end){require(result.length<3664&&end-start>=8);const len=u(start+4),p=start+8;require(len<=end-p);result.push({tag:tag(start),start:p,end:p+len});start=p+len+(len%2);require(start<=end);}
  return result;
 }
 function only(items:Chunk[],predicate:(c:Chunk)=>boolean){const matches=items.filter(predicate);require(matches.length===1);return matches[0];}
 function list(items:Chunk[],name:string){const c=only(items,c=>c.tag==='LIST'&&c.end-c.start>=4&&tag(c.start)===name);return chunks(c.start+4,c.end);}
 require(b.length>=12&&b.length<=64*1024*1024&&tag(0)==='RIFF'&&tag(8)==='AVI '&&u(4)===b.length-8);
 const root=chunks(12,b.length),hdrl=list(root,'hdrl'),avih=only(hdrl,c=>c.tag==='avih');
 require(avih.end-avih.start>=56&&u(avih.start+24)===1);
 const width=u(avih.start+32),height=u(avih.start+36),count=u(avih.start+16);
 require(width>=1&&width<=1280&&height>=1&&height<=720&&count>=1&&count<=3600);
 const strl=list(hdrl,'strl'),strh=only(strl,c=>c.tag==='strh'),strf=only(strl,c=>c.tag==='strf');
 require(strh.end-strh.start>=56&&tag(strh.start,8)==='vidsMJPG'&&strf.end-strf.start>=40&&tag(strf.start+16)==='MJPG'&&u(strf.start+4)===width&&u(strf.start+8)===height&&u(strh.start+32)===count);
 const scale=u(strh.start+20),rate=u(strh.start+24);
 require(scale>0&&rate>=scale&&rate<=scale*30&&BigInt(count)*1000n*BigInt(scale)<=120000n*BigInt(rate));
 const frames=list(root,'movi').filter(c=>c.tag!=='JUNK');
 require(frames.length===count);
 for(const c of frames){
  require((c.tag==='00dc'||c.tag==='00db')&&c.end-c.start>=4&&c.end-c.start<=4*1024*1024&&b[c.start]===255&&b[c.start+1]===216&&b[c.end-2]===255&&b[c.end-1]===217);
  let p=c.start+2,found=false;
  while(p+4<=c.end){
   require(b[p]===255);while(p<c.end&&b[p]===255)p++;
   require(p+3<=c.end);const marker=b[p++];require(marker!==218&&marker!==217);
   const size=v.getUint16(p);require(size>=2&&p+size<=c.end);
   require(![193,194,195,197,198,199,201,202,203,205,206,207].includes(marker));
   if(marker===192){require(size>=8&&b[p+2]===8&&(b[p+7]===1||b[p+7]===3)&&v.getUint16(p+3)===height&&v.getUint16(p+5)===width);found=true;break;}
   p+=size;
  }
  require(found);
 }
 return {width,height,rate,scale,duration:Number((BigInt(count)*1000n*BigInt(scale)+BigInt(rate)-1n)/BigInt(rate)),frames};
}
export const videoIndices=new WeakMap<Blob,VideoIndex>();

/** Presentation clock only: no engine calls, saved progress or automatic advancement. */
export class StoryVideo{
 private index:VideoIndex|undefined;
 private blob:Blob|undefined;
 private wire='';
 private playing=false;
 private skipped=false;
 private loop=false;
 private position=0;
 private origin=0;
 private frame=-1;
 private pending=false;
 private requested=false;
 private epoch=0;
 private animation=0;
 private motion=matchMedia('(prefers-reduced-motion: reduce)');
 constructor(private panel:HTMLElement,private poster:HTMLImageElement,private canvas:HTMLCanvasElement,private caption:HTMLElement,private status:HTMLElement,private play:HTMLButtonElement,private seek:HTMLInputElement,private skip:HTMLButtonElement){
  play.addEventListener('click',()=>this.playing?this.pause():this.start());
  seek.addEventListener('input',()=>{const resume=this.playing;this.pause();this.position=Number(seek.value);this.draw();if(resume)this.start();});
  skip.addEventListener('click',()=>{this.pause();this.skipped=true;this.requested=false;this.epoch++;this.canvas.hidden=true;this.poster.hidden=!this.poster.hasAttribute('src');this.disable('Video skipped; written description remains available.');});
  document.addEventListener('visibilitychange',()=>{if(document.hidden)this.pause();});
  this.motion.addEventListener('change',()=>{if(this.motion.matches){this.pause();this.requested=false;this.epoch++;this.frame=-1;this.canvas.hidden=true;this.poster.hidden=!this.poster.hasAttribute('src');}this.refresh();});
 }
 update(wire:string,assets:PlayableAsset[],reset:boolean){
  if(!reset&&wire===this.wire)return;
  this.pause();this.requested=false;this.epoch++;this.wire=wire;this.blob=undefined;this.index=undefined;this.skipped=false;this.position=0;this.frame=-1;this.canvas.hidden=true;
  this.panel.hidden=!wire;if(!wire){setImage(this.poster,undefined);return;}
  const [id,poster,caption,loop]=wire.split('|');this.caption.textContent=caption;this.loop=loop==='loop';
  setImage(this.poster,assets.find(a=>a.kind==='background'&&a.id===poster));
  const asset=assets.find(a=>a.kind==='video'&&a.id===id);
  if(asset&&'blob' in asset){this.blob=asset.blob;this.index=videoIndices.get(asset.blob);}
  this.seek.max=String(this.index?.duration??0);this.seek.value='0';this.refresh();
 }
 private disable(message:string){this.play.disabled=true;this.seek.disabled=true;this.skip.disabled=true;this.status.textContent=message;}
 private refresh(){
  if(this.skipped)return;
  if(!this.index){this.disable('Clip unavailable; written description remains available.');return;}
  if(this.motion.matches){this.disable('Reduced motion: still image and written description.');return;}
  this.play.disabled=false;this.seek.disabled=false;this.skip.disabled=false;this.play.textContent=this.playing?'Pause video':'Play video';
  this.status.textContent=this.playing?'Playing video.':'Video paused.';
 }
 private pause(){this.playing=false;cancelAnimationFrame(this.animation);this.animation=0;this.refresh();}
 private start(){
  if(!this.index||this.playing||this.skipped||this.motion.matches||document.hidden)return;
  if(this.position>=this.index.duration)this.position=0;
  this.origin=performance.now()-this.position;this.playing=true;this.refresh();
  const tick=(now:number)=>{
   if(!this.playing||!this.index)return;
   this.position=Math.min(this.index.duration,Math.max(0,now-this.origin));
   if(this.position>=this.index.duration&&this.loop){this.position=0;this.origin=now;}
   this.seek.value=String(Math.floor(this.position));this.draw();
   if(this.position>=this.index.duration){this.pause();return;}
   this.animation=requestAnimationFrame(tick);
  };
  this.animation=requestAnimationFrame(tick);
 }
 private draw(){
  const index=this.index,blob=this.blob;
  if(!index||!blob||this.skipped||this.motion.matches)return;
  this.requested=true;
  if(this.pending)return;
  const n=Math.min(index.frames.length-1,Math.floor(this.position*index.rate/(1000*index.scale)));
  if(n===this.frame){this.requested=false;return;}
  const c=index.frames[n],epoch=this.epoch;this.pending=true;this.requested=false;
  createImageBitmap(blob.slice(c.start,c.end,'image/jpeg')).then(bitmap=>{
   try{if(epoch!==this.epoch||this.skipped||this.motion.matches)return;
    if(bitmap.width!==index.width||bitmap.height!==index.height)throw Error('Unexpected frame dimensions.');
    if(this.canvas.width!==index.width||this.canvas.height!==index.height){this.canvas.width=index.width;this.canvas.height=index.height;}
    const ctx=this.canvas.getContext('2d');if(!ctx)throw Error('Video canvas unavailable.');
    ctx.drawImage(bitmap,0,0);this.frame=n;this.canvas.dataset.frame=String(n);this.canvas.hidden=false;this.poster.hidden=true;
   }finally{bitmap.close();}
  }).catch(()=>{if(epoch===this.epoch){this.pause();this.index=undefined;this.canvas.hidden=true;this.poster.hidden=!this.poster.hasAttribute('src');this.disable('Clip could not be decoded; written description remains available.');}}).finally(()=>{this.pending=false;if(this.requested||epoch===this.epoch&&!this.playing&&this.index&&this.frame!==Math.min(this.index.frames.length-1,Math.floor(this.position*this.index.rate/(1000*this.index.scale))))this.draw();});
 }
}
