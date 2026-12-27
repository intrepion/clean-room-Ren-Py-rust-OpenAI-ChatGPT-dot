import {test,expect} from '@playwright/test';
import {readFile,writeFile} from 'node:fs/promises';

async function open(page){
 await page.goto('./studio/');await expect(page).toHaveTitle('Storyloom Studio');
 await expect(page.locator('#studio-main')).toHaveAttribute('aria-busy','false');
 await expect(page.locator('#studio-status')).toContainText('saved locally');
}
async function saved(page,text){await expect(page.locator('#studio-status')).toContainText(text);}
async function exportProject(page){
 const download=page.waitForEvent('download');await page.locator('#studio-export').click();
 const file=await download;return JSON.parse(await readFile(await file.path(),'utf8'));
}
async function addScene(page,id,bg){
 const details=page.locator('.graph-panel details');if(!await details.evaluate(d=>d.open))await details.locator('summary').click();
 await page.locator('#studio-new-scene').fill(id);await page.locator('#studio-new-background').fill(bg);await page.locator('#studio-add-scene').click();
 await expect(page.locator('#studio-current-scene')).toHaveText(id);await saved(page,'Scene added.');
}
async function line(page,speaker,text,style='say'){
 await page.locator('#studio-dialogue-style').selectOption(style);await page.locator('#studio-speaker').fill(speaker);await page.locator('#studio-dialogue-text').fill(text);
 await page.locator('#studio-add-dialogue').click();await saved(page,'Dialogue inserted.');
}
test('Studio creates a complete branching novel visually and does not alter the player checkpoint',async({page})=>{
 await page.goto('./');await expect(page.locator('#next')).toBeEnabled();await page.locator('#next').click();await page.locator('#save').click();
 const previous=await page.evaluate(()=>({save:localStorage.getItem('storyloom-v1-save'),draft:localStorage.getItem('storyloom-v1-draft')}));
 await open(page);
 await page.locator('#studio-title').fill('The Garden Door');await page.locator('#studio-save-title').click();await saved(page,'Project title saved.');
 await page.locator('#studio-character-id').fill('aria');await page.locator('#studio-character-name').fill('Aria');await page.locator('#studio-save-character').click();await saved(page,'Character saved.');
 await line(page,'aria','Which path should we take?','speak');
 await addScene(page,'garden','garden');await line(page,'Aria','The garden awaits.');
 await addScene(page,'tower','tower');await line(page,'Aria','The tower is quiet.');
 await page.locator('#studio-graph button[data-scene=start]').click();
 await page.locator('#studio-choice-label').fill('Explore garden');await page.locator('#studio-choice-target').selectOption('garden');await page.locator('#studio-add-choice').click();await saved(page,'Choice branch added.');
 await page.locator('#studio-choice-label').fill('Explore tower');await page.locator('#studio-choice-target').selectOption('tower');await page.locator('#studio-add-choice').click();await saved(page,'Choice branch added.');
 await expect(page.locator('#studio-graph button')).toHaveCount(3);await expect(page.locator('#studio-graph svg > path')).toHaveCount(2);
 await page.locator('#studio-graph button[data-scene=tower]').click();await page.locator('#studio-scene-name').fill('observatory');await page.locator('#studio-rename-scene').click();await saved(page,'Scene renamed');
 await expect(page.locator('#studio-graph button[data-scene=observatory]')).toHaveCount(1);
 page.once('dialog',dialog=>dialog.accept());
 await page.locator('#studio-delete-scene').click();await saved(page,'Remove incoming routes or gallery references');
 await expect(page.locator('#studio-graph button[data-scene=observatory]')).toHaveCount(1);
 await page.locator('#studio-scene-select').selectOption('start');await expect(page.locator('#studio-choice-list select').nth(1)).toHaveValue('observatory');
 await page.locator('#studio-preview-start').click();await expect(page.locator('#studio-preview-line')).toHaveText('Which path should we take?');
 await page.locator('#studio-preview-next').click();await page.locator('#studio-preview-choices button',{hasText:'Explore tower'}).click();await expect(page.locator('#studio-preview-line')).toHaveText('The tower is quiet.');
 await page.locator('#studio-preview-back').click();await page.locator('#studio-preview-choices button',{hasText:'Explore garden'}).click();await expect(page.locator('#studio-preview-line')).toHaveText('The garden awaits.');
 await page.locator('#studio-preview-locate').click();await expect(page.locator('#studio-current-scene')).toHaveText('garden');
 const exported=await exportProject(page);expect(exported.title).toBe('The Garden Door');expect(exported.files.map(f=>f.source).join('\n')).toContain('choice Explore tower|observatory');
 await page.reload();await expect(page.locator('#studio-title')).toHaveValue('The Garden Door');await expect(page.locator('#studio-graph button')).toHaveCount(3);
 expect(await page.evaluate(()=>({save:localStorage.getItem('storyloom-v1-save'),draft:localStorage.getItem('storyloom-v1-draft')}))).toEqual(previous);
});
test('Studio stage drag placement, accessible controls and audio cues produce real script and preview',async({page},testInfo)=>{
 await open(page);await line(page,'Narrator','The room wakes.');
 const png=await page.evaluate(()=>{const c=document.createElement('canvas');c.width=8;c.height=8;const ctx=c.getContext('2d');ctx.fillStyle='#8bdfc4';ctx.fillRect(0,0,8,8);return c.toDataURL('image/png').split(',')[1]});
 const image={name:'test.png',mimeType:'image/png',buffer:Buffer.from(png,'base64')};
 await page.getByText('Import or replace mapping',{exact:true}).click();
 await page.locator('#studio-asset-id').fill('room');await page.locator('#studio-asset-file').setInputFiles(image);await saved(page,'Asset mapping imported.');
 await page.locator('#studio-asset-kind').selectOption('sprite');await page.locator('#studio-asset-id').fill('aria');await page.locator('#studio-asset-pose').fill('neutral');await page.locator('#studio-asset-file').setInputFiles(image);await expect(page.locator('#studio-asset-list')).toContainText('aria');
 await page.locator('#studio-asset-list [data-asset="sprite|aria|neutral"]').dragTo(page.locator('#studio-stage'),{targetPosition:{x:20,y:85}});
 await saved(page,'Sprite placed');await expect(page.locator('#studio-stage-slots .studio-sprite[data-slot=left] img')).toBeVisible();
 await page.locator('#studio-position').selectOption('right');await page.locator('#studio-sprite').selectOption('sprite|aria|neutral');
 await page.locator('#studio-scale').fill('120');await page.locator('#studio-opacity').fill('60');await page.locator('#studio-place-sprite').click();await saved(page,'Sprite placed');
 await expect(page.locator('#studio-stage-slots .studio-sprite[data-slot=right]')).toHaveCSS('opacity','0.6');
 const pcm=Buffer.alloc(44+16000);pcm.write('RIFF',0);pcm.writeUInt32LE(pcm.length-8,4);pcm.write('WAVEfmt ',8);pcm.writeUInt32LE(16,16);pcm.writeUInt16LE(1,20);pcm.writeUInt16LE(1,22);pcm.writeUInt32LE(8000,24);pcm.writeUInt32LE(16000,28);pcm.writeUInt16LE(2,32);pcm.writeUInt16LE(16,34);pcm.write('data',36);pcm.writeUInt32LE(16000,40);
 await page.locator('#studio-asset-kind').selectOption('audio');await page.locator('#studio-asset-id').fill('quiet');await page.locator('#studio-asset-file').setInputFiles({name:'quiet.wav',mimeType:'audio/wav',buffer:pcm});
 await expect(page.locator('#studio-audio-asset')).toHaveValue('quiet');
 await page.locator('#studio-audio-channel').selectOption('music');await page.locator('#studio-add-audio').click();await saved(page,'Audio cue added');
 await page.locator('#studio-timeline').getByRole('button',{name:'▶ quiet'}).click();await expect(page.locator('#studio-audition')).toBeVisible();await expect(page.locator('#studio-audition')).toHaveAttribute('src',/^data:audio\/wav/);
 await page.locator('#studio-preview-start').click();await expect(page.locator('#studio-preview-line')).toHaveText('The room wakes.');
 await expect(page.locator('#studio-preview-sprites .studio-sprite[data-slot=right]')).toHaveCSS('opacity','0.6');
 await page.locator('#studio-preview-audio').check();await expect(page.locator('#studio-preview-music')).toHaveAttribute('data-asset','quiet');
 const project=await exportProject(page),source=project.files.map(f=>f.source).join('\n');expect(source).toMatch(/show aria\|neutral\|right\ntransform aria\|0\|0\|120\|60/);expect(source).toContain('play music|quiet');
 await page.locator('#studio-beat').selectOption('1');await page.locator('#studio-stop-audio').click();await saved(page,'Stop cue added');
 await expect(page.locator('#studio-timeline')).toContainText('Stop');
 const finalProject=await exportProject(page);
 const fixture=testInfo.outputPath('portable-studio-fixture.json');await writeFile(fixture,JSON.stringify(finalProject));
 await testInfo.attach('portable-studio-fixture',{path:fixture,contentType:'application/json'});
 await page.reload();await expect(page.locator('#studio-status')).toContainText('saved locally');
 expect(await exportProject(page)).toEqual(finalProject);
 await page.locator('#studio-preview-start').click();await expect(page.locator('#studio-preview-line')).toHaveText('The room wakes.');
 await page.locator('#studio-preview-audio').check();await expect(page.locator('#studio-preview-music')).toHaveAttribute('data-asset','quiet');
 await page.locator('#studio-preview-next').click();await expect(page.locator('#studio-preview-music')).not.toHaveAttribute('data-asset','quiet');
 await page.setViewportSize({width:390,height:844});expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(390);
});
test('Studio imports existing multi-file portable projects losslessly and invalid edits keep the last valid draft',async({page})=>{
 await open(page);
 await line(page,'Narrator','My starting draft.');
 const original=await exportProject(page);
 const sample=JSON.parse(await readFile(new URL('../public/generated/a-place-at-the-table.json',import.meta.url),'utf8'));
 page.on('dialog',dialog=>dialog.accept());
 await page.locator('#studio-import').setInputFiles({name:'import.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(sample))});
 await saved(page,'Project imported');await expect(page.locator('#studio-title')).toHaveValue(sample.title);
 const imported=await exportProject(page);expect(imported.files).toEqual(sample.files);expect(imported.gallery).toEqual(sample.gallery);
 const key=a=>a.kind+'|'+a.id+'|'+a.pose;expect([...imported.assets].sort((a,b)=>key(a).localeCompare(key(b)))).toEqual([...sample.assets].sort((a,b)=>key(a).localeCompare(key(b))));
 await page.getByText('Advanced source editor',{exact:true}).click();
 const file=await page.locator('#studio-source-file').inputValue(),text=await page.locator('#studio-source').inputValue();
 await page.locator('#studio-source').fill(text+'\nscene start|duplicate\nend');await page.locator('#studio-apply-source').click();
 await saved(page,'Edit not applied:');await expect(page.locator('#studio-source')).toHaveValue(text+'\nscene start|duplicate\nend');
 expect((await exportProject(page)).files).toEqual(imported.files);
 await page.locator('#studio-discard-source').click();await expect(page.locator('#studio-source')).toHaveValue(text);expect(await page.locator('#studio-source-file').inputValue()).toBe(file);
 await page.locator('#studio-restore').click();await saved(page,'Previous Studio draft restored');expect((await exportProject(page)).files).toEqual(original.files);
 await page.locator('#studio-sample').selectOption('a-place-at-the-table');await page.locator('#studio-load-sample').click();await saved(page,'Sample loaded into Studio');await expect(page.locator('#studio-title')).toHaveValue(sample.title);
 await page.locator('#studio-import').setInputFiles({name:'bad.json',mimeType:'application/json',buffer:Buffer.from('{"format":"broken"}')});await saved(page,'Edit not applied:');await expect(page.locator('#studio-title')).toHaveValue(sample.title);
});
test('Studio offline draft preview, optional scripted runtime and bounded route checker survive reopen',async({page,context})=>{
 await open(page);await page.getByText('Advanced source editor',{exact:true}).click();
 await page.locator('#studio-source').fill('scene start|room\nscript vars.score = 4;\nsay A|Offline test\nchoice Yes|yes\nchoice No|no\nscene yes|room\nend\nscene no|room\nend\n');await page.locator('#studio-apply-source').click();await saved(page,'Source validated');
 await page.locator('#studio-preview-start').click();await expect(page.locator('#studio-preview-line')).toHaveText('Offline test');
 await expect(page.locator('#studio-offline')).toHaveText('Offline ready');await expect.poll(()=>page.evaluate(()=>!!navigator.serviceWorker.controller)).toBe(true);
 await context.setOffline(true);await page.reload();await expect(page.locator('#studio-status')).toContainText('saved locally');await expect(page.locator('#studio-graph button')).toHaveCount(3);
 await page.locator('#studio-preview-start').click();await expect(page.locator('#studio-preview-line')).toHaveText('Offline test');
 await page.getByText('Automated route checks',{exact:true}).click();await page.locator('#studio-test-routes').click();await expect(page.locator('#studio-route-status')).toContainText('Passed · 2 endings · 0 failures');
 await page.locator('#studio-preview-auto').check();
 await page.locator('#studio-dialogue-list .dialogue-card').getByRole('button',{name:'Edit line'}).click();await page.locator('#studio-dialogue-text').fill('Revised offline test');await page.locator('#studio-apply-dialogue').click();await saved(page,'Dialogue updated');
 await expect(page.locator('#studio-preview-line')).toHaveText('Revised offline test');
});
