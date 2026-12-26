// Assemble original media, content addressed and deduplicated, without packages.
import {readdirSync, readFileSync, writeFileSync, mkdirSync} from 'node:fs';
import {dirname,join,resolve} from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
import {createHash} from 'node:crypto';
const root=dirname(fileURLToPath(import.meta.url));
export function buildBundle(){
 const files=readdirSync(root).filter(n=>n.endsWith('.loom')).sort().map(name=>({name,source:readFileSync(join(root,name),'utf8').replace(/\r\n?/g,'\n')}));
 const blobs=new Map(),assets=[];
 for(const name of readdirSync(join(root,'media')).sort()){
  const data=readFileSync(join(root,'media',name)),sha256=createHash('sha256').update(data).digest('hex');
  let kind,id,pose='';const stem=name.replace(/\.(png|wav|avi)$/,'');
  if(name.endsWith('.wav')){kind='audio';id=stem;}
  else if(name.endsWith('.avi')){kind='video';id=stem;}
  else if(name.endsWith('.png')&&stem.includes('-')){kind='sprite';[id,pose]=stem.split('-');}
  else if(name.endsWith('.png')){kind='background';id=stem;}
  else throw Error('Unknown asset '+name);
  blobs.set(sha256,data);assets.push({kind,id,pose,sha256});
 }
 const manifest=Buffer.from(JSON.stringify({format:'storyloom-media-v1',project:{format:'storyloom-project-v2',title:'The Tide Archive',activeFile:files[0].name,files},blobs:Array.from(blobs,([sha256,data])=>({sha256,size:data.length})),assets}));
 const header=Buffer.alloc(8);header.write('SLB1');header.writeUInt32BE(manifest.length,4);
 const result=Buffer.concat([header,manifest,...blobs.values()]);
 if(result.length>256*1024*1024||manifest.length>1024*1024)throw Error('Bundle too large');
 return result;
}
if(process.argv[1]&&import.meta.url===pathToFileURL(resolve(process.argv[1])).href){
 const b=buildBundle();if(process.argv[2]){mkdirSync(dirname(resolve(process.argv[2])),{recursive:true});writeFileSync(process.argv[2],b);}else process.stdout.write(b);
}
