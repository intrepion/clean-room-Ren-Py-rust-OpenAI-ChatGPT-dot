import { test, expect } from '@playwright/test';
async function run(page,source) {
 await page.goto('./');await expect(page.locator('#next')).toBeEnabled();
 await page.getByText('Edit story script').click();await page.locator('#script').fill(source);
 await page.locator('#run').click();await expect(page.locator('#notice')).not.toContainText('Error');
}
test('call-and-return, character aliases, formatted text and rich novel pages replay and restore',async({page})=>{
 const source='character iri|Iri\nscene start|harbor\nset day|1\ndialogue-mode novel\nspeak iri|Come in.\ncall visit\nsay-format Iri|Day ${day}: Home.\npage-break\ndialogue-mode bubble\nsay-rich Iri|A [strong]very[/strong] good day.\nend\nscene visit|tower\nadd day|1\nsay-rich Iri|Hello [em]friend[/em].\nreturn';
 await run(page,source);
 await expect(page.locator('#speaker')).toHaveText('Iri');
 await expect(page.locator('#stage')).toHaveAttribute('data-dialogue-mode','novel');
 await page.locator('#next').click();await expect(page.locator('#line em')).toHaveText('friend');
 await expect(page.locator('#novel-page')).toContainText('Come in.');
 await page.locator('#save').click();
 await page.locator('#next').click();await expect(page.locator('#line')).toHaveText('Day 2: Home.');
 await expect(page.locator('#novel-page')).toContainText('Hello friend.');
 await page.locator('#load').click();await expect(page.locator('#line em')).toHaveText('friend');
 await page.locator('#next').click();await page.locator('#next').click();
 await expect(page.locator('#stage')).toHaveAttribute('data-dialogue-mode','bubble');
 await expect(page.locator('#line strong')).toHaveText('very');
 await expect(page.locator('#novel-page')).toBeHidden();
 await page.locator('#back').click();await expect(page.locator('#line')).toHaveText('Day 2: Home.');
 await expect(page.locator('#stage')).toHaveAttribute('data-dialogue-mode','novel');
});
const puzzle='ui-template header|column\ntemplate-widget header|label-format|day|Day ${day}\nui-template room|anchor\ntemplate-embed room|header|hud|0|0|1000|200\ntemplate-widget room|hotspot|door|1|Inspect door\ntemplate-place room|door|0|200|500|800\ntemplate-widget room|hotspot|desk|2|Inspect desk\ntemplate-place room|desk|500|200|500|800\nui-template match|column\ntemplate-widget match|match|cup|1|2|Place the cup\nui-template entry|column\ntemplate-widget entry|entry|answer|1|2|Type a color\nscene start|harbor\nset day|1\nui-use room\nchoice Door|matching\nchoice Desk|answer\nscene matching|tower\nui-use match\nchoice Table|answer\nchoice Sink|wrong\nscene answer|harbor\nui-use entry\nchoice Red|right\nchoice Blue|wrong\nscene right|harbor\nsay Iri|Correct.\nend\nscene wrong|harbor\nsay Iri|Try another route.\nend';
test('nested hotspot board and genuine drag-to-target follow deterministic choices',async({page})=>{
 await run(page,puzzle);
 await expect(page.locator('[data-widget=hud-day]')).toHaveText('Day 1');
 const door=page.locator('[data-widget=door] button'),desk=page.locator('[data-widget=desk] button');
 const left=await door.boundingBox(),right=await desk.boundingBox();expect(left.x).toBeLessThan(right.x);
 await door.click();await expect(page.locator('.match-token')).toHaveText('Place the cup');
 await page.locator('.match-token').dragTo(page.getByRole('button',{name:'Table',exact:true}));
 await expect(page.getByLabel('Type a color',{exact:true})).toBeVisible();
 await page.locator('#back').click();
 await page.getByRole('button',{name:'Sink',exact:true}).focus();await page.keyboard.press('Enter');
 await expect(page.locator('#line')).toHaveText('Try another route.');
});
test('text entry validates finite choice, supports keyboard submission and narrow layout',async({page})=>{
 await page.setViewportSize({width:390,height:844});await run(page,puzzle);
 await page.getByRole('button',{name:'Inspect desk'}).click();
 const field=page.getByLabel('Type a color',{exact:true});await field.fill('purple');
 await page.getByRole('button',{name:'Submit answer'}).click();
 await expect(page.locator('#ui-entry-answer-status')).toContainText('Choose exactly one');
 await field.fill('red');await field.press('Enter');
 await expect(page.locator('#line')).toHaveText('Correct.');
 await page.locator('#back').click();await expect(field).toBeVisible();
 await field.fill('Blue');await page.getByRole('button',{name:'Submit answer'}).click();
 await expect(page.locator('#line')).toHaveText('Try another route.');
 expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(390);
});

test('duplicate localized answer labels remain independently selectable',async({page})=>{
 const source='translate es|Red|Color\ntranslate es|Blue|Color\nscene start|harbor\nui column\nwidget entry|answer|1|2|Type a color\nchoice Red|red\nchoice Blue|blue\nscene red|harbor\nsay Iri|Red result.\nend\nscene blue|harbor\nsay Iri|Blue result.\nend';
 await run(page,source);
 await page.getByText('Reading preferences').click();await page.locator('#story-language').selectOption('es');
 await page.getByLabel('Type a color',{exact:true}).fill('Color');await page.getByRole('button',{name:'Submit answer'}).click();
 await expect(page.locator('#ui-entry-answer-status')).toContainText('Choose exactly one');
 await page.getByRole('button',{name:'2. Color',exact:true}).click();
 await expect(page.locator('#line')).toHaveText('Blue result.');
});
