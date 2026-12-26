// Original grid mesh rendering. Rust computes all time/point interpolation.
import {assetUrl,type PlayableAsset} from './assets';
type Point=[number,number];
export type RigMesh={slot:string;rig:string;layer:string;character:string;pose:string;cols:number;rows:number;opacity:number;points:Point[]};
export function parseRigWire(wire:string):{duration:number;meshes:RigMesh[]}{
 const [head,...rows]=wire.split('\n');
 return {duration:Number(head),meshes:rows.filter(Boolean).map(row=>{
  const [slot,rig,layer,character,pose,c,r,o,...points]=row.split('|');
  return {slot,rig,layer,character,pose,cols:Number(c),rows:Number(r),opacity:Number(o),points:points.map(p=>p.split(',').map(Number) as Point)};
 })};
}
function texturedTriangle(ctx:CanvasRenderingContext2D,img:HTMLImageElement,s:Point[],d:Point[]){
 const [u,v]=s[0],[u1,v1]=s[1],[u2,v2]=s[2],[x,y]=d[0],[x1,y1]=d[1],[x2,y2]=d[2];
 const det=(u1-u)*(v2-v)-(u2-u)*(v1-v);
 if(!det)return;
 const a=((x1-x)*(v2-v)-(x2-x)*(v1-v))/det,b=((y1-y)*(v2-v)-(y2-y)*(v1-v))/det;
 const c=((u1-u)*(x2-x)-(u2-u)*(x1-x))/det,e=((u1-u)*(y2-y)-(u2-u)*(y1-y))/det;
 ctx.save();ctx.beginPath();ctx.moveTo(x,y);ctx.lineTo(x1,y1);ctx.lineTo(x2,y2);ctx.closePath();ctx.clip();
 ctx.transform(a,b,c,e,x-a*u-c*v,y-b*u-e*v);ctx.drawImage(img,0,0);ctx.restore();
}
export class RigCanvas{
 private settled:RigMesh[]=[];private current:RigMesh[]=[];
 private images=new Map<string,HTMLImageElement>();
 private assetKeys=new Map<string,string>();
 private raf=0;private generation=0;
 private motion=matchMedia('(prefers-reduced-motion: reduce)');
 constructor(private canvas:HTMLCanvasElement){
  new ResizeObserver(()=>this.draw()).observe(canvas.parentElement!);
  this.motion.addEventListener('change',()=>{if(this.motion.matches)this.settle();});
  document.addEventListener('visibilitychange',()=>{if(document.hidden)this.settle();});
 }
 private settle(){cancelAnimationFrame(this.raf);this.raf=0;this.current=this.settled;this.canvas.dataset.animating='false';this.draw();}
 update(wire:string,assets:PlayableAsset[],forward:boolean,sample:(ms:number)=>string){
  cancelAnimationFrame(this.raf);this.raf=0;this.generation++;
  const generation=this.generation,{duration,meshes}=parseRigWire(wire);
  this.settled=meshes;this.current=meshes;this.assetKeys.clear();const used=new Set<string>();
  for(const mesh of meshes){
   const key=mesh.character+'|'+mesh.pose;
   const asset=assets.find(a=>a.kind==='sprite'&&a.id===mesh.character&&a.pose===mesh.pose);
   if(!asset)continue;
   const url=assetUrl(asset,'image/png');this.assetKeys.set(key,url);used.add(url);
   if(!this.images.has(url)){
    const image=new Image();this.images.set(url,image);image.src=url;
    void image.decode().then(()=>{if(this.images.get(url)===image)this.draw();}).catch(()=>{});
   }
  }
  for(const k of this.images.keys())if(!used.has(k))this.images.delete(k);
  this.canvas.hidden=!meshes.length;this.canvas.setAttribute('aria-label',Array.from(new Set(meshes.map(m=>m.rig))).join(', ')||'');
  if(!meshes.length||!forward||!duration||this.motion.matches||document.hidden){this.settle();return;}
  const start=performance.now();this.canvas.dataset.animating='true';
  this.current=parseRigWire(sample(0)).meshes;this.draw();
  const tick=(now:number)=>{
   if(generation!==this.generation)return;
   const elapsed=Math.max(0,Math.floor(now-start));
   if(elapsed>=duration){this.settle();return;}
   this.current=parseRigWire(sample(elapsed)).meshes;this.draw();this.raf=requestAnimationFrame(tick);
  };
  this.raf=requestAnimationFrame(tick);
 }
 private draw(){
  if(!this.current.length||this.canvas.hidden)return;
  const dpr=Math.min(2,devicePixelRatio),w=Math.max(1,Math.round(this.canvas.clientWidth*dpr)),h=Math.max(1,Math.round(this.canvas.clientHeight*dpr));
  if(this.canvas.width!==w||this.canvas.height!==h){this.canvas.width=w;this.canvas.height=h;}
  const ctx=this.canvas.getContext('2d');if(!ctx)return;ctx.clearRect(0,0,w,h);
  for(const m of this.current){
   const image=this.images.get(this.assetKeys.get(m.character+'|'+m.pose)||'');
   const iw=image?.naturalWidth||0,ih=image?.naturalHeight||0;
   ctx.globalAlpha=m.opacity/1000;
   const point=(i:number):Point=>[m.points[i][0]*w/1000,m.points[i][1]*h/1000];
   const uv=(i:number):Point=>[(i%(m.cols+1))*iw/m.cols,Math.floor(i/(m.cols+1))*ih/m.rows];
   const triangle=(ids:number[])=>{
    const d=ids.map(point);
    if(image){if(iw&&ih)texturedTriangle(ctx,image,ids.map(uv),d);}
    else{ctx.beginPath();ctx.moveTo(...d[0]);ctx.lineTo(...d[1]);ctx.lineTo(...d[2]);ctx.closePath();ctx.fillStyle=m.layer==='face'?'#d9b888':'#709a9d';ctx.fill();}
   };
   for(let y=0;y<m.rows;y++)for(let x=0;x<m.cols;x++){
    const i=y*(m.cols+1)+x,j=i+m.cols+1;triangle([i,i+1,j+1]);triangle([i,j+1,j]);
   }
  }
  ctx.globalAlpha=1;
 }
}
