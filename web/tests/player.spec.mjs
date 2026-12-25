import { test, expect } from '@playwright/test';
test('original story choices, rollback, save, load and offline reopen',async({page,context})=>{
 const errors=[];page.on('pageerror',e=>errors.push(e.message));
 await page.goto('./');
 await expect(page.locator('#line')).toContainText('lighthouse has been dark');
 await page.keyboard.press('Enter');await expect(page.locator('#line')).toContainText('tide is turning');
 await page.locator('#next').click();
 await page.getByRole('button',{name:'Give Mira the letter'}).click();
 await expect(page.locator('#line')).toContainText('recognize this seal');
 await page.locator('#save').click();await expect(page.locator('#notice')).toContainText('Saved');
 await page.locator('#back').click();
 await page.getByRole('button',{name:'Ask about the lighthouse'}).click();
 await expect(page.locator('#line')).toContainText('sending signals');
 await page.locator('#load').click();await expect(page.locator('#line')).toContainText('recognize this seal');
 await page.locator('#next').click();await page.locator('#next').click();
 await expect(page.locator('#line')).toContainText('help me light');
 await page.locator('#next').click();await page.getByRole('button',{name:'Light the beacon'}).click();
 await page.locator('#next').click();await page.locator('#next').click();
 await expect(page.locator('#speaker')).toHaveText('THE END');
 await expect(page.locator('#offline')).toHaveText('Offline ready');
 await page.evaluate(async()=>{await navigator.serviceWorker.ready; if(!navigator.serviceWorker.controller)await new Promise(resolve=>navigator.serviceWorker.addEventListener('controllerchange', resolve,{once:true}));});
 await context.setOffline(true);await page.reload();
 await expect(page.locator('#line')).toContainText('lighthouse has been dark');
 await page.locator('#load').click();await expect(page.locator('#line')).toContainText('recognize this seal');
 expect(errors).toEqual([]);
});
test('author editing is safe, validated, and usable on a narrow screen',async({page})=>{
 await page.setViewportSize({width:390,height:844});await page.goto('./');
 await expect(page.locator('#next')).toBeEnabled();
 await page.getByText('Edit story script').click();
 await page.locator('#script').fill('scene start|harbor\nsay <b>A</b>|A <script> tag\nend');
 await page.locator('#run').click();await expect(page.locator('#line')).toHaveText('A <script> tag');
 await expect(page.locator('#speaker')).toHaveText('<b>A</b>');
 await page.locator('#script').fill('scene start|harbor\ngo missing');
 await page.locator('#run').click();await expect(page.locator('#notice')).toContainText('unknown target');
 await expect(page.locator('#line')).toHaveText('A <script> tag');
 await page.locator('#sample').click();await expect(page.locator('#line')).toContainText('lighthouse has been dark');
 expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(390);
});

test('saved playthrough and editable draft remain independent across offline reload',async({page,context})=>{
 await page.goto('./');
 await expect(page.locator('#next')).toBeEnabled();
 await page.locator('#next').click();await page.locator('#next').click();
 await page.getByRole('button',{name:'Give Mira the letter'}).click();
 await expect(page.locator('#line')).toContainText('recognize this seal');
 await page.locator('#save').click();
 await page.getByText('Edit story script').click();
 const original=await page.locator('#script').inputValue();
 const swapped=original.replace('choice Give Mira the letter|letter\nchoice Ask about the lighthouse|question','choice Ask about the lighthouse|question\nchoice Give Mira the letter|letter')+'\n# edited offline draft\n';
 await page.locator('#script').fill(swapped);
 await page.locator('#draft-title').fill('A different lantern');
 await expect(page.locator('#draft-status')).toContainText('Draft saved');
 await expect(page.locator('#offline')).toHaveText('Offline ready');
 await page.evaluate(async()=>{await navigator.serviceWorker.ready;if(!navigator.serviceWorker.controller)await new Promise(resolve=>navigator.serviceWorker.addEventListener('controllerchange',resolve,{once:true}));});
 await context.setOffline(true);await page.reload();
 await expect(page.locator('#next')).toBeEnabled();
 await page.getByText('Edit story script').click();
 await expect(page.locator('#script')).toHaveValue(swapped);
 await expect(page.locator('#draft-title')).toHaveValue('A different lantern');
 await page.locator('#load').click();
 await expect(page.locator('#line')).toContainText('recognize this seal');
 await expect(page.locator('#script')).toHaveValue(swapped);
 await page.locator('#back').click();
 await expect(page.locator('#choices button').first()).toHaveText('Give Mira the letter');
 await page.getByRole('button',{name:'Give Mira the letter'}).click();
 const download=page.waitForEvent('download');await page.locator('#export-checkpoint').click();
 const file=await (await download).path();
 await page.locator('#run').click();
 await page.locator('#next').click();await page.locator('#next').click();
 await expect(page.locator('#choices button').first()).toHaveText('Ask about the lighthouse');
 await page.locator('#import-checkpoint').setInputFiles(file);
 await expect(page.locator('#notice')).toContainText('does not match');
 await expect(page.locator('#choices button').first()).toHaveText('Ask about the lighthouse');
 await expect(page.locator('#script')).toHaveValue(swapped);
 await page.locator('#load').click();
 await page.locator('#import-checkpoint').setInputFiles(file);
 await expect(page.locator('#notice')).toContainText('Checkpoint imported');
 await expect(page.locator('#line')).toContainText('recognize this seal');
 await expect(page.locator('#script')).toHaveValue(swapped);
});

