// Assemble original, checked-in sources and media. No additional packages.
import {readdirSync, readFileSync, writeFileSync, mkdirSync} from 'node:fs';
import {dirname, join, resolve} from 'node:path';
import {fileURLToPath, pathToFileURL} from 'node:url';
const root=dirname(fileURLToPath(import.meta.url));
export function buildProject(){
  const files=readdirSync(root).filter(name=>name.endsWith('.loom')).sort().map(name=>({
    name,source:readFileSync(join(root,name),'utf8').replace(/\r\n?/g,'\n')
  }));
  const assets=readdirSync(join(root,'media')).sort().map(name=>{
    const stem=name.replace(/\.(png|wav)$/,'');
    let kind,id,pose='';
    if(name.endsWith('.wav')){kind='audio';id=stem;}
    else if(name.endsWith('.png')&&stem.includes('-')){kind='sprite';[id,pose]=stem.split('-');}
    else if(name.endsWith('.png')){kind='background';id=stem;}
    else throw Error('Unexpected sample media: '+name);
    return {kind,id,pose,data:readFileSync(join(root,'media',name)).toString('base64')};
  }).sort((a,b)=>{
    const x=[a.kind,a.id,a.pose].join('|'),y=[b.kind,b.id,b.pose].join('|');
    return x<y?-1:x>y?1:0;
  });
  // Validate the authored gallery against actual script and bundled backgrounds.
  // The host owns persistent profile data; a portable story checkpoint does not.
  const source=files.map(file=>file.source).join('\n');
  const scenes=new Map(source.split(/^scene /m).slice(1).map(block=>{
    const [header,...lines]=block.split('\n');
    const [id,background]=header.split('|');
    return [id,{background,lines}];
  }));
  const declared=JSON.parse(readFileSync(join(root,'gallery.json'),'utf8'));
  const ids=new Set();
  for(const entry of declared){
    const scene=scenes.get(entry.scene);
    if(!/^[a-z][a-z0-9_]{0,63}$/.test(entry.id)||ids.has(entry.id)||
       entry.unlock!=='unlock_'+entry.id||!entry.title||!entry.description||
       !scene||scene.background!==entry.background||
       !assets.some(a=>a.kind==='background'&&a.id===entry.background))throw Error('Invalid gallery entry: '+entry.id);
    const unlock=scene.lines.indexOf('set '+entry.unlock+'|yes');
    const dialogue=scene.lines.findIndex(line=>line.startsWith('say '));
    if(unlock===-1||dialogue===-1||unlock>=dialogue)throw Error('Gallery unlock must precede entry dialogue: '+entry.id);
    ids.add(entry.id);
  }
  const authored=[...source.matchAll(/^set unlock_([a-z0-9_]+)\|yes$/gm)].map(m=>m[1]);
  if(authored.length!==ids.size||authored.some(id=>!ids.has(id)))throw Error('Unmapped gallery unlock');
  const payload=Buffer.from(JSON.stringify({format:'storyloom-project-v3',title:'A Place at the Table',
    files,activeFile:files[0].name,assets,gallery:declared})+'\n','utf8');
  if(payload.length>4*1024*1024)throw Error('Project exceeds portable limit');
  return payload;
}
if(process.argv[1] && import.meta.url===pathToFileURL(resolve(process.argv[1])).href){
  if(process.argv.length>3)throw Error('Usage: node build-project.mjs [OUTPUT.json]');
  const data=buildProject();
  if(process.argv[2]){mkdirSync(dirname(resolve(process.argv[2])),{recursive:true});writeFileSync(process.argv[2],data);}
  else process.stdout.write(data);
}
