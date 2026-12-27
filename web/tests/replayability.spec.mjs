import {test,expect} from '@playwright/test';
const line=p=>p.locator('#line');
const slot=p=>p.locator('#slot-status');
async function offlineReady(page){
 await expect(page.locator('#offline')).toHaveText('Offline ready');
 await expect.poll(()=>page.evaluate(()=>Boolean(navigator.serviceWorker.controller)),{timeout:30000}).toBe(true);
}
test('independent Tide Archive slots survive offline reopen and quick/auto remain separate',async({page,context})=>{
 test.skip(Boolean(process.env.STORYLOOM_SEAT_EXPORT),'Tide is deliberately absent from the standalone Seat export.');
 await page.goto('./samples/tide-archive/');await expect(page.locator('#next')).toBeEnabled();
 await offlineReady(page);
 const first=await line(page).textContent();
 await page.locator('#save-slots summary').click();
 await page.getByRole('button',{name:'Save to Slot 1',exact:true}).click();
 await expect(slot(page)).toHaveText('Slot 1 saved on this device.');
 await page.locator('#autosave').check();
 for(let i=0;i<50;i++){
  if(await page.getByRole('button',{name:'Take a spare seal.',exact:true}).isVisible())break;
  if(await page.locator('[data-ui-advance]').isVisible())await page.locator('[data-ui-advance]').click();
  else if(await page.locator('#next').isVisible())await page.locator('#next').click();
  else break;
 }
 await page.getByRole('button',{name:'Take a wax sleeve.',exact:true}).click();
 const second=await line(page).textContent();expect(second).not.toEqual(first);
 await page.getByRole('button',{name:'Save to Slot 2',exact:true}).click();
 await expect(slot(page)).toHaveText('Slot 2 saved on this device.');
 await page.locator('#next').click();const third=await line(page).textContent();
 await page.locator('#quick-save').click();await expect(slot(page)).toHaveText('Quick save saved on this device.');
 await page.locator('#next').click();const fourth=await line(page).textContent();
 // Flush pending autosave through an independent explicit save.
 await page.locator('#quick-save').click();await expect(slot(page)).toHaveText('Quick save saved on this device.');
 await page.locator('#save-slots summary').click();
 await context.setOffline(true);await page.reload();
 await expect(line(page)).toHaveText(first);
 await page.locator('#save-slots summary').click();
 await page.getByRole('button',{name:'Load Slot 1',exact:true}).click();await expect(line(page)).toHaveText(first);
 await page.getByRole('button',{name:'Load Slot 2',exact:true}).click();await expect(line(page)).toHaveText(second);
 await page.locator('#quick-load').click();await expect(line(page)).toHaveText(fourth);
 await page.getByRole('button',{name:'Load Autosave',exact:true}).click();await expect(line(page)).toHaveText(fourth);
 expect(third).not.toBe(fourth);
});
test('skip read stops at unread dialogue and choices; auto advance never selects a branch',async({page})=>{
 test.skip(Boolean(process.env.STORYLOOM_SEAT_EXPORT),'Workbench is deliberately absent from the standalone Seat export.');
 await page.goto('./');await expect(line(page)).toContainText('lighthouse has been dark');
 await page.locator('#skip-read').click();await expect(page.locator('#skip-read')).toHaveAttribute('aria-pressed','false');
 await page.locator('#next').click();await expect(line(page)).toContainText('tide is turning');
 await page.locator('#restart').click();await page.locator('#skip-read').click();
 await expect(line(page)).toContainText('tide is turning');await expect(page.locator('#skip-read')).toHaveAttribute('aria-pressed','false');
 await page.locator('#auto-forward').click();
 await expect(page.getByRole('button',{name:'Give Mira the letter'})).toBeVisible({timeout:10000});
 await expect(page.locator('#auto-forward')).toHaveAttribute('aria-pressed','false');
 await page.locator('#restart').click();await page.locator('#skip-read').click();
 await expect(page.getByRole('button',{name:'Give Mira the letter'})).toBeVisible();
 await expect(page.locator('#skip-read')).toHaveAttribute('aria-pressed','false');
});