test('portable projects preserve invalid drafts without executing them',async({page})=>{
 const {readFile}=await import('node:fs/promises');
 await page.goto('./');await expect(page.locator('#next')).toBeEnabled();
 await page.getByText('Edit story script').click();
 const source='scene start|harbor\nsay A|New story.\nend\n';
 await page.locator('#draft-title').fill('New novel');
 await page.locator('#script').fill(source);
 await page.locator('#validate-draft').click();await expect(page.locator('#draft-status')).toContainText('valid');
 await expect(page.locator('#line')).toContainText('lighthouse has been dark');
 const download=page.waitForEvent('download');await page.locator('#export-project').click();
 const project=await (await download).path();
 const data=JSON.parse(await readFile(project,'utf8'));
 expect(data).toEqual({format:'storyloom-project-v3',title:'New novel',files:[{name:'story.loom',source}],activeFile:'story.loom',assets:[]});
 await page.locator('#script').fill('broken draft');
 await page.locator('#validate-draft').click();await expect(page.locator('#draft-status')).toContainText('story.loom:1');
 await expect(page.locator('#line')).toContainText('lighthouse has been dark');
 await page.locator('#import-project').setInputFiles({name:'invalid.json',mimeType:'application/json',buffer:Buffer.from('{')});
 await expect(page.locator('#draft-status')).toContainText('Invalid');
 await expect(page.locator('#script')).toHaveValue('broken draft');
 await page.locator('#import-project').setInputFiles(project);
 await expect(page.locator('#script')).toHaveValue(source);
 await expect(page.locator('#draft-title')).toHaveValue('New novel');
 await expect(page.locator('#line')).toContainText('lighthouse has been dark');
 await page.locator('#run').click();await expect(page.locator('#line')).toHaveText('New story.');
});

test('multi-file authoring preserves order and maps diagnostics to the file',async({page})=>{
 const {readFile}=await import('node:fs/promises');
 await page.goto('./');await expect(page.locator('#next')).toBeEnabled();
 await page.getByText('Edit story script').click();
 const first='scene start|harbor\nsay A|First.\ngo second\n';
 await page.locator('#script').fill(first);
 await page.locator('#add-file').click();
 await page.locator('#file-name').fill('ending.loom');
 await page.locator('#rename-file').click();
 await page.locator('#script').fill('scene second|tower\nsay A|Second.\nend\n');
 await page.locator('#validate-draft').click();
 await expect(page.locator('#draft-status')).toContainText('valid');
 await page.locator('#script').fill('scene second|tower\nunknown\nend');
 await page.locator('#validate-draft').click();
 await expect(page.locator('#draft-status')).toContainText('ending.loom:2');
 await page.locator('#script').fill('scene second|tower\nsay A|Second.\nend\n');
 await page.locator('#run').click();await expect(page.locator('#line')).toHaveText('First.');
 await page.locator('#next').click();await expect(page.locator('#line')).toHaveText('Second.');
 const download=page.waitForEvent('download');await page.locator('#export-project').click();
 const data=JSON.parse(await readFile(await (await download).path(),'utf8'));
 expect(data.files).toEqual([{name:'story.loom',source:first},{name:'ending.loom',source:'scene second|tower\nsay A|Second.\nend\n'}]);
 await page.reload();await expect(page.locator('#next')).toBeEnabled();await page.getByText('Edit story script').click();
 await expect(page.locator('#file-select')).toHaveValue('ending.loom');
 await page.locator('#file-select').selectOption('story.loom');await expect(page.locator('#script')).toHaveValue(first);
 await page.locator('#move-later').click();
 const swappedDownload=page.waitForEvent('download');await page.locator('#export-project').click();
 const swapped=JSON.parse(await readFile(await (await swappedDownload).path(),'utf8'));
 expect(swapped.files.map(f=>f.name)).toEqual(['ending.loom','story.loom']);
 await page.locator('#validate-draft').click();await expect(page.locator('#draft-status')).toContainText('valid');
});

