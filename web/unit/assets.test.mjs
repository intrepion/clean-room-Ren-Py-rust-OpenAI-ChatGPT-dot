import test from 'node:test';
import assert from 'node:assert/strict';
import {encodeBytes,decodePng,readAssets,ASSET_LIMIT} from '../src/lib/assets.ts';
function header(w=16,h=16){
 const bytes=new Uint8Array(33);
 bytes.set([137,80,78,71,13,10,26,10,0,0,0,13,73,72,68,82]);
 new DataView(bytes.buffer).setUint32(16,w);new DataView(bytes.buffer).setUint32(20,h);
 return bytes;
}
const sample={kind:'background',id:'harbor',pose:'',data:encodeBytes(header())};
test('bounded PNG header and canonical base64',()=>{
 assert.deepEqual(decodePng(sample.data),header());
 for(const bytes of [new Uint8Array(20),header(0,1),header(2049,1),header(1,2049)]){
  assert.throws(()=>decodePng(encodeBytes(bytes)));
 }
 const tooBig=new Uint8Array(ASSET_LIMIT+1);tooBig.set(header());
 assert.throws(()=>decodePng(encodeBytes(tooBig)));
 assert.throws(()=>decodePng('invalid!'));
 assert.throws(()=>decodePng(sample.data+'='));
});
test('normalizes asset order and rejects ambiguous or excessive maps',()=>{
 const sprite={kind:'sprite',id:'mira',pose:'smile',data:sample.data};
 assert.deepEqual(readAssets(undefined),[]);
 assert.deepEqual(readAssets([sprite,sample]),[sample,sprite]);
 for(const input of [null,{},Array(17).fill(sample),[sample,sample],[{...sample,id:'../private'}],[{...sample,kind:'url'}],[{...sample,pose:'unexpected'}],[{...sprite,pose:''}],[{...sample,data:4}]]){
  assert.throws(()=>readAssets(input));
 }
 const large=new Uint8Array(ASSET_LIMIT);large.set(header());
 const data=encodeBytes(large);
 assert.throws(()=>readAssets([0,1,2].map(i=>({...sample,id:'bg'+i,data}))));
});

test('animated PNG control chunk is explicitly rejected',()=>{
 const prefix=header();
 const control=new Uint8Array(20);control.set([0,0,0,8,97,99,84,76]);
 const bytes=new Uint8Array(prefix.length+control.length);bytes.set(prefix);bytes.set(control,prefix.length);
 assert.throws(()=>decodePng(encodeBytes(bytes)),/Animated PNG/);
});
