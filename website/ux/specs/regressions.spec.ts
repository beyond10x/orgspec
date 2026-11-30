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

type ControlLook = {name: string; disabled: boolean; fontPx: number; color: string; background: string; contrast: number; cue: boolean};

/** Size, colours, contrast against the effective background and the visible disabled cue of the playback controls. */
async function playbackControls(page: Page): Promise<ControlLook[]> {
  return page.getByRole('group', {name: 'Simulation playback'}).getByRole('button').evaluateAll(buttons => {
    const rgb = (c: string) => (c.match(/[\d.]+/g) ?? []).map(Number);
    const lum = ([r, g, b]: number[]) => {
      const f = (v: number) => { const s = v / 255; return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4; };
      return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b);
    };
    const backdrop = (el: Element | null): string => {
      for (let e = el; e; e = e.parentElement) {
        const c = getComputedStyle(e).backgroundColor;
        const v = rgb(c);
        if (v.length >= 3 && (v.length < 4 || v[3] > 0)) return c;
      }
      return 'rgb(255, 255, 255)';
    };
    return buttons.map(b => {
      const cs = getComputedStyle(b);
      const bg = backdrop(b);
      const [l1, l2] = [lum(rgb(cs.color)), lum(rgb(bg))].sort((x, y) => y - x);
      const cue = Array.from(b.querySelectorAll('[data-disabled-cue]')).some(c => (c as Element).checkVisibility({visibilityProperty: true, opacityProperty: true}));
      return {name: (b.textContent ?? '').trim(), disabled: (b as HTMLButtonElement).disabled, fontPx: parseFloat(cs.fontSize),
        color: cs.color, background: bg, contrast: (l1 + 0.05) / (l2 + 0.05), cue};
    });
  });
}

async function runStudio(page: Page, theme: 'light' | 'dark'): Promise<{running: ControlLook[]; complete: ControlLook[]}> {
  await page.emulateMedia({colorScheme: theme, reducedMotion: 'reduce'});
  await open(page, '/orgspec/docs/organizations/studio');
  const sim = page.getByRole('region', {name: 'Decision simulation'});
  await sim.getByRole('button', {name: 'Run simulation'}).click();
  await expect(sim.getByRole('status').filter({hasText: 'Simulation running.'})).toBeVisible();
  const running = await playbackControls(page);
  await sim.getByRole('button', {name: 'Finish run'}).click();
  await expect(sim.getByRole('status').filter({hasText: 'Run complete.'})).toBeVisible();
  return {running, complete: await playbackControls(page)};
}

test('UXF-006: the simulation controls are 14 px or more, take the theme colours and show disabled by more than shade', async ({page}) => {
  const light = await runStudio(page, 'light');
  const dark = await runStudio(page, 'dark');
  for (const [theme, states] of [['light', light], ['dark', dark]] as const) {
    for (const [state, controls] of Object.entries(states)) {
      expect(controls.map(c => c.name).sort(), `${theme} ${state}`).toEqual(['Finish run', 'Next day', 'Pause']);
      for (const c of controls) {
        const where = `${theme} ${state} "${c.name}"`;
        expect.soft(c.fontPx, `${where} font size`).toBeGreaterThanOrEqual(14);
        expect.soft(c.cue, `${where}: a visible disabled cue exactly when disabled (${c.disabled ? 'disabled' : 'enabled'})`).toBe(c.disabled);
        if (!c.disabled) expect.soft(c.contrast, `${where} contrast of ${c.color} on ${c.background}`).toBeGreaterThanOrEqual(4.5);
      }
    }
  }
  expect.soft(light.complete.every(c => c.disabled), 'all three disabled after the run').toBe(true);
  const enabled = (s: ControlLook[]) => s.find(c => c.name === 'Finish run')!;
  expect.soft(enabled(dark.running).color, 'dark theme colours differ from the light ones').not.toBe(enabled(light.running).color);
  // The larger controls still fit the narrowest viewport: the page does not scroll sideways at 390 px.
  await page.setViewportSize({width: 390, height: 844});
  await expect(page.getByRole('group', {name: 'Simulation playback'})).toBeVisible();
  const scroll = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect.soft(scroll, 'horizontal document scroll at 390x844 after the run').toBeLessThanOrEqual(1);
});

for (const vp of adapter.viewports.gating) {
  test(`UXF-007: the inputs of one row of each studio form start at one height at ${vp.name}`, async ({page}) => {
    await page.setViewportSize({width: vp.width, height: vp.height});
    await open(page, '/orgspec/docs/organizations/studio');
    for (const form of ['Decision simulation', 'Design experiment']) {
      const inputs = await page.getByRole('region', {name: form, exact: true}).locator('input[type="number"]').evaluateAll(els => els.map(el => {
        const field = el.closest('label')!;
        return {label: (field.textContent ?? '').trim(), row: Math.round(field.getBoundingClientRect().bottom), top: el.getBoundingClientRect().top};
      }));
      expect(inputs.length, `number inputs of ${form}`).toBeGreaterThanOrEqual(4);
      // A row of the grid: the fields that end at one height.
      const rows = new Map<number, typeof inputs>();
      for (const i of inputs) rows.set(i.row, [...(rows.get(i.row) ?? []), i]);
      expect([...rows.values()].some(r => r.length >= 2), `${form}: a row of at least two inputs`).toBe(true);
      for (const row of rows.values()) {
        const tops = row.map(i => i.top);
        expect.soft(Math.max(...tops) - Math.min(...tops), `${form}: top edges of ${row.map(i => `"${i.label}" ${Math.round(i.top)}`).join(', ')}`).toBeLessThanOrEqual(2);
      }
    }
  });
}

