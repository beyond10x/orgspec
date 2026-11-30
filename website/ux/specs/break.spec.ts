import {expect, test, type Page} from '@playwright/test';
import {adapter, taskTests, type Task} from '../lib/adapter';
import {installShiftObserver, keyboardByTabOrder, keyboardPass, readingLoad, ScreenOnlyUser} from '../lib/bot';
import {alwaysVisible, axe, blockExternal, overflow, reducedMotion, settle, truncation} from '../lib/checks';

// Break-tests: each check of the layout contract and of the screen-only user is shown to fail on a page broken on
// purpose, in this browser, against the local build. Hermetic: nothing leaves the local server.
const PAGE = '/orgspec/docs/getting-started';

test.beforeEach(async ({page, context}) => {
  const blocked = await blockExternal(context);
  await page.setViewportSize({width: 1366, height: 768});
  await page.emulateMedia({colorScheme: 'light', reducedMotion: 'reduce'});
  test.info().annotations.push({type: 'blocked', description: String(blocked.count)});
});

async function open(page: Page): Promise<void> {
  await page.goto(PAGE);
  await settle(page);
}

async function inject(page: Page, html: string): Promise<void> {
  await page.evaluate(h => document.querySelector('article')!.insertAdjacentHTML('afterbegin', h), html);
  await settle(page);
}

test('break overflow: a wide element scrolls the document', async ({page}) => {
  await open(page);
  expect((await overflow(page)).documentScroll).toBe(0);
  await inject(page, '<div data-break style="width:3000px;height:10px;background:red">wide</div>');
  expect((await overflow(page)).documentScroll).toBeGreaterThan(0);
});

test('break overflow: text that does not wrap runs past its box', async ({page}) => {
  await open(page);
  expect((await overflow(page)).spills).toEqual([]);
  await inject(page, '<div data-break style="width:200px;white-space:nowrap">' + 'unbreakable_'.repeat(6) + '</div>');
  const o = await overflow(page);
  expect(o.documentScroll).toBe(0);
  expect(o.spills.join('\n')).toContain('unbreakable_');
});

test('break always-visible: a layer over the navbar covers it', async ({page}) => {
  await open(page);
  expect(await alwaysVisible(page, 'top')).toEqual([]);
  await page.evaluate(() => document.body.insertAdjacentHTML('beforeend',
    '<div data-break style="position:fixed;inset:0 0 auto 0;height:80px;z-index:10000;background:white"></div>'));
  const problems = await alwaysVisible(page, 'top');
  expect(problems.some(p => p.startsWith('navbar@top: covered at its centre'))).toBe(true);
  expect(problems.some(p => p.startsWith('theme-toggle@top: covered at its centre'))).toBe(true);
});

test('break always-visible: a sidebar pushed out of the viewport', async ({page}) => {
  await open(page);
  await page.evaluate(() => { document.querySelector<HTMLElement>('nav[aria-label="Docs sidebar"]')!.style.transform = 'translateY(-200px)'; });
  expect(await alwaysVisible(page, 'top')).toContain('sidebar@top: outside the viewport at the top');
});

test('break axe: text without contrast is a serious violation', async ({page}) => {
  await open(page);
  const before = await axe(page);
  await inject(page, '<p data-break style="color:#777;background:#888">Text of too little contrast.</p>');
  const after = await axe(page);
  expect(after.rules).toContain('color-contrast');
  expect(after.serious).toBeGreaterThan(before.serious);
});

test('budget axe: a pass runs in the page itself and opens no other page', async ({page, context}) => {
  // @axe-core/playwright by default runs axe.runPartial in each frame and axe.finishRun in a blank page it opens per
  // pass; on this site (no frames) that page took about three quarters of each pass's time (ux/README.md § Gates).
  await open(page);
  let opened = 0;
  context.on('page', () => { opened += 1; });
  await axe(page);
  expect(opened, 'pages opened by one axe pass').toBe(0);
});

test('break truncation: an ellipsis without the full value', async ({page}) => {
  await open(page);
  expect(await truncation(page)).toEqual([]);
  const long = 'A heading so long that the box cuts it off with an ellipsis';
  await inject(page, `<div data-break style="width:120px;overflow:hidden;white-space:nowrap;text-overflow:ellipsis">${long}</div>`);
  expect((await truncation(page)).length).toBe(1);
  await page.evaluate(t => document.querySelector('[data-break]')!.setAttribute('title', t), long);
  expect(await truncation(page)).toEqual([]);
});

test('break reduced motion: an endless animation runs although motion is reduced', async ({page}) => {
  await open(page);
  expect(await reducedMotion(page)).toEqual([]);
  await inject(page, '<style>@keyframes ux-break{to{transform:rotate(360deg)}}</style><div data-break style="animation:ux-break 1s linear infinite">spin</div>');
  expect((await reducedMotion(page)).join('\n')).toContain('ux-break');
});

const kpiTask: Task = adapter.tasks.find(t => t.id === 'kpi-catalogue')!;

