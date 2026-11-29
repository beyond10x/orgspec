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