async function chooseRoute(page,label){
 for(let i=0;i<150;i++){
  const choice=page.getByRole('button',{name:label,exact:true});
  if(await choice.isVisible()){await choice.click();return;}
  if(await page.locator('#next').isVisible())await page.locator('#next').click();
  else throw Error('Route stopped before '+label+': '+await line(page).textContent());
 }
 throw Error('Route never reached '+label);
}
async function finishRoute(page){
 for(let i=0;i<150;i++){
  if(await page.locator('#speaker').textContent()==='THE END')return;
  await page.locator('#next').click();
 }
 throw Error('Ending not reached');
}
const currentProfile=page=>page.evaluate(()=>JSON.parse(localStorage.getItem(document.body.dataset.base+'|profile|'+document.body.dataset.game)||'{"seen":[],"unlocked":[]}'));
const savedJournal=page=>page.evaluate(()=>JSON.parse(localStorage.getItem('storyloom-v1-save-'+document.body.dataset.game)).save);
async function saveLegacy(page){await page.locator('#save').click();await expect(page.locator('#notice')).toContainText('Saved playthrough');return savedJournal(page);}
test('A Seat in the Dark has different relationship routes, persistent memories and isolated scene replay',async({page,context})=>{
 test.setTimeout(90_000);
 await page.goto(process.env.STORYLOOM_SEAT_EXPORT?'./':'./samples/a-seat-in-the-dark/');
 await expect(page.getByRole('button',{name:'Go inside',exact:true})).toBeVisible();
 await offlineReady(page);
 await page.locator('#gallery-panel summary').click();
 await expect(page.locator('#gallery-status')).toHaveText('0 of 9 memories unlocked.');
 await expect(page.locator('#gallery-list')).not.toContainText('The spare chair');
 await page.locator('#save-slots summary').click();
 await chooseRoute(page,'Go inside');
 await chooseRoute(page,'Go upstairs with Mae.');
 await expect(page.locator('#stage')).toHaveAttribute('data-scene','booth');
 await chooseRoute(page,"Ask what she'd miss most about this place.");
 await chooseRoute(page,'Offer to ask Mum together, with no pressure.');
 await finishRoute(page);
 await expect(page.locator('#gallery-status')).toHaveText('2 of 9 memories unlocked.');
 await expect(page.locator('#gallery-list')).toContainText('The spare chair');
 await expect(page.locator('#gallery-list')).toContainText('The last reel');
 await page.getByRole('button',{name:'Save to Slot 1',exact:true}).click();
 await expect(slot(page)).toHaveText('Slot 1 saved on this device.');
 const first=await saveLegacy(page);
 await page.locator('#restart').click();
 await expect(page.locator('#gallery-status')).toHaveText('2 of 9 memories unlocked.');
 await chooseRoute(page,'Go inside');
 await chooseRoute(page,'Help Kiran outside.');
 await expect(page.locator('#stage')).toHaveAttribute('data-scene','courtyard');
 await chooseRoute(page,'Apologise for letting the friendship slip.');
 await chooseRoute(page,'Volunteer for the first film night, with a date and a job.');
 await finishRoute(page);
 await expect(page.locator('#gallery-status')).toHaveText('4 of 9 memories unlocked.');
 await page.getByRole('button',{name:'Save to Slot 2',exact:true}).click();
 await expect(slot(page)).toHaveText('Slot 2 saved on this device.');
 const second=await saveLegacy(page);expect(second).not.toEqual(first);
 await page.locator('#quick-save').click();await expect(slot(page)).toHaveText('Quick save saved on this device.');
 const profile=await currentProfile(page);
 expect([...profile.unlocked].sort()).toEqual(['last_reel','one_more_sunday','same_table','spare_chair']);
 await context.setOffline(true);await page.reload();await page.locator('#gallery-panel summary').click();
 await expect(page.locator('#gallery-status')).toHaveText('4 of 9 memories unlocked.');
 await page.locator('#save-slots summary').click();await page.getByRole('button',{name:'Load Slot 1',exact:true}).click();await expect(page.locator('#speaker')).toHaveText('THE END');
 expect(await saveLegacy(page)).toEqual(first);
 await page.getByRole('button',{name:'Replay The same table',exact:true}).click();
 await expect(page.locator('#replay-banner')).toBeVisible();await expect(line(page)).toContainText('Kiran fetches two mugs');
 await expect(page.locator('#quick-save')).toBeDisabled();await expect(page.locator('#back')).toBeDisabled();
 await page.locator('#next').click();await expect(line(page)).toContainText('old benches');
 await page.locator('#return-from-replay').click();await expect(page.locator('#replay-banner')).toBeHidden();await expect(page.locator('#speaker')).toHaveText('THE END');
 expect(await saveLegacy(page)).toEqual(first);
 expect(await currentProfile(page)).toEqual(profile);
 await page.locator('#quick-load').click();await expect(page.locator('#notice')).toContainText('Quick save restored');expect(await saveLegacy(page)).toEqual(second);
 await page.getByRole('button',{name:'Load Slot 2',exact:true}).click();await expect(page.locator('#notice')).toContainText('Slot 2 restored');expect(await saveLegacy(page)).toEqual(second);
 expect((await currentProfile(page)).unlocked.length).toBe(4);
});
