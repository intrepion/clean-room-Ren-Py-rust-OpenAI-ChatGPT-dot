import { execFileSync } from 'node:child_process';
import {buildProject} from '../../examples/winter-signal/build-project.mjs';
import {buildBundle} from '../../examples/tide-archive/build-bundle.mjs';
import {buildProject as buildSeat} from '../../examples/a-seat-in-the-dark/build-project.mjs';
import {buildProject as buildTable} from '../../examples/a-place-at-the-table/build-project.mjs';
import {buildProject as buildHorror} from '../../examples/the-quiet-floor/build-project.mjs';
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
const seat='public/generated/a-seat-in-the-dark.json';
const table='public/generated/a-place-at-the-table.json';
const horror='public/generated/the-quiet-floor.json';
if(process.env.STORYLOOM_GAME){await rm(winter,{force:true});await rm(tide,{force:true});await rm(seat,{force:true});await rm(table,{force:true});await rm(horror,{force:true});}
else {await writeFile(winter,buildProject());await writeFile(tide,buildBundle());await writeFile(seat,buildSeat());await writeFile(table,buildTable());await writeFile(horror,buildHorror());}
