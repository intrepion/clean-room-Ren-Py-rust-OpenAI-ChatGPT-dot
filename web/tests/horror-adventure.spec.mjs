import {test,expect} from '@playwright/test';
const standalone=Boolean(process.env.STORYLOOM_HORROR_EXPORT);
const stage=p=>p.locator('#stage');
const line=p=>p.locator('#line');
const music=p=>p.locator('#music-audio');
const sound=p=>p.locator('#sound-audio');
const voice=p=>p.locator('#voice-audio');
async function observe(p,cues){
 for(const [key,el] of [['music',music(p)],['sound',sound(p)],['voice',voice(p)]]){
  const id=await el.getAttribute('data-asset');if(id)cues[key].add(id);
 }
}
async function advanceTo(p,predicate,cues){
 for(let i=0;i<260;i++){
  await observe(p,cues);
  if(await predicate())return;
  if(await p.locator('#next').isVisible())await p.locator('#next').click();
  else if(await p.locator('[data-ui-advance]').isVisible())await p.locator('[data-ui-advance]').click();
  else throw Error('Unexpected choice at '+await stage(p).getAttribute('data-story-scene')+': '+await line(p).textContent());
 }
 throw Error('Interaction not reached: '+await line(p).textContent());
}
async function scene(p,name,cues){await advanceTo(p,async()=>await stage(p).getAttribute('data-story-scene')===name,cues);}
async function choice(p,label,cues){
 const b=p.getByRole('button',{name:label,exact:true});
 await advanceTo(p,()=>b.isVisible(),cues);await b.click();await observe(p,cues);
}
async function enter(p,label,text){
 const input=p.getByLabel(label,{exact:true});await expect(input).toBeVisible();
 await input.fill(text);await input.press('Enter');
}
async function finish(p,cues){await advanceTo(p,async()=>await p.locator('#speaker').textContent()==='THE END',cues);}
async function threshold(p,cues,companion,plan){
 await choice(p,'Ask '+companion+' to stay beside you',cues);
 await scene(p,'final_first',cues);
 // Advance to the actual first authored match, not just the scene's first line.
 await advanceTo(p,()=>p.locator('.match-token').isVisible(),cues);
 await expect(p.locator('.match-token')).toHaveText('Unnamed 314 record');
 await p.locator('.match-token').dragTo(p.getByRole('button',{name:'A record with no identified resident',exact:true}));
 await expect(stage(p)).toHaveAttribute('data-story-scene','final_right1');
 await advanceTo(p,()=>p.getByLabel('Choose a category for a confirmed witness',{exact:true}).isVisible(),cues);
 await enter(p,'Choose a category for a confirmed witness','Present');
 await expect(stage(p)).toHaveAttribute('data-story-scene','final_right2');
 await choice(p,'Toward reception',cues);
 await expect(stage(p)).toHaveAttribute('data-story-scene','final_right3');
 await choice(p,plan,cues);
 await finish(p,cues);
}
test('The Quiet Floor: interlocked night duties, typed/matched/hotspot puzzles, mood audio, offline alternate endings and isolated gallery replay',async({page,context})=>{
 test.setTimeout(240000);
 const cues={music:new Set(),sound:new Set(),voice:new Set()};
 await page.goto(standalone?'./':'./samples/the-quiet-floor/');
 const begin=page.getByRole('button',{name:'Clock in for the first night',exact:true});
 await expect(begin).toBeVisible();
 await expect(page.locator('#offline')).toHaveText('Offline ready');
 await expect.poll(()=>page.evaluate(()=>Boolean(navigator.serviceWorker.controller)),{timeout:30000}).toBe(true);
 await expect(music(page)).not.toHaveAttribute('data-asset','arrival');
 await page.locator('#audio-panel summary').click();await page.locator('#audio-toggle').click();
 await expect(music(page)).toHaveAttribute('data-asset','arrival');
 await expect.poll(()=>music(page).evaluate(e=>Number.isFinite(e.duration)&&e.duration>0)).toBe(true);
 await choice(page,'Clock in for the first night',cues);
 await choice(page,'Check the old register',cues);
 await expect(music(page)).toHaveAttribute('data-asset','quiet');
 await expect.poll(()=>page.locator('.custom-sprite:not([hidden])').first().evaluate(img=>img.naturalWidth)).toBeGreaterThan(0);
 await choice(page,'Original lower line: 314',cues);
 await expect(stage(page)).toHaveAttribute('data-story-scene','iris_n1_right');
 await advanceTo(page,()=>page.locator('.match-token').isVisible(),cues);
 await expect(page.locator('.match-token')).toHaveText('Carbon slip: Bell, 9 May');
 await page.locator('.match-token').dragTo(page.getByRole('button',{name:'212',exact:true}));
 await expect(stage(page)).toHaveAttribute('data-story-scene','iris_n1_right2');
 await choice(page,'Tell Iris about your mother.',cues);
 await choice(page,'Make the spare register copy.',cues);
 await scene(page,'second_schedule',cues);
 await expect(page.locator('[data-widget=notes-night]')).toHaveText('Night 2 · 11 PM');
 await page.locator('#save-slots summary').click();
 await page.getByRole('button',{name:'Save to Slot 1',exact:true}).click();
 await expect(page.locator('#slot-status')).toHaveText('Slot 1 saved on this device.');
 await choice(page,'Listen to the exchange with Jonah',cues);
 await choice(page,'The first voice',cues);
 await expect(stage(page)).toHaveAttribute('data-story-scene','jonah_n2_right');
 await advanceTo(page,()=>page.getByLabel('Classification of the changed sample',{exact:true}).isVisible(),cues);
 await enter(page,'Classification of the changed sample','Reply');
 await expect(stage(page)).toHaveAttribute('data-story-scene','jonah_n2_right2');
 await choice(page,'Offer to find him if the telephone calls again.',cues);
 await threshold(page,cues,'Jonah','Take the record outside');
 await expect(stage(page)).toHaveAttribute('data-story-scene','ending_witness');
 expect([...cues.music].sort()).toEqual(['arrival','dawn','quiet','threshold','unease']);
 expect(cues.sound.has('ring')).toBe(true);
 expect(cues.sound.has('click')).toBe(true);
 expect(cues.voice.has('low')).toBe(true);
 expect(cues.voice.has('breath')).toBe(true);
 await page.locator('#gallery-panel summary').click();
 await expect(page.locator('#gallery-status')).toHaveText('1 of 10 memories unlocked.');
 await expect(page.getByRole('button',{name:'Replay The witness statement',exact:true})).toBeVisible();
 await page.getByRole('button',{name:'Save to Slot 2',exact:true}).click();
 await expect(page.locator('#slot-status')).toHaveText('Slot 2 saved on this device.');
 // Same saved night, entirely different second-duty route and ending, without network.
 await context.setOffline(true);await page.reload();
 await page.locator('#save-slots summary').click();
 await page.getByRole('button',{name:'Load Slot 1',exact:true}).click();
 await expect(stage(page)).toHaveAttribute('data-story-scene','second_schedule');
 await choice(page,'Return to the register with Iris',cues);
 await advanceTo(page,()=>page.locator('.match-token').isVisible(),cues);
 await page.getByRole('button',{name:'Room number 314',exact:true}).focus();await page.keyboard.press('Enter');
 await expect(stage(page)).toHaveAttribute('data-story-scene','iris_n2_right');
 await advanceTo(page,()=>page.getByLabel('Category',{exact:true}).isVisible(),cues);
 await enter(page,'Category','Relations');
 await choice(page,'Offer to stay and listen with her, without answering the voice.',cues);
 await scene(page,'iris_memory',cues);
 await threshold(page,cues,'Iris','Stay at the threshold and close the door');
 await expect(stage(page)).toHaveAttribute('data-story-scene','closed_epilogue');
 await page.locator('#gallery-panel summary').click();
 await expect(page.locator('#gallery-status')).toHaveText('3 of 10 memories unlocked.');
 await expect(page.getByRole('button',{name:"Replay Ada's photograph",exact:true})).toBeVisible();
 await expect(page.getByRole('button',{name:'Replay The door closes',exact:true})).toBeVisible();
 await page.getByRole('button',{name:'Replay The witness statement',exact:true}).click();
 await expect(page.locator('#replay-banner')).toBeVisible();
 await expect(stage(page)).toHaveAttribute('data-story-scene','ending_witness');
 await page.locator('#return-from-replay').click();
 await expect(stage(page)).toHaveAttribute('data-story-scene','closed_epilogue');
 await page.getByRole('button',{name:'Load Slot 2',exact:true}).click();
 await expect(stage(page)).toHaveAttribute('data-story-scene','ending_witness');
 await expect(page.locator('#speaker')).toHaveText('THE END');
});
