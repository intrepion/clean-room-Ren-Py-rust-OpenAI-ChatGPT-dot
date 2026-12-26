import { execFileSync } from 'node:child_process';
import {buildProject} from '../../examples/winter-signal/build-project.mjs';
import {buildBundle} from '../../examples/tide-archive/build-bundle.mjs';
import { mkdir, copyFile, rm, writeFile, readFile } from 'node:fs/promises';
execFileSync('cargo', ['build','--locked','--release','--target','wasm32-unknown-unknown','-p','storyloom-wasm','--no-default-features'], {cwd:'..',stdio:'inherit'});
await mkdir('public/generated',{recursive:true});
await copyFile('../target/wasm32-unknown-unknown/release/storyloom_wasm.wasm','public/generated/runtime.wasm');
execFileSync('cargo', ['build','--locked','--release','--target','wasm32-unknown-unknown','-p','storyloom-wasm'], {cwd:'..',stdio:'inherit'});
await copyFile('../target/wasm32-unknown-unknown/release/storyloom_wasm.wasm','public/generated/runtime-script.wasm');
for(const name of ['runtime.wasm','runtime-script.wasm']){const bytes=await readFile('public/generated/'+name);const module=new WebAssembly.Module(bytes);if(WebAssembly.Module.imports(module).length)throw Error(name+' has unexpected host imports');}
await copyFile('../examples/glass-lantern-stage.loom','public/generated/sample.loom');
// Only the public workbench build includes the original full-length sample.
const winter='public/generated/winter-signal.json';
const tide='public/generated/tide-archive.slb';
if(process.env.STORYLOOM_GAME){await rm(winter,{force:true});await rm(tide,{force:true});}
else {await writeFile(winter,buildProject());await writeFile(tide,buildBundle());}
