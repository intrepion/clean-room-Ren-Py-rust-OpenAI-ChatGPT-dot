import {test,expect} from '@playwright/test';

async function draft(page,source){
 await page.goto('./');await expect(page.locator('#next')).toBeEnabled();
 await page.getByText('Edit story script').click();await page.locator('#script').fill(source);
}
async function openIde(page){await page.getByText('Draft preview and debugger').click();}
async function preview(page){await page.locator('#ide-start').click();await expect(page.locator('#ide-status')).toContainText('Preview ready');}
test('isolated debugger steps, pauses at an exact multiline source location, rolls back and preserves player save',async({page})=>{
 await draft(page,'scene start|room\nset n|yes\nsay A|First\nsay A|Second\ngo branch');
 await page.locator('#add-file').click();await page.locator('#file-name').fill('branch.loom');await page.locator('#rename-file').click();
 await page.locator('#script').fill('# Branch\nscene branch|hall\nsay B|Third\nchoice Finish|done\nscene done|hall\nend');
 await page.locator('#next').click();await page.locator('#save').click();
 const playing=await page.locator('#line').textContent(),saved=await page.evaluate(()=>localStorage.getItem('storyloom-v1-save'));
 await openIde(page);await preview(page);
 await expect(page.locator('#ide-location')).toHaveText('start · story.loom:3');
 await expect(page.locator('#ide-variables')).toContainText('yes');
 await page.locator('#ide-breakpoint-file').selectOption('branch.loom');await page.locator('#ide-breakpoint-line').fill('3');
 await page.locator('#ide-add-breakpoint').click();
 await expect(page.locator('#ide-breakpoints')).toContainText('branch.loom:3');
 await page.locator('#ide-continue').click();await expect(page.locator('#ide-status')).toHaveText('Paused at breakpoint.');
 await expect(page.locator('#ide-location')).toHaveText('branch · branch.loom:3');
 await expect(page.locator('#ide-line')).toHaveText('Third');
 await page.locator('#ide-source').click();
 expect(await page.locator('#script').evaluate(el=>el.value.slice(el.selectionStart,el.selectionEnd))).toBe('say B|Third');
 await page.locator('#ide-step').click();await expect(page.locator('#ide-location')).toHaveText('branch · branch.loom:4');
 await page.locator('#ide-choices').getByRole('button',{name:'Finish'}).click();await expect(page.locator('#ide-speaker')).toHaveText('Ending');
 await page.locator('#ide-back').click();await expect(page.locator('#ide-choices')).toContainText('Finish');
 await page.locator('#ide-close').click();await expect(page.locator('#ide-preview')).toBeHidden();
 await expect(page.locator('#line')).toHaveText(playing);expect(await page.evaluate(()=>localStorage.getItem('storyloom-v1-save'))).toBe(saved);
});
test('hot reload remains opt-in, rejects invalid drafts and can use a separate script runtime',async({page})=>{
 await draft(page,'scene start|room\nsay A|Original preview\nend');
 const playing=await page.locator('#line').textContent();
 await openIde(page);await preview(page);
 await page.locator('#script').fill('scene start|room\nsay A|Updated preview\nend');
 await expect(page.locator('#ide-status')).toContainText('Draft edited');
 await expect(page.locator('#ide-line')).toHaveText('Original preview');
 await expect(page.locator('#ide-step')).toBeDisabled();
 await page.locator('#ide-hot-reload').check();
 await expect(page.locator('#ide-line')).toHaveText('Updated preview');
 await page.locator('#script').fill('scene start|room\ninvalid\nend');
 await expect(page.locator('#ide-status')).toContainText('Preview not replaced: story.loom:2');
 await expect(page.locator('#ide-line')).toHaveText('Updated preview');
 await page.locator('#script').fill('scene start|room\nscript vars.x = 5;\nsay A|Scripted preview\nend');
 await expect(page.locator('#ide-line')).toHaveText('Scripted preview',{timeout:20000});
 await expect(page.locator('#ide-variables')).toContainText('5');
 await expect(page.locator('#line')).toHaveText(playing);
 await expect(page.locator('#script-status')).toContainText('Lightweight runtime');
});
test('editable visual stage writes valid commands, renders the transformed sprite and highlights asset mappings',async({page})=>{
 await page.setViewportSize({width:390,height:844});
 await draft(page,'scene start|room\nsay A|One\nsay A|Two\nend');
 const playing=await page.locator('#line').textContent();
 const image=await page.evaluate(()=>{const c=document.createElement('canvas');c.width=8;c.height=8;const ctx=c.getContext('2d');ctx.fillStyle='#dd7733';ctx.fillRect(0,0,8,8);return c.toDataURL('image/png').split(',')[1];});
 const file={name:'original.png',mimeType:'image/png',buffer:Buffer.from(image,'base64')};
 await page.getByText('Image assets').click();await page.locator('#asset-id').fill('garden');await page.locator('#asset-file').setInputFiles(file);
 await expect(page.locator('#draft-status')).toContainText('PNG imported');
 await page.locator('#asset-kind').selectOption('sprite');await page.locator('#asset-id').fill('aria');await page.locator('#asset-pose').fill('neutral');await page.locator('#asset-file').setInputFiles(file);
 await expect(page.locator('#asset-list')).toContainText('aria');
 await openIde(page);await preview(page);await page.locator('#ide-step').click();await expect(page.locator('#ide-line')).toHaveText('Two');
 await page.getByText('Edit scene stage').click();
 await page.locator('#ide-slots button[data-slot=left]').click();
 await page.locator('#ide-sprite').selectOption('sprite|aria|neutral');
 await page.locator('#ide-x').fill('10');await page.locator('#ide-scale').fill('120');await page.locator('#ide-opacity').fill('70');
 await page.locator('#ide-apply-sprite').click();
 await expect(page.locator('#ide-status')).toContainText('same preview interaction');
 await expect(page.locator('#script')).toHaveValue('scene start|room\nsay A|One\nshow aria|neutral|left\ntransform aria|10|0|120|70\nsay A|Two\nend');
 await expect(page.locator('#ide-slots button[data-slot=left] img')).toBeVisible();
 await expect(page.locator('#ide-slots button[data-slot=left] img')).toHaveCSS('opacity','0.7');
 await expect(page.locator('#ide-line')).toHaveText('Two');
 await page.locator('#ide-background').selectOption('garden');await page.locator('#ide-apply-background').click();
 await expect(page.locator('#ide-background-image')).toBeVisible();await expect(page.locator('#ide-line')).toHaveText('Two');
 await expect(page.locator('#script')).toHaveValue(/^scene start\|garden\n/);
 await page.getByText('Asset inventory').click();await expect(page.locator('#ide-asset-summary')).toContainText('2 mappings');
 await page.locator('#ide-asset-search').fill('aria');await expect(page.locator('#ide-assets li')).toHaveCount(1);
 await page.locator('#ide-assets').getByRole('button',{name:'Manage'}).click();await expect(page.locator('#asset-id')).toHaveValue('aria');
 await page.locator('#ide-hide-sprite').click();await expect(page.locator('#ide-slots button[data-slot=left]')).toContainText('empty');
 await expect(page.locator('#script')).toHaveValue(/hide aria\nsay A\|Two/);
 await page.locator('#validate-draft').click();await expect(page.locator('#draft-status')).toContainText('valid');
 await expect(page.locator('#line')).toHaveText(playing);
 expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(390);
});
test('automated route tests cover choices, surface runtime failure and mark looping stories incomplete',async({page})=>{
 await draft(page,'scene start|room\nchoice Safe|safe\nchoice Risk|risk\nscene safe|room\nend\nscene risk|room\nadd n|1\nend');
 await openIde(page);await page.getByText('Automated route test').click();
 await page.locator('#ide-test-routes').click();
 await expect(page.locator('#ide-route-status')).toContainText('Failed · 1 endings · 1 failures');
 await expect(page.locator('#ide-route-results')).toContainText('numeric variable not initialized');
 await page.locator('#script').fill('scene start|room\nchoice First|one\nchoice Second|two\nscene one|room\nend\nscene two|room\nend');
 await page.locator('#ide-test-routes').click();await expect(page.locator('#ide-route-status')).toContainText('Passed · 2 endings · 0 failures');
 await page.locator('#script').fill('scene start|room\nsay A|Loop\ngo start');
 await page.locator('#ide-test-routes').click();await expect(page.locator('#ide-route-status')).toContainText('Incomplete (budget reached)',{timeout:15000});
 await expect(page.locator('#ide-route-results')).toContainText('depth limit');
});

test('script preview and route testing reopen from verified offline runtime without changing the saved story',async({page,context})=>{
 await draft(page,'scene start|room\nscript vars.score = 7;\nsay A|Offline author preview\nend');
 await page.locator('#save').click();
 const saved=await page.evaluate(()=>localStorage.getItem('storyloom-v1-save'));
 await openIde(page);await preview(page);await expect(page.locator('#ide-variables')).toContainText('7');
 await expect(page.locator('#offline')).toHaveText('Offline ready');
 await expect.poll(()=>page.evaluate(()=>!!navigator.serviceWorker.controller)).toBe(true);
 await context.setOffline(true);await page.reload();await expect(page.locator('#next')).toBeEnabled();
 await openIde(page);await preview(page);
 await expect(page.locator('#ide-line')).toHaveText('Offline author preview');
 await expect(page.locator('#ide-variables')).toContainText('7');
 await page.getByText('Automated route test').click();await page.locator('#ide-test-routes').click();
 await expect(page.locator('#ide-route-status')).toContainText('Passed · 1 endings · 0 failures');
 expect(await page.evaluate(()=>localStorage.getItem('storyloom-v1-save'))).toBe(saved);
});