test('playing story inspector reflects variables and rollback, not draft edits',async({page})=>{
 await page.goto('./');await expect(page.locator('#next')).toBeEnabled();
 await page.getByText('Inspect playing story').click();
 await expect(page.locator('#inspect-speakers')).toContainText('Mira');
 await expect(page.locator('#inspect-backgrounds')).toContainText('tower');
 await expect(page.locator('#inspect-variables')).toHaveText('No variables set.');
 await page.locator('#next').click();await page.locator('#next').click();
 await page.getByRole('button',{name:'Give Mira the letter'}).click();
 await expect(page.locator('#inspect-variables')).toContainText('trust = yes');
 await page.locator('#back').click();await expect(page.locator('#inspect-variables')).toHaveText('No variables set.');
});

test('restored interaction renders the same stage within raster tolerance',async({page},testInfo)=>{
 await page.goto('./');await expect(page.locator('#next')).toBeEnabled();
 await page.locator('#next').click();await page.locator('#next').click();
 await page.mouse.move(0,0);await page.evaluate(()=>{document.activeElement?.blur();window.scrollTo(0,0);});
 const original=await page.locator('#stage').screenshot({animations:'disabled'});
 await page.getByRole('button',{name:'Give Mira the letter'}).click();
 await page.locator('#back').click();
 await page.mouse.move(0,0);await page.evaluate(()=>{document.activeElement?.blur();window.scrollTo(0,0);});
 const restored=await page.locator('#stage').screenshot({animations:'disabled'});
 const difference=await page.evaluate(async ([before,after])=>{
  async function pixels(encoded){const image=new Image();image.src='data:image/png;base64,'+encoded;await image.decode();const canvas=document.createElement('canvas');canvas.width=image.width;canvas.height=image.height;const ctx=canvas.getContext('2d');ctx.drawImage(image,0,0);return {width:image.width,height:image.height,data:ctx.getImageData(0,0,image.width,image.height).data};}
  const a=await pixels(before),b=await pixels(after);
  if(a.width!==b.width||a.height!==b.height)return 1;
  let changed=0;
  for(let i=0;i<a.data.length;i+=4)if(Math.max(Math.abs(a.data[i]-b.data[i]),Math.abs(a.data[i+1]-b.data[i+1]),Math.abs(a.data[i+2]-b.data[i+2]))>16)changed++;
  return changed/(a.width*a.height);
 },[original.toString('base64'),restored.toString('base64')]);
 if(difference>0.005){await testInfo.attach('before',{body:original,contentType:'image/png'});await testInfo.attach('after',{body:restored,contentType:'image/png'});}
 // Chromium can rasterize the one-pixel rounded border differently after scroll.
 expect(difference).toBeLessThanOrEqual(0.005);
 const summary=page.getByText('Edit story script');await summary.focus();await page.keyboard.press('Enter');
 await expect(page.locator('#choices button').first()).toHaveText('Give Mira the letter');
});