test('break screen-only: a control covered at its centre is not used', async ({page}) => {
  await page.addInitScript(() => {
    const cover = () => document.body?.insertAdjacentHTML('beforeend',
      '<div data-break style="position:fixed;inset:0;z-index:10000;background:rgba(255,255,255,0.01)"></div>');
    document.addEventListener('DOMContentLoaded', cover);
  });
  const pass = await new ScreenOnlyUser(page, 'break').run(kpiTask, adapter.site.start);
  expect(pass.completed).toBe(false);
  expect(pass.reason).toContain('no visible control link "KPIs"');
  expect(pass.actions).toBe(0);
});

test('break screen-only: a task whose truth is elsewhere is not complete', async ({page}) => {
  const wrong: Task = {...kpiTask, truth: {...kpiTask.truth, path: '/orgspec/docs/getting-started'}};
  const pass = await new ScreenOnlyUser(page, 'break').run(wrong, adapter.site.start);
  expect(pass.completed).toBe(false);
  expect(pass.reason).toContain('ended on /orgspec/docs/kpis-catalogue');
});

test('break keyboard: a control Tab cannot reach fails the keyboard pass', async ({page}) => {
  const pass = await new ScreenOnlyUser(page, 'break').run(kpiTask, adapter.site.start);
  expect(pass.completed).toBe(true);
  expect((await keyboardPass(page, kpiTask, pass.acted, adapter.site.start)).completed).toBe(true);
  await page.addInitScript(() => {
    new MutationObserver(() => {
      for (const a of Array.from(document.querySelectorAll('a'))) if (a.textContent === 'KPIs' && a.tabIndex !== -1) a.tabIndex = -1;
    }).observe(document, {subtree: true, childList: true});
  });
  const kb = await keyboardPass(page, kpiTask, pass.acted, adapter.site.start);
  expect(kb.completed).toBe(false);
  expect(kb.reason).toContain('Tab never reached link "KPIs"');
});

test('budget keyboard: the Tab loop finds its target again only after the page changed', async ({page}) => {
  // Finding the target by role and name on every Tab cost about twice the Tab itself (ux/README.md § The screen-only
  // user); the loop keeps the elements it found and finds them again only after a DOM mutation.
  const pass = await new ScreenOnlyUser(page, 'budget').run(kpiTask, adapter.site.start);
  const kb = await keyboardPass(page, kpiTask, pass.acted, adapter.site.start);
  expect(kb.completed).toBe(true);
  expect(kb.keys).toBeGreaterThan(2);
  expect(kb.resolves, 'times the target of the one control was looked up').toBe(1);
});

test('break keyboard by tab order: a link Tab reaches in one theme only makes the second theme run its keyboard pass', async ({page}) => {
  const light = await new ScreenOnlyUser(page, 'break').run(kpiTask, adapter.site.start);
  const kb = await keyboardPass(page, kpiTask, light.acted, adapter.site.start);
  await page.emulateMedia({colorScheme: 'dark', reducedMotion: 'reduce'});
  const same = await new ScreenOnlyUser(page, 'break').run(kpiTask, adapter.site.start);
  expect(keyboardByTabOrder(light, kb, same)?.keys).toBe(kb.keys);
  // The brand link of the navbar is shown in light only: one Tab fewer in dark, so the light count does not hold there.
  await page.addInitScript(() => document.addEventListener('DOMContentLoaded', () => document.head.insertAdjacentHTML('beforeend',
    '<style>[data-theme="dark"] .navbar__brand { display: none !important; }</style>')));
  const dark = await new ScreenOnlyUser(page, 'break').run(kpiTask, adapter.site.start);
  expect(dark.completed).toBe(true);
  expect(keyboardByTabOrder(light, kb, dark)).toBeUndefined();
});

test('budget tasks: the gate replays a task once per viewport and theme, and its keyboard pass once per viewport', () => {
  // Light and dark gave the same value of every key in every scenario of R-01 and R-02. The second theme's keyboard pass
  // is replaced by its tab order compared with the first theme's at every moment (keyboardByTabOrder); a round runs both.
  const gate = taskTests(adapter, 'gate');
  expect(gate.length).toBe(adapter.tasks.length * adapter.viewports.gating.length);
  for (const t of gate) {
    expect(t.themes).toEqual(adapter.themes);
    expect(t.keyboard).toEqual([adapter.themes[0]]);
  }
  for (const t of taskTests(adapter, 'round')) expect(t.keyboard).toEqual(adapter.themes);
});

test('break layout shift: content pushed down after load is counted', async ({page}) => {
  await installShiftObserver(page);
  await open(page);
  expect(await page.evaluate(() => (window as unknown as {__uxShift: number}).__uxShift)).toBe(0);
  await page.evaluate(async () => {
    await new Promise(r => setTimeout(r, 600));
    document.querySelector('article')!.insertAdjacentHTML('afterbegin', '<div style="height:300px">late banner</div>');
    await new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)));
  });
  expect(await page.evaluate(() => (window as unknown as {__uxShift: number}).__uxShift)).toBeGreaterThan(0.05);
});

test('break reading load: more words in view count more', async ({page}) => {
  await open(page);
  const before = await readingLoad(page);
  await inject(page, `<p data-break style="position:fixed;top:100px;left:400px;width:400px;z-index:5;background:white">${"word ".repeat(100)}</p>`);
  expect(await readingLoad(page)).toBeGreaterThan(before);
});