test('UXF-009: the KPI page has the name of its navbar item, sidebar entry and breadcrumb', async ({page}) => {
  await open(page, '/orgspec/docs/kpis-catalogue');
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
  expect(new Set(Object.values(names)).size, JSON.stringify(names)).toBe(1);
});

for (const path of ['/orgspec/', '/orgspec/docs/', '/orgspec/docs/blocks']) test(`UXF-009: every link of ${path} to the KPI page has the navbar's name`, async ({page}) => {
  await open(page, path);
  const names = await page.locator('a[href]').evaluateAll((els, nameSrc) => {
    const name = new Function(`return (${nameSrc})`)() as (el: Element) => string;
    return els.filter(a => {
      const u = new URL((a as HTMLAnchorElement).href);
      return u.pathname.replace(/\/$/, '') === '/orgspec/docs/kpis-catalogue' && u.hash === '';
    }).map(a => `${a.closest('nav, header, main, footer')?.tagName.toLowerCase() ?? 'body'}: ${name(a)}`);
  }, NAME.toString());
  const navbar = names.filter(n => n.startsWith('nav: '));
  expect(navbar.length, names.join('\n')).toBeGreaterThanOrEqual(1);
  expect([...new Set(names.map(n => n.split(': ')[1]))], names.join('\n')).toEqual([navbar[0].split(': ')[1]]);
});

for (const vp of adapter.viewports.gating) {
  test(`UXF-012: Run simulation is in view when a reader opens the studio from the examples at ${vp.name}`, async ({page}) => {
    await page.setViewportSize({width: vp.width, height: vp.height});
    await open(page, '/orgspec/docs/organizations');
    await page.locator('article').getByRole('link', {name: 'studio', exact: true}).click();
    await page.waitForURL(/\/organizations\/studio/);
    await settle(page);
    const button = await page.getByRole('button', {name: 'Run simulation', exact: true}).evaluate(el => {
      const r = el.getBoundingClientRect();
      const hit = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2);
      return {top: Math.round(r.top), bottom: Math.round(r.bottom), height: innerHeight, uncovered: !!hit && (hit === el || el.contains(hit))};
    });
    expect(button.top, `Run simulation ${JSON.stringify(button)}`).toBeGreaterThanOrEqual(0);
    expect(button.bottom, `Run simulation ${JSON.stringify(button)}`).toBeLessThanOrEqual(button.height);
    expect(button.uncovered, 'Run simulation uncovered at its centre').toBe(true);
  });
}

type TextLook = {what: string; text: string; px: number; upper: boolean};

/** Computed size and case of the elements that hold the simulator's and the experiment's results. */
async function resultText(page: Page, selector: string, what: string): Promise<TextLook[]> {
  return page.locator(selector).evaluateAll((els, w) => els.filter(el => (el.textContent ?? '').trim() !== '').map(el => {
    const cs = getComputedStyle(el);
    return {what: w, text: (el.textContent ?? '').trim().replace(/\s+/g, ' ').slice(0, 40), px: parseFloat(cs.fontSize), upper: cs.textTransform === 'uppercase'};
  }), what);
}

test('UXF-011: the results of the studio simulation and experiment are 14 px or more, variant names in their own case, in both themes', async ({page}) => {
  for (const theme of adapter.themes) {
    await page.emulateMedia({colorScheme: theme, reducedMotion: 'reduce'});
    await open(page, '/orgspec/docs/organizations/studio');
    const sim = page.getByRole('region', {name: 'Decision simulation'});
    await sim.getByRole('button', {name: 'Run simulation'}).click();
    await sim.getByRole('button', {name: 'Finish run'}).click();
    await expect(sim.getByRole('status').filter({hasText: 'Run complete.'})).toBeVisible();
    const exp = page.getByRole('region', {name: 'Design experiment'});
    await exp.getByRole('button', {name: 'Run experiment'}).click();
    await expect(exp.getByRole('status').filter({hasText: 'Experiment complete.'})).toBeVisible();

    const looks = [
      // Result labels and their values with their units: the tiles of the simulation ("Completed", "Pending", "Mean wait").
      ...await resultText(page, 'section[aria-labelledby] dl[class*="metrics"] :is(dt, dd, dd *)', 'result tile'),
      // The headline values of the trend tiles ("97 pending", "5 decisions/day", "Median 7.9 days").
      ...await resultText(page, 'section[aria-labelledby] figure figcaption span', 'trend value'),
      // The column and row headers and the cells of the daily table and of the variant table.
      ...await resultText(page, 'section[aria-labelledby] table :is(th, td)', 'table'),
    ];
    expect(looks.some(l => l.what === 'result tile'), 'result tiles found').toBe(true);
    expect(looks.some(l => l.what === 'trend value'), 'trend values found').toBe(true);
    expect(looks.some(l => /\(baseline\)$/i.test(l.text)), 'the baseline variant found').toBe(true);
    for (const l of looks) {
      expect.soft(l.px, `${theme} ${l.what} "${l.text}" font size`).toBeGreaterThanOrEqual(14);
      expect.soft(l.upper, `${theme} ${l.what} "${l.text}" in upper case`).toBe(false);
    }
  }
});
