import {expect, test, type Page} from '@playwright/test';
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
