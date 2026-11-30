import {expect, test} from '@playwright/test';
import {adapter, describeFailures, mode, sitePages, writeResult, type Failure, type Viewport} from '../lib/adapter';
import {alwaysVisible, axe, blockExternal, mediaSignature, overflow, reducedMotion, settle, setTheme, truncation, type AxeOutcome} from '../lib/checks';

// L2 layout contract: every page of the sitemap, at every gating viewport, in every theme; one page load per page,
// the viewport and the colour scheme change in place. axe-core runs once per theme and responsive layout: two
// viewports whose style sheets match the same @media rules share one axe result. A round (UX_MODE=round) adds one
// test per page and measured-only viewport, recorded without gating.
type Group = {suffix: string; viewports: Viewport[]; gating: boolean};
const groups: Group[] = [
  {suffix: '', viewports: adapter.viewports.gating, gating: true},
  ...(mode === 'round' ? adapter.viewports.measured.map(v => ({suffix: `@${v.name}`, viewports: [v], gating: false})) : []),
];

for (const path of sitePages()) {
  for (const group of groups) {
    test(`L2 ${path}${group.suffix}`, async ({page, context}) => {
      const blocked = await blockExternal(context);
      await page.setViewportSize({width: group.viewports[0].width, height: group.viewports[0].height});
      await page.emulateMedia({colorScheme: adapter.themes[0], reducedMotion: 'reduce'});
      await page.goto(path);
      await settle(page);
      const failures: Failure[] = [];
      const metrics: Record<string, number> = {};
      const add = (key: string, n: number) => { metrics[key] = (metrics[key] ?? 0) + n; };
      const axeMs: number[] = [];
      const axeByLayout = new Map<string, AxeOutcome>();
      let axeReused = 0;
      for (const vp of group.viewports) {
        await page.setViewportSize({width: vp.width, height: vp.height});
        for (const theme of adapter.themes) {
          await setTheme(page, theme);
          await page.evaluate(() => window.scrollTo(0, 0));
          await settle(page);
          const at = {page: path, viewport: vp.name, theme};

          const o = await overflow(page);
          const overflowCount = (o.documentScroll > 0 ? 1 : 0) + o.spills.length;
          add('overflow.count', overflowCount);
          if (overflowCount > 0) {
            failures.push({...at, gate: 'overflow', detail: [o.documentScroll > 0 ? `document scrolls ${o.documentScroll}px` : '', ...o.spills].filter(Boolean).slice(0, 5).join('; ')});
          }

          const visibleTop = await alwaysVisible(page, 'top');
          await page.evaluate(() => window.scrollTo(0, Math.max(0, (document.documentElement.scrollHeight - innerHeight) / 2)));
          await settle(page);
          const visibleMid = await alwaysVisible(page, 'mid');
          await page.evaluate(() => window.scrollTo(0, 0));
          for (const p of [...visibleTop, ...visibleMid]) failures.push({...at, gate: 'always-visible', detail: p});
          add('always_visible.count', visibleTop.length + visibleMid.length);

          const cut = await truncation(page);
          for (const c of cut) failures.push({...at, gate: 'truncation', detail: c});
          add('truncation.count', cut.length);

          const motion = await reducedMotion(page);
          for (const m of motion) failures.push({...at, gate: 'reduced-motion', detail: m});
          add('reduced_motion.count', motion.length);

          const signature = `${theme}\n${await mediaSignature(page)}`;
          const cached = axeByLayout.get(signature);
          const a = cached ?? await axe(page);
          if (cached) axeReused += 1; else { axeByLayout.set(signature, a); axeMs.push(a.ms); }
          add(`axe.serious_critical.${theme}`, a.serious + a.critical);
          for (const rule of a.rules) failures.push({...at, gate: 'axe', detail: rule});
        }
      }
      add('external_requests', blocked.count);
      const rec = writeResult({kind: 'page', id: `${path}${group.suffix}`, gating: group.gating, failures, metrics,
        info: {page: path, axe_ms: axeMs, axe_reused: axeReused, blocked: blocked.urls}});
      expect(rec.unknown, describeFailures(rec.unknown)).toEqual([]);
    });
  }
}
