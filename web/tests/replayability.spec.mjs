import {test,expect} from '@playwright/test';
const line=p=>p.locator('#line');
const slot=p=>p.locator('#slot-status');
async function offlineReady(page){
 await expect(page.locator('#offline')).toHaveText('Offline ready');
 await expect.poll(()=>page.evaluate(()=>Boolean(navigator.serviceWorker.controller)),{timeout:30000}).toBe(true);
}
test('independent Tide Archive slots survive offline reopen and quick/auto remain separate',async({page,context})=>{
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
