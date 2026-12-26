import {test,expect} from '@playwright/test';
const storyUrl=process.env.STORYLOOM_TIDE_EXPORT?'./':'./samples/tide-archive/';
async function reachNotebook(page,rich){
 let sawVideo=false,sawRig=false,sawClues=false,sawTop=false,sawPortrait=false,sawMusic=false,sawSound=false,sawVoice=false;
 for(let i=0;i<110;i++){
  if(await page.locator('#authored-ui input[type=range]').isVisible())return {sawVideo,sawRig,sawClues,sawTop,sawPortrait,sawMusic,sawSound,sawVoice};
  if(await page.locator('#rig-layer').isVisible()){
   sawRig=true;
   // The paper textures are cream/ochre rather than the old gray/teal fallback.
   await expect.poll(()=>page.locator('#rig-layer').evaluate(c=>{
    const d=c.getContext('2d').getImageData(0,0,c.width,c.height).data;
    for(let i=0;i<d.length;i+=4)if(d[i+3]>200&&d[i]>180&&d[i+1]>130&&d[i+2]<190&&d[i]>d[i+2]+20)return true;
    return false;
   })).toBe(true);
  }
  if(await page.locator('.custom-sprite:not([hidden])').count()){
   sawPortrait=true;await expect.poll(()=>page.locator('.custom-sprite:not([hidden])').first().evaluate(img=>img.naturalWidth)).toBeGreaterThan(0);
  }
  if(await page.locator('#stage').getAttribute('data-panel')==='top')sawTop=true;
  if(!sawMusic&&await page.locator('#music-audio').getAttribute('data-asset')==='archive-air'){
   await expect.poll(()=>page.locator('#music-audio').evaluate(a=>a.currentTime)).toBeGreaterThan(0);sawMusic=true;
  }
  if(!sawSound&&await page.locator('#sound-audio').getAttribute('data-asset')==='paper'){
   await expect.poll(()=>page.locator('#sound-audio').evaluate(a=>a.currentTime)).toBeGreaterThan(0);sawSound=true;
  }
  if(!sawVoice&&await page.locator('#voice-audio').getAttribute('data-asset')==='fold-name'){
   await expect.poll(()=>page.locator('#voice-audio').evaluate(a=>a.currentTime)).toBeGreaterThan(0);sawVoice=true;
  }
  if(await page.locator('#speaker').textContent()==='Note'){
   await expect(page.locator('#line')).toHaveText('TIDE RECORD — Evening shift');
  }
  if(await page.locator('#authored-ui progress').isVisible())sawClues=true;
  if(await page.locator('#video-panel').isVisible()){
   sawVideo=true;
   await expect(page.locator('#video-caption')).toContainText('07:20');
   if(rich){
    await expect(page.locator('#video-play')).toBeEnabled();
    await page.locator('#video-seek').fill('1500');
    await expect(page.locator('#video-canvas')).toHaveAttribute('data-frame','18');
    await page.locator('#video-skip').click();
   }else await expect(page.locator('#video-play')).toBeDisabled();
  }
  const custom=page.locator('[data-ui-advance]');
  if(await custom.isVisible())await custom.click();
  else if(await page.locator('#next').isVisible())await page.locator('#next').click();
  else if(await page.getByRole('button',{name:'Take a wax sleeve.',exact:true}).isVisible())await page.getByRole('button',{name:'Take a wax sleeve.',exact:true}).click();
  else if(await page.getByRole('button',{name:'Protect the original strip.',exact:true}).isVisible())await page.getByRole('button',{name:'Protect the original strip.',exact:true}).click();
  else throw Error('Unexpected interaction: '+await page.locator('#line').textContent());
 }
 throw Error('Notebook not reached');
}
async function finish(page,choice){
 await page.locator('#authored-ui input[type=range]').fill(String(choice));
 await page.locator('#authored-ui button').filter({hasText:'Submit:'}).click();
 for(let i=0;i<30;i++){
  const line=await page.locator('#line').textContent();
  if(line.includes('RECORD RECOVERED')||line.includes('RECORD DEFERRED')){
   await page.locator('#next').click();await expect(page.locator('#speaker')).toHaveText('THE END');break;
  }
  if(await page.locator('#next').isVisible())await page.locator('#next').click();
  else if(await page.getByRole('button',{name:'Mark the record uncertain and notify the courier'}).isVisible())await page.getByRole('button',{name:'Mark the record uncertain and notify the courier'}).click();
  else throw Error('Unexpected ending: '+line);
 }
 await expect(page.locator('#speaker')).toHaveText('THE END');await page.locator('#save').click();
 return page.evaluate(()=>JSON.parse(localStorage.getItem('storyloom-v1-save-'+document.body.dataset.game)));
}
async function offline(page,context){
 await expect(page.locator('#offline')).toHaveText('Offline ready');
 await page.evaluate(async()=>{await navigator.serviceWorker.ready;if(!navigator.serviceWorker.controller)await new Promise(r=>navigator.serviceWorker.addEventListener('controllerchange',r,{once:true}));});
 await context.setOffline(true);
}
test('The Tide Archive rich and fallback routes share an exact offline result',async({browser,baseURL})=>{
 test.setTimeout(90000);
 const rich=await browser.newContext({baseURL}),p=await rich.newPage(),fallback=await browser.newContext({baseURL,reducedMotion:'reduce'}),q=await fallback.newPage();
 let downloads=0,fallbackDownloads=0;
 p.on('request',r=>{if(r.url().endsWith('.slb'))downloads++;});
 q.on('request',r=>{if(r.url().endsWith('.slb'))fallbackDownloads++;});
 try{
  await p.goto(storyUrl);await expect(p.locator('#next')).toBeEnabled();
  expect(downloads).toBe(0);
  await expect(p.locator('#custom-background')).toHaveAttribute('src',/^data:image\/png/);
  await p.getByText('Reading preferences').click();
  await p.locator('#story-language').selectOption('es-MX');
  await expect(p.locator('#line')).toContainText('Al final del rompeolas');
  await expect(p.locator('#speaker')).toHaveText('Narradora');
  await p.locator('#story-language').selectOption('default');
  await expect(p.locator('#line')).toContainText('At the end of the breakwater');
  await expect(p.locator('#speaker')).toHaveText('Narrator');
  await p.locator('#download-media').click();await expect(p.locator('#media-status')).toContainText('Verified offline library installed',{timeout:20000});
  await expect(p.locator('#custom-background')).toHaveAttribute('src',/^blob:/);
  expect(downloads).toBe(1);
  await p.getByText('Audio controls').click();
  await p.locator('#audio-toggle').click();
  await expect(p.locator('#music-audio')).toHaveAttribute('data-asset','archive-air');
  await offline(p,rich);
  expect(await reachNotebook(p,true)).toMatchObject({sawVideo:true,sawRig:true,sawClues:true,sawTop:true,sawPortrait:true,sawMusic:true,sawSound:true,sawVoice:true});
  const good=await finish(p,0);
  await p.reload();await expect(p.locator('#next')).toBeEnabled();await p.locator('#load').click();await expect(p.locator('#speaker')).toHaveText('THE END');
  await q.goto(storyUrl);await expect(q.locator('#next')).toBeEnabled();
  await offline(q,fallback);expect(await reachNotebook(q,false)).toMatchObject({sawVideo:true,sawClues:true,sawRig:true,sawPortrait:true,sawTop:true});
  expect(await finish(q,0)).toEqual(good);
  await q.locator('#restart').click();await reachNotebook(q,false);
  const deferred=await finish(q,1);expect(deferred.save).not.toBe(good.save);
  expect(fallbackDownloads).toBe(0);
 }finally{await rich.close();await fallback.close();}
});
