import {test,expect} from '@playwright/test';
const storyUrl=process.env.STORYLOOM_TIDE_EXPORT?'./':'./samples/tide-archive/';
async function reachNotebook(page,rich){
 let sawVideo=false,sawRig=false,sawClues=false;
 for(let i=0;i<110;i++){
  if(await page.locator('#authored-ui input[type=range]').isVisible())return {sawVideo,sawRig,sawClues};
  if(await page.locator('#rig-layer').isVisible())sawRig=true;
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
 let bytes=0;p.on('response',r=>{if(r.url().endsWith('.slb'))bytes=Number(r.headers()['content-length']||0);});
 try{
  await p.goto(storyUrl);await expect(p.locator('#next')).toBeEnabled();
  expect(bytes).toBe(0);
  await p.locator('#download-media').click();await expect(p.locator('#media-status')).toContainText('Verified offline library installed',{timeout:20000});
  await expect(p.locator('#custom-background')).toHaveAttribute('src',/^blob:/);
  await offline(p,rich);
  expect(await reachNotebook(p,true)).toMatchObject({sawVideo:true,sawRig:true,sawClues:true});
  const good=await finish(p,0);
  await p.reload();await expect(p.locator('#next')).toBeEnabled();await p.locator('#load').click();await expect(p.locator('#speaker')).toHaveText('THE END');
  await q.goto(storyUrl);await expect(q.locator('#next')).toBeEnabled();
  await offline(q,fallback);expect(await reachNotebook(q,false)).toMatchObject({sawVideo:true,sawClues:true});
  expect(await finish(q,0)).toEqual(good);
  await q.locator('#restart').click();await reachNotebook(q,false);
  const deferred=await finish(q,1);expect(deferred.save).not.toBe(good.save);
 }finally{await rich.close();await fallback.close();}
});