test('legacy project and line endings survive import/export; invalid files leave draft intact',async({page})=>{
 const {readFile}=await import('node:fs/promises');
 await page.goto('./');await expect(page.locator('#next')).toBeEnabled();await page.getByText('Edit story script').click();
 const source='scene start|harbor\r\nsay A|CRLF\r\nend\r\n';
 const legacy={format:'storyloom-project-v1',title:'Legacy',source};
 const input=page.locator('#import-project');
 await input.setInputFiles({name:'legacy.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(legacy))});
 await expect(page.locator('#draft-title')).toHaveValue('Legacy');
 const malformed={format:'storyloom-project-v2',title:'Duplicate',files:[{name:'A.loom',source},{name:'a.loom',source}],activeFile:'A.loom'};
 await input.setInputFiles({name:'duplicate.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(malformed))});
 await expect(page.locator('#draft-status')).toContainText('duplicate');
 await input.setInputFiles({name:'invalid.json',mimeType:'application/json',buffer:Buffer.from([0xff])});
 await expect(page.locator('#draft-status')).toContainText('Invalid JSON');
 await expect(page.locator('#draft-title')).toHaveValue('Legacy');
 const downloaded=page.waitForEvent('download');await page.locator('#export-project').click();
 const data=JSON.parse(await readFile(await (await downloaded).path(),'utf8'));
 expect(data.files[0].source).toBe(source);
 await page.locator('#run').click();await expect(page.locator('#line')).toHaveText('CRLF');
});

test('sprite placement, pose, transition and rollback are deterministic',async({page})=>{
 await page.emulateMedia({reducedMotion:'reduce'});
 await page.goto('./');await expect(page.locator('#next')).toBeEnabled();
 await expect(page.locator('#stage')).toHaveAttribute('data-transition','fade');
 await expect(page.locator('#sprite-layer .sprite')).toHaveCount(0);
 await page.locator('#next').click();
 await expect(page.locator('#sprite-layer .sprite')).toHaveAttribute('data-slot','left');
 await expect(page.locator('#sprite-layer .sprite')).toHaveAttribute('data-pose','thoughtful');
 await page.locator('#next').click();await page.getByRole('button',{name:'Give Mira the letter'}).click();
 await expect(page.locator('#sprite-layer .sprite')).toHaveAttribute('data-pose','smile');
 await page.locator('#back').click();
 await expect(page.locator('#sprite-layer .sprite')).toHaveAttribute('data-pose','thoughtful');
 await page.getByRole('button',{name:'Give Mira the letter'}).click();
 await page.locator('#next').click();
 await expect(page.locator('#stage')).toHaveAttribute('data-transition','dissolve');
 await expect(page.locator('#sprite-layer .sprite')).toHaveCount(0);
 expect(await page.locator('#stage').evaluate(el=>el.getAnimations({subtree:true}).length)).toBe(0);
 await page.locator('#next').click();
 await expect(page.locator('#sprite-layer .sprite')).toHaveAttribute('data-slot','right');
 await page.locator('#save').click();await page.locator('#restart').click();await page.locator('#load').click();
 await expect(page.locator('#sprite-layer .sprite')).toHaveAttribute('data-slot','right');
 await expect(page.locator('#sprite-layer .sprite')).toHaveAttribute('data-pose','smile');
});

test('reading speed skips reveal, preserves history, and respects reduced motion',async({page})=>{
 await page.goto('./');await expect(page.locator('#next')).toBeEnabled();
 await page.getByText('Reading preferences').click();
 await page.locator('#text-speed').selectOption('slow');
 await page.locator('#restart').click();
 const full=await page.locator('#speech-announcement').textContent();
 expect(full).toContain('lighthouse has been dark');
 expect(await page.locator('#line').textContent()).not.toEqual(full);
 await page.locator('#next').click();await expect(page.locator('#line')).toHaveText(full);
 await page.locator('#next').click();
 await expect(page.locator('#speech-announcement')).toContainText('tide is turning');
 await page.getByText('Dialogue history').click();
 await expect(page.locator('#history-list')).toContainText('lighthouse has been dark');
 await page.locator('#back').click();await expect(page.locator('#history-list')).toContainText('No previous interactions');
 await page.emulateMedia({reducedMotion:'reduce'});
 await page.locator('#restart').click();
 await expect(page.locator('#line')).toHaveText(full);
 await page.reload();await expect(page.locator('#text-speed')).toHaveValue('slow');await expect(page.locator('#line')).toHaveText(full);
});

test('custom PNG assets belong to a draft until run and travel with saved playthrough',async({page,context})=>{
 await page.goto('./');await expect(page.locator('#next')).toBeEnabled();
 const data=await page.evaluate(()=>{const c=document.createElement('canvas');c.width=4;c.height=4;const ctx=c.getContext('2d');ctx.fillStyle='#c62e73';ctx.fillRect(0,0,4,4);return c.toDataURL('image/png').split(',')[1];});
 const file={name:'original-test.png',mimeType:'image/png',buffer:Buffer.from(data,'base64')};
 await page.getByText('Edit story script').click();await page.getByText('Image assets').click();
 await page.locator('#asset-id').fill('harbor');await page.locator('#asset-file').setInputFiles(file);
 await expect(page.locator('#draft-status')).toContainText('PNG imported');
 await expect(page.locator('#custom-background')).toBeHidden();
 await page.locator('#asset-kind').selectOption('sprite');await page.locator('#asset-id').fill('mira');await page.locator('#asset-pose').fill('thoughtful');await page.locator('#asset-file').setInputFiles(file);
 await expect(page.locator('#asset-list')).toContainText('sprite: mira / thoughtful');
 await page.locator('#run').click();
 await expect(page.locator('#custom-background')).toBeVisible();
 await page.locator('#next').click();await expect(page.locator('.custom-sprite')).toBeVisible();
 await page.locator('#save').click();
 await page.getByRole('button',{name:'Remove asset harbor'}).click();await page.getByRole('button',{name:'Remove asset mira thoughtful'}).click();
 await expect(page.locator('#asset-list')).toHaveText('No custom images.');
 await expect(page.locator('.custom-sprite')).toBeVisible();
 await expect(page.locator('#offline')).toHaveText('Offline ready');
 await page.evaluate(async()=>{await navigator.serviceWorker.ready;if(!navigator.serviceWorker.controller)await new Promise(resolve=>navigator.serviceWorker.addEventListener('controllerchange',resolve,{once:true}));});
 await context.setOffline(true);await page.reload();await expect(page.locator('#next')).toBeEnabled();
 await page.locator('#load').click();await expect(page.locator('.custom-sprite')).toBeVisible();await expect(page.locator('#custom-background')).toBeVisible();
 await page.getByText('Edit story script').click();await page.getByText('Image assets').click();await expect(page.locator('#asset-list')).toHaveText('No custom images.');
 await page.locator('#asset-id').fill('harbor');
 await page.locator('#asset-file').setInputFiles({name:'bad.png',mimeType:'image/png',buffer:Buffer.from('bad')});
 await expect(page.locator('#draft-status')).toContainText('Invalid PNG');
 await expect(page.locator('#asset-list')).toHaveText('No custom images.');
});

test('portable checkpoint rejects same source with different image revision',async({page})=>{
 await page.goto('./');await expect(page.locator('#next')).toBeEnabled();
 const data=await page.evaluate(()=>{const c=document.createElement('canvas');c.width=2;c.height=2;return c.toDataURL('image/png').split(',')[1];});
 await page.getByText('Edit story script').click();await page.getByText('Image assets').click();
 await page.locator('#asset-id').fill('harbor');await page.locator('#asset-file').setInputFiles({name:'blank.png',mimeType:'image/png',buffer:Buffer.from(data,'base64')});
 await expect(page.locator('#draft-status')).toContainText('PNG imported');
 await page.locator('#run').click();await page.locator('#next').click();await page.locator('#save').click();
 const downloadable=page.waitForEvent('download');await page.locator('#export-checkpoint').click();
 const checkpoint=await (await downloadable).path();
 const projectDownload=page.waitForEvent('download');await page.locator('#export-project').click();const project=await (await projectDownload).path();
 await page.getByRole('button',{name:'Remove asset harbor'}).click();await page.locator('#run').click();
 await page.locator('#import-checkpoint').setInputFiles(checkpoint);
 await expect(page.locator('#notice')).toContainText('does not match current story revision or assets');
 await expect(page.locator('#line')).toContainText('lighthouse has been dark');
 await expect(page.locator('#custom-background')).toBeHidden();
 await page.locator('#import-project').setInputFiles(project);
 await expect(page.locator('#asset-list')).toContainText('background: harbor');
 await expect(page.locator('#custom-background')).toBeHidden();
 await page.locator('#run').click();await page.locator('#import-checkpoint').setInputFiles(checkpoint);
 await expect(page.locator('#notice')).toContainText('Checkpoint imported');
 await expect(page.locator('#line')).toContainText('tide is turning');
 await expect(page.locator('#custom-background')).toBeVisible();
});

test('keyboard focus follows removed player controls without stealing editor focus',async({page})=>{
 await page.goto('./');await expect(page.locator('#next')).toBeEnabled();
 await page.locator('#next').focus();await page.keyboard.press('Enter');await expect(page.locator('#next')).toBeFocused();
 await page.keyboard.press('Enter');await expect(page.getByRole('button',{name:'Give Mira the letter'})).toBeFocused();
 await page.keyboard.press('Tab');await expect(page.getByRole('button',{name:'Ask about the lighthouse'})).toBeFocused();
 await page.keyboard.press('Space');await expect(page.locator('#next')).toBeFocused();
 await expect(page.locator('#line')).toContainText('sending signals');
 await page.locator('#back').focus();await page.keyboard.press('Enter');await expect(page.locator('#choices button').first()).toBeVisible();await expect(page.locator('#back')).toBeFocused();
 await page.keyboard.press('Enter');await expect(page.locator('#back')).toBeFocused();
 await page.keyboard.press('Enter');await expect(page.locator('#next')).toBeFocused();
 await page.getByText('Edit story script').click();await page.locator('#script').focus();
 await page.evaluate(()=>document.getElementById('restart').click());
 await expect(page.locator('#script')).toBeFocused();
});

test('replacing a draft preserves the previous draft across offline reload',async({page,context})=>{
 await page.goto('./');
 await expect(page.locator('#next')).toBeEnabled();
 await page.getByText('Edit story script').click();
 const source='scene start|harbor\nsay Mira|My own draft.\nend';
 await page.locator('#script').fill(source);
 await page.locator('#draft-title').fill('Draft to keep');
 await page.locator('#sample').click();
 await expect(page.locator('#line')).toContainText('lighthouse has been dark');
 await expect(page.locator('#restore-previous-draft')).toBeEnabled();
 await expect(page.locator('#draft-title')).toHaveValue('The Glass Lantern');
 await expect(page.locator('#offline')).toHaveText('Offline ready');
 await page.evaluate(async()=>{await navigator.serviceWorker.ready;if(!navigator.serviceWorker.controller)await new Promise(resolve=>navigator.serviceWorker.addEventListener('controllerchange',resolve,{once:true}));});
 await context.setOffline(true);await page.reload();
 await page.getByText('Edit story script').click();
 await page.locator('#restore-previous-draft').click();
 await expect(page.locator('#draft-title')).toHaveValue('Draft to keep');
 await expect(page.locator('#script')).toHaveValue(source);
 await expect(page.locator('#line')).toContainText('lighthouse has been dark');
 await page.locator('#restore-previous-draft').click();
 await expect(page.locator('#draft-title')).toHaveValue('The Glass Lantern');
});

test('draft replacement stops when local backup cannot be saved',async({page})=>{
 await page.goto('./');await expect(page.locator('#next')).toBeEnabled();
 await page.getByText('Edit story script').click();
 const source='scene start|harbor\nsay Mira|Keep my draft.\nend';
 await page.locator('#script').fill(source);await page.locator('#run').click();
 await expect(page.locator('#line')).toHaveText('Keep my draft.');
 await page.evaluate(()=>{
  const original=Storage.prototype.setItem;
  Storage.prototype.setItem=function(key,value){
   if(key==='storyloom-v1-draft-backup')throw new DOMException('Synthetic quota error','QuotaExceededError');
   return original.call(this,key,value);
  };
 });
 await page.locator('#sample').click();
 await expect(page.locator('#notice')).toContainText('Could not preserve the current draft');
 await expect(page.locator('#script')).toHaveValue(source);
 await expect(page.locator('#line')).toHaveText('Keep my draft.');
});

test('long story and journal import survive rollback and export',async({page})=>{
 await page.goto('./');await expect(page.locator('#next')).toBeEnabled();
 await page.getByText('Edit story script').click();
 const source='scene start|harbor\n'+Array.from({length:3400},(_,i)=>'say A|Chapter line '+i+' - a longer story with space for original dialogue.').join('\n')+'\nend';
 expect(Buffer.byteLength(source)).toBeGreaterThan(128*1024);
 const project={format:'storyloom-project-v3',title:'Long novel',activeFile:'chapter.loom',files:[{name:'chapter.loom',source}],assets:[]};
 await page.locator('#import-project').setInputFiles({name:'long.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(project))});
 await expect(page.locator('#draft-title')).toHaveValue('Long novel');
 await page.locator('#run').click();
 await expect(page.locator('#line')).toContainText('Chapter line 0 -');
 let hash=0xcbf29ce484222325n;
 for(const b of Buffer.from(source))hash=BigInt.asUintN(64,(hash^BigInt(b))*0x100000001b3n);
 const save='SL1:'+hash.toString(16).padStart(16,'0')+':'+'a'.repeat(3000);
 const checkpoint={format:'storyloom-checkpoint-v1',source,save,assets:[]};
 await page.locator('#import-checkpoint').setInputFiles({name:'long-checkpoint.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(checkpoint))});
 await expect(page.locator('#notice')).toContainText('Checkpoint imported');
 await expect(page.locator('#line')).toContainText('Chapter line 3000 -');
 await page.locator('#back').click();await expect(page.locator('#line')).toContainText('Chapter line 2999 -');
 await page.locator('#next').click();await expect(page.locator('#line')).toContainText('Chapter line 3000 -');
 const download=page.waitForEvent('download');await page.locator('#export-checkpoint').click();
 const {readFile}=await import('node:fs/promises');
 const exported=JSON.parse(await readFile(await (await download).path(),'utf8'));
 expect(exported).toEqual(checkpoint);
});

test('numeric inventory and deterministic chance survive browser rollback',async({page})=>{
 await page.goto('./');await expect(page.locator('#next')).toBeEnabled();
 await page.getByText('Edit story script').click();
 await page.locator('#script').fill('scene start|harbor\nset coins|4\nset keys|0\nsay Ada|Market\nchoice Buy|buy\nchoice Leave|leave\nscene buy|harbor\nadd coins|-3\nadd keys|1\nroll die|6\nwhen-num coins|ge|1|done\nend\nscene done|harbor\nsay Ada|Purchased\nend\nscene leave|harbor\nsay Ada|Left\nend');
 await page.locator('#run').click();await expect(page.locator('#line')).toHaveText('Market');
 await page.getByText('Inspect playing story').click();
 await page.locator('#next').click();await page.getByRole('button',{name:'Buy'}).click();
 await expect(page.locator('#line')).toHaveText('Purchased');
 const vars=page.locator('#inspect-variables');
 await expect(vars).toContainText('coins = 1');await expect(vars).toContainText('keys = 1');
 const first=await vars.locator('li').allTextContents();expect(first.join(' ')).toMatch(/die = [1-6]/);
 await page.locator('#back').click();await expect(vars).toContainText('coins = 4');await expect(vars).not.toContainText('die =');
 await page.getByRole('button',{name:'Buy'}).click();await expect(vars.locator('li')).toHaveText(first);
 await page.locator('#back').click();await page.getByRole('button',{name:'Leave'}).click();
 await expect(page.locator('#line')).toHaveText('Left');await expect(vars).toContainText('keys = 0');
});

test('portable PCM audio is opt-in and rollback suppresses one-shot cues',async({page})=>{
 await page.goto('./');await expect(page.locator('#next')).toBeEnabled();
 await page.getByText('Edit story script').click();await page.getByText('Image assets').click();
 const b=Buffer.alloc(44+22050*2*2);b.write('RIFF');b.writeUInt32LE(b.length-8,4);b.write('WAVEfmt ',8);b.writeUInt32LE(16,16);b.writeUInt16LE(1,20);b.writeUInt16LE(1,22);b.writeUInt32LE(22050,24);b.writeUInt32LE(44100,28);b.writeUInt16LE(2,32);b.writeUInt16LE(16,34);b.write('data',36);b.writeUInt32LE(b.length-44,40);
 await page.locator('#asset-kind').selectOption('audio');
 for(const id of ['theme','bell','intro']){
  await page.locator('#asset-id').fill(id);
  await page.locator('#asset-file').setInputFiles({name:id+'.wav',mimeType:'audio/wav',buffer:b});
  await expect(page.locator('#draft-status')).toContainText('WAV imported');
 }
 await page.locator('#script').fill('scene start|harbor\nplay music|theme\nplay voice|intro\nsay A|First\nplay sound|bell\nsay A|Second\nstop music\nsay A|Third\nend');
 await page.locator('#run').click();await expect(page.locator('#line')).toHaveText('First');
 await expect(page.locator('#music-audio')).not.toHaveAttribute('src',/.+/);
 await page.getByText('Audio controls').click();await page.locator('#audio-toggle').click();
 await expect(page.locator('#music-audio')).toHaveAttribute('data-asset','theme');
 await expect.poll(()=>page.locator('#music-audio').evaluate(x=>x.currentTime)).toBeGreaterThan(0);
 await expect(page.locator('#voice-audio')).not.toHaveAttribute('src',/.+/);
 await page.locator('#restart').click();await expect(page.locator('#voice-audio')).toHaveAttribute('data-asset','intro');
 await page.locator('#next').click();await expect(page.locator('#sound-audio')).toHaveAttribute('data-asset','bell');
 await expect(page.locator('#voice-audio')).not.toHaveAttribute('src',/.+/);
 await page.locator('#save').click();await page.locator('#next').click();await expect(page.locator('#music-audio')).not.toHaveAttribute('src',/.+/);
 await page.locator('#back').click();await expect(page.locator('#music-audio')).toHaveAttribute('data-asset','theme');
 await expect(page.locator('#sound-audio')).not.toHaveAttribute('src',/.+/);
 await page.locator('#load').click();await expect(page.locator('#sound-audio')).not.toHaveAttribute('src',/.+/);
 await page.locator('#audio-toggle').click();await expect(page.locator('#music-audio')).not.toHaveAttribute('src',/.+/);
});

test('sprite transforms and timed slide survive save and reduced motion',async({page})=>{
 await page.emulateMedia({reducedMotion:'reduce'});await page.goto('./');await expect(page.locator('#next')).toBeEnabled();
 await page.getByText('Edit story script').click();
 await page.locator('#script').fill('scene start|harbor\nshow mira|neutral|left\ntransform mira|10|-15|125|75\ntransition slide|600\nsay Mira|First\ntransform mira|-5|0|50|100\ntransition fade|100\nsay Mira|Second\nend');
 await page.locator('#run').click();const sprite=page.locator('.sprite[data-slot=left]');
 await expect(sprite).toHaveCSS('opacity','0.75');await expect(page.locator('#stage')).toHaveAttribute('data-transition-ms','600');
 const styles=await sprite.evaluate(el=>({left:el.style.left,bottom:el.style.bottom,transform:el.style.transform}));expect(styles).toEqual({left:'14%',bottom:'15%',transform:'scale(1.25)'});
 expect(await page.getByRole('main').evaluate(el=>el.getAnimations({subtree:true}).length)).toBe(0);
 await page.locator('#save').click();await page.locator('#next').click();await expect(sprite).toHaveCSS('opacity','1');
 await page.locator('#load').click();await expect(sprite).toHaveCSS('opacity','0.75');
 await page.emulateMedia({reducedMotion:'no-preference'});await page.locator('#restart').click();
 await expect.poll(()=>page.locator('#stage').evaluate(el=>el.getAnimations({subtree:true}).some(a=>a.effect?.getTiming().duration===600))).toBe(true);
});

test('authored menu theme and custom screen survive save and rollback',async({page})=>{
 await page.goto('./');await expect(page.locator('#next')).toBeEnabled();
 await page.getByText('Edit story script').click();
 await page.locator('#script').fill('scene start|room\ntheme midnight\npanel top\nscreen Main menu|Choose a route.\nchoice Play|story\nchoice Credits|credits\nscene story|room\ntheme rose\npanel bottom\nsay Mira|Welcome.\nend\nscene credits|room\nsay Author|Made with Storyloom.\ngo start');
 await page.locator('#run').click();
 await expect(page.locator('#stage')).toHaveAttribute('data-theme','midnight');
 await expect(page.locator('#stage')).toHaveAttribute('data-panel','top');
 expect(await page.locator('#stage').evaluate(el=>el.querySelector('#dialogue').getBoundingClientRect().top-el.getBoundingClientRect().top)).toBeLessThan(40);
 await expect(page.locator('#speaker')).toHaveText('Main menu');
 await expect(page.locator('#line')).toHaveText('Choose a route.');
 await page.getByRole('button',{name:'Play',exact:true}).click();
 await expect(page.locator('#stage')).toHaveAttribute('data-theme','rose');
 await expect(page.locator('#stage')).toHaveAttribute('data-panel','bottom');
 await expect(page.locator('#line')).toHaveText('Welcome.');
 await page.locator('#save').click();await page.locator('#back').click();
 await expect(page.locator('#speaker')).toHaveText('Main menu');
 await page.locator('#load').click();await expect(page.locator('#stage')).toHaveAttribute('data-theme','rose');
});

test('translation selection changes text and history without changing the save',async({page})=>{
 await page.goto('./');await expect(page.locator('#next')).toBeEnabled();
 await page.getByText('Edit story script').click();
 await page.locator('#script').fill('translate es|Hello.|¡Hola!\ntranslate es|Play|Jugar\ntranslate fr|Play|Jouer\nscene start|room\nsay Mira|Hello.\nchoice Play|done\nscene done|room\nend');
 await page.locator('#run').click();
 await page.getByText('Reading preferences').click();
 await page.locator('#save').click();
 await page.locator('#story-language').selectOption('es');
 await expect(page.locator('#line')).toHaveText('¡Hola!');
 await page.locator('#next').click();
 await expect(page.getByRole('button',{name:'Jugar',exact:true})).toBeVisible();
 await page.locator('#story-language').selectOption('fr');
 await expect(page.getByRole('button',{name:'Jouer',exact:true})).toBeVisible();
 await page.locator('#load').click();
 await expect(page.locator('#line')).toHaveText('Hello.');
 await expect(page.locator('#story-language')).toHaveValue('fr');
 await page.locator('#story-language').selectOption('es');
 await expect(page.locator('#line')).toHaveText('¡Hola!');
});
