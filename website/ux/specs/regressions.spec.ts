import fs from 'node:fs';
import path from 'node:path';
import {expect, test, type Page} from '@playwright/test';
import {adapter, repoRoot} from '../lib/adapter';
import {blockExternal, settle} from '../lib/checks';

// Regression assets of findings (ux/findings/UXF-nnn.md, field regression_asset): each test failed on the site before
// the finding's fix and passes after it. Against the local build, hermetic.

test.beforeEach(async ({page, context}) => {
  await blockExternal(context);
  await page.setViewportSize({width: 1366, height: 768});
  await page.emulateMedia({colorScheme: 'light', reducedMotion: 'reduce'});
});

async function open(page: Page, path: string): Promise<void> {
  await page.goto(path);
  await settle(page);
}

/**
 * The name an element shows for the page it opens: its text without the parts hidden from assistive technology; for a
 * previous/next link of the docs pagination, its label without the sublabel "Previous" or "Next".
 */
const NAME = (el: Element): string => {
  const label = el.querySelector('.pagination-nav__label');
  const copy = (label ?? el).cloneNode(true) as Element;
  for (const hidden of Array.from(copy.querySelectorAll('[aria-hidden="true"]'))) hidden.remove();
  return (copy.textContent ?? '').replace(/\s+/g, ' ').trim();
};

for (const path of ['/orgspec/', '/orgspec/docs/']) test(`UXF-004: every link of ${path} to the getting-started page has one name`, async ({page}) => {
  await open(page, path);
  const names = await page.locator('a[href]').evaluateAll((els, nameSrc) => {
    const name = new Function(`return (${nameSrc})`)() as (el: Element) => string;
    // A link with a fragment points at a section of the page, not at the page.
    return els.map(a => new URL((a as HTMLAnchorElement).href)).map((u, i) => ({u, a: els[i]}))
      .filter(({u}) => u.pathname.replace(/\/$/, '') === '/orgspec/docs/getting-started' && u.hash === '').map(({a}) => a)
      .map(a => `${a.closest('nav, header, main, footer')?.tagName.toLowerCase() ?? 'body'}: ${name(a)}`);
  }, NAME.toString());
  expect(names.length).toBeGreaterThanOrEqual(2);
  expect([...new Set(names.map(n => n.split(': ')[1]))], names.join('\n')).toEqual(['Getting started']);
});

test('UXF-004: the examples page has the name of its navbar item, sidebar category and breadcrumb', async ({page}) => {
  await open(page, '/orgspec/docs/organizations');
  const names = await page.evaluate(nameSrc => {
    const name = new Function(`return (${nameSrc})`)() as (el: Element) => string;
    const one = (sel: string) => { const el = document.querySelector(sel); return el ? name(el) : `(no ${sel})`; };
    return {
      navbar: one('nav[aria-label="Main"] a.navbar__link--active'),
      sidebar: one('nav[aria-label="Docs sidebar"] .menu__link--active'),
      breadcrumb: one('nav[aria-label="Breadcrumbs"] .breadcrumbs__item--active'),
      h1: one('article h1'),
      title: document.title.split(' | ')[0],
    };
  }, NAME.toString());
  expect(names).toEqual({navbar: 'Example designs', sidebar: 'Example designs', breadcrumb: 'Example designs', h1: 'Example designs', title: 'Example designs'});
});

/** The domain names of blocks/: the `domain:` line of every block file. */
function domainsOfBlocks(): string[] {
  const root = path.join(repoRoot, 'blocks');
  return fs.readdirSync(root).filter(d => /^\d+-/.test(d)).flatMap(d => fs.readdirSync(path.join(root, d))
    .filter(f => f.endsWith('.yaml'))
    .map(f => /^domain:\s*(\S+)/m.exec(fs.readFileSync(path.join(root, d, f), 'utf8'))?.[1] ?? `(no domain in ${d}/${f})`)).sort();
}

for (const vp of adapter.viewports.gating) {
  test(`UXF-005: from the Building blocks index every domain of blocks/ has a link in view at ${vp.name}`, async ({page}) => {
    await page.setViewportSize({width: vp.width, height: vp.height});
    await open(page, '/orgspec/docs/blocks');
    const domains = domainsOfBlocks();
    expect(domains.length).toBeGreaterThan(30);
    const missing: string[] = [];
    for (const name of domains) {
      const inView = await page.getByRole('link', {name, exact: true}).evaluateAll(els => els.some(el => {
        const r = el.getBoundingClientRect();
        if (r.width === 0 || r.top < 0 || r.left < 0 || r.bottom > innerHeight || r.right > document.documentElement.clientWidth) return false;
        const hit = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2);
        return !!hit && (hit === el || el.contains(hit));
      }));
      if (!inView) missing.push(name);
    }
    expect(missing, `domains without a link in view on /orgspec/docs/blocks at ${vp.name}`).toEqual([]);
  });
}

