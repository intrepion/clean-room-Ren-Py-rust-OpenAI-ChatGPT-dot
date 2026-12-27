import {test,expect} from '@playwright/test';
const standalone=Boolean(process.env.STORYLOOM_TABLE_EXPORT);
const stage=p=>p.locator('#stage');
const line=p=>p.locator('#line');
const music=p=>p.locator('#music-audio');
const sound=p=>p.locator('#sound-audio');
const voice=p=>p.locator('#voice-audio');
async function observe(p,cues){
 for(const [key,el] of [['music',music(p)],['sound',sound(p)],['voice',voice(p)]]){
  const id=await el.getAttribute('data-asset');
  if(id)cues[key].add(id);
 }
}
async function advanceTo(p,predicate,cues){
 for(let i=0;i<220;i++){
  await observe(p,cues);
  if(await predicate())return;
  if(await p.locator('#next').isVisible())await p.locator('#next').click();
  else if(await p.locator('[data-ui-advance]').isVisible())await p.locator('[data-ui-advance]').click();
  else throw new Error('Unexpected choice at '+await stage(p).getAttribute('data-story-scene')+': '+await line(p).textContent());
 }
 throw new Error('Expected interaction not reached: '+await line(p).textContent());
}
async function scene(p,name,cues){await advanceTo(p,async()=>await stage(p).getAttribute('data-story-scene')===name,cues);}
async function choice(p,label,cues){
 const b=p.getByRole('button',{name:label,exact:true});
 await advanceTo(p,()=>b.isVisible(),cues);await b.click();await observe(p,cues);
}
async function finish(p,cues){await advanceTo(p,async()=>await p.locator('#speaker').textContent()==='THE END',cues);}
test('A Place at the Table: schedule, relationship, real matching game, mood audio and offline progression',async({page,context})=>{
 test.setTimeout(180000);
 const cues={music:new Set(),sound:new Set(),voice:new Set()};
 await page.goto(standalone?'./':'./samples/a-place-at-the-table/');
 const begin=page.getByRole('button',{name:'Begin on Friday morning',exact:true});
 await expect(begin).toBeVisible();
 await expect(page.locator('#offline')).toHaveText('Offline ready');
 await expect.poll(()=>page.evaluate(()=>Boolean(navigator.serviceWorker.controller)),{timeout:30000}).toBe(true);
 await expect(music(page)).not.toHaveAttribute('data-asset','morning');
 await page.locator('#audio-panel summary').click();
 await page.locator('#audio-toggle').click();
 await expect(music(page)).toHaveAttribute('data-asset','morning');
 await expect.poll(()=>music(page).evaluate(e=>Number.isFinite(e.duration)&&e.duration>0),{timeout:10000}).toBe(true);
 await choice(page,'Begin on Friday morning',cues);
 await choice(page,'Help Teo prepare the kitchen',cues);
 await expect(music(page)).toHaveAttribute('data-asset','quiet');
 await scene(page,'teo_game1',cues);
 await expect(music(page)).toHaveAttribute('data-asset','busy');
 await page.locator('[data-widget=six] button').click();
 await expect(sound(page)).toHaveAttribute('data-asset','chime');
 await choice(page,'Start at 10:30',cues);
 await scene(page,'saturday_schedule',cues);
 await expect(page.locator('[data-widget=notes-date]')).toHaveText('Day 2 · Saturday');
 await choice(page,'Set the table with Teo',cues);
 await choice(page,"Yes, I'd really like to go.",cues);
 await scene(page,'teo_day2_game',cues);
 await page.locator('[data-widget=right] button').click();
 await scene(page,'teo_day2_game2',cues);
 await expect(page.locator('.match-token')).toHaveText('Rolls');
 await page.locator('#save-slots summary').click();
 await page.getByRole('button',{name:'Save to Slot 1',exact:true}).click();
 await expect(page.locator('#slot-status')).toHaveText('Slot 1 saved on this device.');
 await page.locator('.match-token').dragTo(page.getByRole('button',{name:'Blue basket',exact:true}));
 await expect(stage(page)).toHaveAttribute('data-story-scene','teo_day2_good2');
 await choice(page,'Walk home with Teo',cues);
 await choice(page,"Ask if he'd like a walk and lunch, as a date.",cues);
 await finish(page,cues);
 expect([...cues.music].sort()).toEqual(['busy','evening','morning','quiet']);
 expect(cues.sound.has('chime')).toBe(true);
 expect(cues.voice.has('pleased')).toBe(true);
 await page.locator('#gallery-panel summary').click();
 await expect(page.locator('#gallery-status')).toHaveText('1 of 7 memories unlocked.');
 await expect(page.getByRole('button',{name:'Replay Lunch, not work',exact:true})).toBeVisible();
 await page.getByRole('button',{name:'Save to Slot 2',exact:true}).click();
 await expect(page.locator('#slot-status')).toHaveText('Slot 2 saved on this device.');
 await context.setOffline(true);await page.reload();
 await page.locator('#save-slots summary').click();
 await page.getByRole('button',{name:'Load Slot 1',exact:true}).click();
 await expect(stage(page)).toHaveAttribute('data-story-scene','teo_day2_game2');
 // The equivalent keyboard/click action takes a different outcome.
 await page.getByRole('button',{name:'Yellow bowl',exact:true}).focus();await page.keyboard.press('Enter');
 await expect(stage(page)).toHaveAttribute('data-story-scene','teo_day2_bad2');
 await choice(page,'Take your own time',cues);
 await finish(page,cues);
 await page.locator('#gallery-panel summary').click();
 await expect(page.locator('#gallery-status')).toHaveText('2 of 7 memories unlocked.');
 await expect(page.getByRole('button',{name:'Replay There will be more Saturdays',exact:true})).toBeVisible();
 await page.getByRole('button',{name:'Replay Lunch, not work',exact:true}).click();
 await expect(page.locator('#replay-banner')).toBeVisible();
 await expect(stage(page)).toHaveAttribute('data-story-scene','teo_date');
 await page.locator('#return-from-replay').click();
 await expect(stage(page)).toHaveAttribute('data-story-scene','solo_end');
 await page.getByRole('button',{name:'Load Slot 2',exact:true}).click();
 await expect(page.locator('#speaker')).toHaveText('THE END');
 await expect(stage(page)).toHaveAttribute('data-story-scene','teo_date');
});
