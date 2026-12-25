import {test,expect} from '@playwright/test';

test('serial browser replay benchmark validates deterministic UI actions',async({page,context})=>{
 await page.emulateMedia({reducedMotion:'reduce'});
 const start=performance.now();
 await page.goto('./');
 await expect(page.locator('#next')).toBeEnabled();
 const startup=performance.now()-start;
 const cdp=await context.newCDPSession(page);
 await cdp.send('Performance.enable');
 async function metrics(){
  const result=await cdp.send('Performance.getMetrics');
  return Object.fromEntries(result.metrics.map(x=>[x.name,x.value]));
 }
 async function workload(){
  return page.evaluate(()=>{
   const click=id=>{
    const button=document.getElementById(id);
    if(button.disabled||button.hidden)throw new Error('Unexpected disabled command: '+id);
    button.click();
   };
   const start=performance.now();
   for(let i=0;i<100;i++){
    click('restart');click('next');click('next');
    const choices=document.querySelectorAll('#choices button');
    if(choices.length!==2)throw new Error('Expected two choices');
    choices[i%2].click();
    const text=document.getElementById('line').textContent;
    if(!text.includes(i%2?'sending signals':'recognize this seal'))throw new Error('Unexpected replay branch');
    click('back');
    if(document.querySelectorAll('#choices button').length!==2)throw new Error('Rollback mismatched choice group');
   }
   return performance.now()-start;
  });
 }
 await workload(); // warmup outside measurements
 const before=await metrics();
 const elapsed=[];
 for(let i=0;i<3;i++)elapsed.push(await workload());
 const after=await metrics();
 expect(elapsed.every(Number.isFinite)).toBe(true);
 expect(await page.locator('#choices button').count()).toBe(2);
 console.log(JSON.stringify({
  workload:'100 deterministic in-page reset/advance/choice/rollback cycles per run',
  startupAutomationMs:startup,serialReplayMs:elapsed,
  rendererTaskDurationSeconds:after.TaskDuration-before.TaskDuration,
  rendererScriptDurationSeconds:after.ScriptDuration-before.ScriptDuration,
  jsHeapBeforeBytes:before.JSHeapUsedSize,jsHeapAfterBytes:after.JSHeapUsedSize,
  note:'Synthetic synchronous DOM operations, not displayed frame time or whole-browser RAM.'
 }));
 await cdp.detach();
});