/** Digits before the decimal point of the first number in a text ("1,108,620" has 7, "12.8 days" has 2). */
const intDigits = (text: string): number => (/(\d[\d,]*)/.exec(text)?.[1] ?? '').replace(/,/g, '').length;
/** The unit a column header names in parentheses: "Mean wait (days)" names "days". */
const unitOf = (header: string): string => /\(([^)]+)\)\s*$/.exec(header)?.[1] ?? `(no unit in "${header}")`;

/** The text of every cell of the columns whose header matches, with each header, of the table with that caption. */
async function columns(page: Page, table: string, header: RegExp): Promise<Array<{header: string; cells: string[]}>> {
  // By its caption: the daily table sits in a closed disclosure, out of the accessibility tree until it is opened.
  return page.locator('table', {has: page.locator('caption', {hasText: table})}).evaluate((t, [src, flags]) => {
    const re = new RegExp(src, flags);
    const heads = Array.from((t as HTMLTableElement).tHead!.rows[0].cells);
    return heads.map((h, i) => ({h, i})).filter(({h}) => re.test(h.textContent ?? '')).map(({h, i}) => ({
      header: (h.textContent ?? '').trim(),
      cells: Array.from((t as HTMLTableElement).tBodies[0].rows).map(r => (r.cells[i].textContent ?? '').trim()),
    }));
  }, [header.source, header.flags]);
}

test('UXF-003: the studio simulation states waits in one unit per table, at most 4 digits before the decimal point', async ({page}) => {
  await open(page, '/orgspec/docs/organizations/studio');
  const sim = page.getByRole('region', {name: 'Decision simulation'});
  await sim.getByRole('button', {name: 'Run simulation'}).click();
  await sim.getByRole('button', {name: 'Finish run'}).click();
  await expect(sim.getByRole('status').filter({hasText: 'Run complete.'})).toBeVisible();

  const tile = (await sim.getByRole('figure', {name: 'Decision latency'}).locator('figcaption span').textContent()) ?? '';
  expect.soft(intDigits(tile), `latency tile "${tile}"`).toBeLessThanOrEqual(4);
  const simAxis = (await sim.getByRole('figure', {name: 'Decision latency'}).evaluate(f => Array.from(f.querySelectorAll('[aria-hidden="true"] span')).map(x => x.textContent ?? ''))).filter(t => /\d/.test(t) && !/^Day /.test(t));
  for (const t of simAxis) expect.soft(t, 'latency axis label: a plain number of at most 4 digits').toMatch(/^\d{1,4}(\.\d)?$/);
  const meanWait = (await sim.locator('dt').filter({hasText: /^Mean wait$/}).locator('+ dd').textContent()) ?? '';
  expect.soft(intDigits(meanWait), `mean wait tile "${meanWait}"`).toBeLessThanOrEqual(4);

  const daily = await columns(page, 'Requests per day', /latency|wait/i);
  expect(daily.length).toBe(2);
  expect.soft(new Set(daily.map(c => unitOf(c.header))).size, daily.map(c => c.header).join(' | ')).toBe(1);
  for (const c of daily) for (const cell of c.cells) expect.soft(intDigits(cell), `${c.header}: "${cell}"`).toBeLessThanOrEqual(4);

  const exp = page.getByRole('region', {name: 'Design experiment'});
  await exp.getByRole('button', {name: 'Run experiment'}).click();
  await expect(exp.getByRole('status').filter({hasText: 'Experiment complete.'})).toBeVisible();
  const variants = await columns(page, 'Variant results', /latency|change/i);
  expect(variants.length).toBe(2);
  const unit = unitOf(variants.find(c => /latency/i.test(c.header))!.header);
  for (const c of variants) {
    for (const cell of c.cells) {
      expect.soft(intDigits(cell), `${c.header}: "${cell}"`).toBeLessThanOrEqual(4);
      if (/shorter|longer/.test(cell)) expect.soft(cell, `${c.header} in the unit of the table, ${unit}`).toContain(` ${unit} `);
    }
  }
  const axis = (await exp.locator('figure').first().evaluate(f => Array.from(f.querySelectorAll('[aria-hidden="true"] span')).map(s => s.textContent ?? ''))).filter(t => /\d/.test(t) && !/^Day /.test(t));
  for (const t of axis) expect.soft(t, 'axis label: a plain number of at most 4 digits').toMatch(/^\d{1,4}(\.\d)?$/);
});
