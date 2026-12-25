import { execFileSync } from 'node:child_process';
import { mkdir, copyFile } from 'node:fs/promises';
execFileSync('cargo', ['build','--locked','--release','--target','wasm32-unknown-unknown','-p','storyloom-wasm'], {cwd:'..',stdio:'inherit'});
await mkdir('public/generated',{recursive:true});
await copyFile('../target/wasm32-unknown-unknown/release/storyloom_wasm.wasm','public/generated/runtime.wasm');
await copyFile('../examples/glass-lantern-stage.loom','public/generated/sample.loom');
