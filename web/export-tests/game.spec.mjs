import {test,expect} from '@playwright/test';
import {readFile,readdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {join} from 'node:path';

test('standalone game is isolated, literal text safe, translated, saved and offline', async({page,context})=>{
 const errors=[];page.on('pageerror',e=>errors.push(e.message));
 await page.goto('./');
 await expect(page).toHaveTitle('The Paper Observatory');
 await expect(page.locator('#line')).toContainText('An original observatory.');
 await expect(page.locator('#line')).toContainText('</script><script>globalThis.storyloomInjected=true</script>');
 expect(await page.evaluate(()=>globalThis.storyloomInjected)).toBeUndefined();
 await expect(page.getByText('Edit story script')).toBeHidden();
 await expect(page.getByRole('link',{name:'Open Storyloom Studio →'})).toHaveCount(0);
 await expect(page.getByText('Inspect playing story')).toBeHidden();
 await expect(page.locator('#run')).toBeDisabled();
 await page.evaluate(()=>{localStorage.setItem('storyloom-v1-draft','external draft');localStorage.setItem('storyloom-v1-save','external save')});
 await page.locator('#next').click();
 await expect(page.locator('#speaker')).toHaveText('Night watch');
 await page.getByText('Reading preferences').click();
 await page.locator('#story-language').selectOption('es');
 await expect(page.getByRole('button',{name:'Abre la cúpula.',exact:true})).toBeVisible();
 await page.getByRole('button',{name:'Abre la cúpula.',exact:true}).click();
 await expect(page.locator('#line')).toHaveText('The stars are waiting.');
 await page.locator('#save').click();
 await expect(page.locator('#notice')).toContainText('Saved');
 expect(await page.evaluate(()=>[localStorage.getItem('storyloom-v1-draft'),localStorage.getItem('storyloom-v1-save')])).toEqual(['external draft','external save']);
 await page.locator('#back').click();
 await expect(page.locator('#speaker')).toHaveText('Night watch');
 await expect(page.locator('#offline')).toHaveText('Offline ready');
 await page.evaluate(async()=>{await navigator.serviceWorker.ready;if(!navigator.serviceWorker.controller)await new Promise(resolve=>navigator.serviceWorker.addEventListener('controllerchange',resolve,{once:true}));});
 await context.setOffline(true);
 await page.reload();
 await expect(page.locator('#line')).toContainText('An original observatory.');
 await page.locator('#load').click();
 await expect(page.locator('#line')).toHaveText('The stars are waiting.');
 expect(errors).toEqual([]);
});
test('export manifest covers every exact produced file and excludes the demo',async()=>{
 const root=process.env.STORYLOOM_OUT_DIR;
 const manifest=JSON.parse(await readFile(join(root,'MANIFEST.json'),'utf8'));
 expect(manifest.format).toBe('storyloom-web-game-v1');
 async function walk(dir,prefix=''){
  const result=[];
  for(const f of await readdir(dir,{withFileTypes:true})){
   const name=prefix+f.name;
   if(f.isDirectory())result.push(...await walk(join(dir,f.name),name+'/'));
   else result.push(name);
  }
  return result;
 }
 const files=(await walk(root)).filter(p=>p!=='MANIFEST.json').sort();
 expect(files).toEqual(Object.keys(manifest.files).sort());
 expect(files).not.toContain('generated/sample.loom');
 expect(files).not.toContain('generated/winter-signal.json');
 expect(files).not.toContain('samples/winter-signal/index.html');
 expect(files).not.toContain('generated/the-quiet-floor.json');
 expect(files).not.toContain('samples/the-quiet-floor/index.html');
 expect(files).not.toContain('studio/index.html');
 for(const file of files)expect(createHash('sha256').update(await readFile(join(root,file))).digest('hex')).toBe(manifest.files[file]);
});
