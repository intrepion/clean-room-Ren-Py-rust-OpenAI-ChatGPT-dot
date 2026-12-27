import {test} from 'node:test';
import assert from 'node:assert/strict';
import {emptyProfile,readProfile,mergeProfile,readKey,readGallery,unlockedEntries} from '../src/lib/player-profile.ts';
test('seen is exact and separate from unlocked profile',()=>{
 const a=readKey('first','Mira','Hello.'),b=readKey('first','Mira','Hello!');
 const initial=emptyProfile(),p=mergeProfile(initial,[a,a],['ending','ending','!bad']);
 assert.deepEqual(p,{seen:[a],unlocked:['ending']});assert.deepEqual(initial,emptyProfile());
 assert(!p.seen.includes(b));assert.deepEqual(readProfile(JSON.stringify(p)),p);
 assert.deepEqual(readProfile('bad'),emptyProfile());
 assert.deepEqual(mergeProfile(p,[],['other']).unlocked,['ending','other']);
});
test('gallery unlocks require exact yes-valued variable and reject duplicate/bad metadata',()=>{
 const e={id:'end',title:'A new day',description:'Morning',background:'dawn',unlock:'unlock_end'};
 const gallery=readGallery([e]);
 assert.deepEqual(unlockedEntries(gallery,'S\tMira\nV\tunlock_end\tyes'),['end']);
 assert.deepEqual(unlockedEntries(gallery,'V\tunlock_end\tno\nV\tunlock_end_other\tyes'),[]);
 assert.throws(()=>readGallery([e,e]));assert.throws(()=>readGallery([{...e,unlock:'other'}]));
});
test('bounded profile ignores oversized entries and malformed storage',()=>{
 assert.deepEqual(mergeProfile(emptyProfile(),['x'.repeat(8193)],['x'.repeat(65)]),emptyProfile());
 assert.deepEqual(readProfile(JSON.stringify({seen:[],unlocked:null})),emptyProfile());
 assert.equal(mergeProfile(emptyProfile(),Array.from({length:9000},(_,i)=>String(i)),[]).seen.length,8192);
});
