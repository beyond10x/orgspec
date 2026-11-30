import fs from 'node:fs';
import path from 'node:path';
import type {ElementHandle, Locator, Page} from '@playwright/test';
import {adapter, nameOption, type Named, type RouteStep, type Task} from './adapter';
import {alwaysVisible, quiet, scrollStill, settle} from './checks';

// L3 screen-only user (SKILL.md § 7): deterministic code, no model. It acts only on controls found by accessible role
// and name that are fully inside the viewport and not covered at their centre. Definitions of every count: ux/README.md.

type Role = Parameters<Page['getByRole']>[0];
type Geo = {shown: boolean; inView: boolean; uncovered: boolean; primary: boolean; distance: number; cx: number; cy: number};

export type Moment = {n: number; label: string; path: string; glance: number; scrolls: number; reveals: number; reading: number; shot?: string};
export type Event = {t: number; type: string; [k: string]: unknown};

export type Pass = {
  completed: boolean;
  reason: string;
  actions: number;
  looks: number;
  steers: number;
  glances: number[];
  timeToAct: number[];
  reading: number[];
  shift: number;
  acted: Array<Named & {kind: 'route' | 'reveal'}>;
  moments: Moment[];
  events: Event[];
  visibility: string[];
  /** The tab order of the page at each moment (tabOrder), for keyboardByTabOrder. */
  tabOrders: string[];
};

const SHIFT_INIT = `(() => {
  window.__uxShift = 0;
  try {
    new PerformanceObserver(list => {
      for (const e of list.getEntries()) if (!e.hadRecentInput) window.__uxShift += e.value;
    }).observe({type: 'layout-shift', buffered: true});
  } catch {}
})();`;

export async function installShiftObserver(page: Page): Promise<void> {
  await page.addInitScript(SHIFT_INIT);
}

export type Target = {role?: string; name?: string; pattern?: string; level?: number; text?: string; exact?: boolean};

function locate(page: Page, n: Target): Locator {
  if (n.role === undefined || n.role === '') return page.getByText(n.text ?? '', {exact: n.exact ?? false});
  const opts: Parameters<Page['getByRole']>[1] = {exact: n.pattern === undefined};
  const name = nameOption(n);
  if (name !== undefined && name !== '') opts.name = name;
  if (n.level !== undefined) opts.level = n.level;
  return page.getByRole(n.role as Role, opts);
}

async function geometry(loc: Locator, primary: string): Promise<Geo[]> {
  return loc.evaluateAll((els, primarySel) => els.map(el => {
    const vw = document.documentElement.clientWidth;
    const vh = window.innerHeight;
    let r = el.getBoundingClientRect();
    let shown = el.checkVisibility({opacityProperty: true, visibilityProperty: true}) && r.width > 0 && r.height > 0;
    // Clip by every ancestor that hides its overflow: a link inside a collapsed category has no visible area.
    let clip = {l: r.left, t: r.top, r: r.right, b: r.bottom};
    for (let a = el.parentElement; shown && a && a !== document.documentElement; a = a.parentElement) {
      const cs = getComputedStyle(a);
      if (cs.overflowX === 'visible' && cs.overflowY === 'visible') continue;
      const c = a.getBoundingClientRect();
      if (cs.overflowY === 'hidden' || cs.overflowY === 'clip') {
        clip = {l: Math.max(clip.l, c.left), t: Math.max(clip.t, c.top), r: Math.min(clip.r, c.right), b: Math.min(clip.b, c.bottom)};
        if (clip.r - clip.l < 1 || clip.b - clip.t < 1) shown = false;
      }
    }
    // A link that wraps over two lines is aimed at on its widest line box, not at the centre of its bounding box.
    const lines = Array.from(el.getClientRects()).filter(x => x.width > 0 && x.height > 0);
    r = lines.length > 1 ? lines.reduce((a, b) => (b.width > a.width ? b : a)) : el.getBoundingClientRect();
    const tall = r.height > vh * 0.8;
    const inView = shown && r.left >= -0.5 && r.right <= vw + 0.5 && r.top >= -0.5 && (tall ? r.top < vh * 0.5 : r.bottom <= vh + 0.5);
    let uncovered = false;
    const cx = r.left + r.width / 2;
    const cy = tall ? r.top + Math.min(r.height, vh - r.top) / 2 : r.top + r.height / 2;
    if (inView) {
      const hit = document.elementFromPoint(cx, cy);
      uncovered = !!hit && (hit === el || el.contains(hit));
    }
    const isPrimary = !!el.closest(primarySel);
    const distance = r.top < 0 ? -r.top : Math.max(0, r.bottom - vh);
    return {shown, inView, uncovered, primary: isPrimary, distance, cx, cy};
  }), primary);
}

/** One step of scrolling toward element i of loc: the scroller that holds it moves by at most 80 % of its height. */
async function scrollToward(loc: Locator, i: number): Promise<boolean> {
  return loc.nth(i).evaluate(el => {
    const vh = window.innerHeight;
    const r = el.getBoundingClientRect();
    // The innermost scroller whose own box the element lies outside of; else the window.
    let scroller: Element | null = null;
    for (let a = el.parentElement; a && a !== document.body && a !== document.documentElement; a = a.parentElement) {
      const cs = getComputedStyle(a);
      if (!((cs.overflowY === 'auto' || cs.overflowY === 'scroll') && a.scrollHeight > a.clientHeight + 1)) continue;
      const b = a.getBoundingClientRect();
      if (r.top < b.top - 0.5 || r.bottom > b.bottom + 0.5) { scroller = a; break; }
    }
    const navbar = document.querySelector('nav[aria-label="Main"]')?.getBoundingClientRect().bottom ?? 0;
    // A scroller mostly outside the viewport is brought into view by the window first.
    if (scroller) {
      const b = scroller.getBoundingClientRect();
      if (Math.min(b.bottom, vh) - Math.max(b.top, navbar) < 40) scroller = null;
    }
    const box = scroller?.getBoundingClientRect();
    const top = box ? Math.max(box.top, navbar) : navbar;
    const bottom = box ? Math.min(box.bottom, vh) : vh;
    const page = (bottom - top) * 0.8;
    let delta = 0;
    if (r.top < top) delta = -Math.min(page, top - r.top + 16);
    else if (r.bottom > bottom) delta = Math.min(page, Math.min(r.bottom - bottom + 16, r.top - top - 16));
    if (Math.abs(delta) < 1) return false;
    const before = scroller ? scroller.scrollTop : window.scrollY;
    if (scroller) scroller.scrollTop += delta; else window.scrollBy({top: delta, behavior: 'instant'});
    const after = scroller ? scroller.scrollTop : window.scrollY;
    return after !== before;
  });
}

/** Words of visible text whose line boxes intersect the viewport. */
export async function readingLoad(page: Page): Promise<number> {
  return page.evaluate(() => {
    const vw = document.documentElement.clientWidth;
    const vh = window.innerHeight;
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    const range = document.createRange();
    let words = 0;
    for (let n = walker.nextNode(); n; n = walker.nextNode()) {
      const text = n.textContent ?? '';
      if (!text.trim()) continue;
      const parent = n.parentElement;
      if (!parent || !parent.checkVisibility({opacityProperty: true, visibilityProperty: true})) continue;
      range.selectNodeContents(n);
      const r = range.getBoundingClientRect();
      if (r.width === 0 || r.bottom <= 0 || r.top >= vh || r.right <= 0 || r.left >= vw) continue;
      let hit = false;
      for (const line of Array.from(range.getClientRects())) {
        if (line.bottom > 0 && line.top < vh && line.right > 0 && line.left < vw && line.width > 0) { hit = true; break; }
      }
      if (hit) words += text.trim().split(/\s+/).length;
    }
    return words;
  });
}

async function shiftNow(page: Page): Promise<number> {
  return page.evaluate(() => (window as unknown as {__uxShift?: number}).__uxShift ?? 0).catch(() => 0);
}

function quantile(xs: number[], q: number): number {
  if (xs.length === 0) return 0;
  const s = [...xs].sort((a, b) => a - b);
  const idx = Math.ceil(q * s.length) - 1;
  return s[Math.min(s.length - 1, Math.max(0, idx))];
}

export function median(xs: number[]): number {
  if (xs.length === 0) return 0;
  const s = [...xs].sort((a, b) => a - b);
  const m = Math.floor(s.length / 2);
  return s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2;
}

export function p95(xs: number[]): number { return quantile(xs, 0.95); }

const MAX_SCROLLS = 60;

export class ScreenOnlyUser {
  readonly pass: Pass = {completed: false, reason: '', actions: 0, looks: 0, steers: 0, glances: [], timeToAct: [], reading: [],
    shift: 0, acted: [], moments: [], events: [], visibility: [], tabOrders: []};
  private t0 = Date.now();
  private lastShift = 0;

  constructor(private page: Page, private scenario: string, private shotsDir?: string) {}

  private log(type: string, data: Record<string, unknown> = {}): void {
    this.pass.events.push({t: Date.now() - this.t0, type, ...data});
  }

  private async trackShift(): Promise<void> {
    const v = await shiftNow(this.page);
    this.pass.shift += v >= this.lastShift ? v - this.lastShift : v;
    this.lastShift = v;
  }

  private async moment(label: string, glance: number, scrolls: number, reveals: number): Promise<void> {
    const reading = await readingLoad(this.page);
    this.pass.reading.push(reading);
    const n = this.pass.moments.length;
    const m: Moment = {n, label, path: new URL(this.page.url()).pathname, glance, scrolls, reveals, reading};
    for (const p of await alwaysVisible(this.page, "task")) if (!this.pass.visibility.includes(p)) this.pass.visibility.push(p);
    if (this.shotsDir) {
      await this.page.waitForTimeout(750);
      fs.mkdirSync(this.shotsDir, {recursive: true});
      m.shot = path.join(this.shotsDir, `${String(n).padStart(2, '0')}.jpg`);
      await this.page.screenshot({path: m.shot, type: 'jpeg', quality: 80});
    }
    this.pass.tabOrders.push(await tabOrder(this.page));
    this.pass.moments.push(m);
    this.log('moment', {n, label, reading});
  }

  /** Look for a control; scroll or reveal until it is fully in view and uncovered. Returns its index, or -1. */
  private async find(n: Target): Promise<{index: number; glance: number; scrolls: number; reveals: number}> {
    const loc = locate(this.page, n);
    let reveals = 0;
    const used = new Set<string>();
    for (let attempt = 0; attempt <= adapter.reveal.length + 16; attempt++) {
      const geos = await geometry(loc, adapter.regions.primary);
      const ready = geos.map((g, i) => ({...g, i})).filter(g => g.inView && g.uncovered);
      const pick = ready.find(g => g.primary) ?? ready[0];
      this.pass.looks += 1;
      if (pick) {
        const glance = pick.primary ? 1 : 2;
        this.log('look', {target: n.name ?? n.pattern ?? n.text, glance});
        return {index: pick.i, glance, scrolls: 0, reveals};
      }
      const shown = geos.map((g, i) => ({...g, i})).filter(g => g.shown).sort((a, b) => a.distance - b.distance || Number(b.primary) - Number(a.primary) || a.i - b.i);
      if (shown.length > 0) {
        const i = shown[0].i;
        let scrolls = 0;
        while (scrolls < MAX_SCROLLS) {
          const g = (await geometry(loc, adapter.regions.primary))[i];
          if (g && g.inView && g.uncovered) break;
          const moved = await scrollToward(loc, i);
          if (!moved) break;
          scrolls += 1;
          this.pass.looks += 1;
          this.log('scroll', {target: n.name ?? n.pattern ?? n.text});
          await this.page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
        }
        const g = (await geometry(loc, adapter.regions.primary))[i];
        if (g && g.inView && g.uncovered) {
          this.log('look', {target: n.name ?? n.pattern ?? n.text, glance: 3, scrolls});
          return {index: i, glance: 3, scrolls, reveals};
        }
      }
      const revealed = await this.reveal(used);
      if (!revealed) break;
      reveals += 1;
    }
    return {index: -1, glance: 3, scrolls: 0, reveals};
  }

  /** Steer: act on the first visible reveal control (a menu toggle, a collapsed sidebar category). */
  private async reveal(used: Set<string>): Promise<boolean> {
    for (const r of adapter.reveal) {
      const loc = locate(this.page, r);
      const geos = await geometry(loc, adapter.regions.primary);
      let i = -1;
      let name = '';
      for (const [j, g] of geos.entries()) {
        if (!g.inView || !g.uncovered) continue;
        const n = (await loc.nth(j).getAttribute('aria-label')) ?? (await loc.nth(j).innerText());
        if (used.has(n)) continue;
        i = j;
        name = n;
        break;
      }
      if (i < 0) continue;
      used.add(name);
      await this.click(loc, i);
      await quiet(this.page);
      await scrollStill(this.page);
      this.pass.steers += 1;
      this.pass.acted.push({role: r.role, name, kind: 'reveal'});
      this.log('steer', {control: name});
      return true;
    }
    return false;
  }

  private async click(loc: Locator, i: number): Promise<void> {
    await this.trackShift();
    const g = (await geometry(loc, adapter.regions.primary))[i];
    if (!g || !g.inView || !g.uncovered) throw new Error('control left the view before the click');
    await this.page.mouse.click(g.cx, g.cy);
    this.pass.actions += 1;
  }

  async run(task: Task, start: string): Promise<Pass> {
    await this.page.goto(start);
    await settle(this.page);
    await quiet(this.page);
    this.log('start', {path: start});
    let pending = {glance: 0, scrolls: 0, reveals: 0};
    await this.moment('start', 0, 0, 0);
    for (const step of task.route) {
      const found = await this.find(step);
      if (found.index < 0) {
        this.pass.reason = `no visible control ${step.role} "${step.name ?? step.pattern}" on ${new URL(this.page.url()).pathname}`;
        this.log('end', {completed: false, reason: this.pass.reason});
        await this.trackShift();
        return this.pass;
      }
      this.pass.glances.push(found.glance);
      this.pass.timeToAct.push(1 + found.scrolls + found.reveals);
      pending = found;
      this.patchLastMoment(pending);
      const loc = locate(this.page, step);
      const before = this.page.url();
      if (step.fill !== undefined) {
        await loc.nth(found.index).fill(step.fill);
        this.pass.actions += 1;
      } else {
        await this.click(loc, found.index);
      }
      this.pass.acted.push({role: step.role, name: step.name, pattern: step.pattern, kind: 'route'});
      this.log('act', {control: step.name ?? step.pattern, role: step.role});
      await this.afterAct(before, step);
      await this.moment(`after ${step.name ?? step.pattern}`, 0, 0, 0);
    }
    // The truth: the target page, and the truth element in view.
    const at = new URL(this.page.url()).pathname.replace(/\/$/, '');
    if (at !== task.truth.path.replace(/\/$/, '')) {
      this.pass.reason = `ended on ${at}, the truth is on ${task.truth.path}`;
    } else {
      const found = await this.find(task.truth);
      if (found.index < 0) {
        this.pass.reason = `truth not visible on ${at}`;
      } else {
        this.pass.glances.push(found.glance);
        this.pass.timeToAct.push(1 + found.scrolls + found.reveals);
        this.patchLastMoment(found);
        this.pass.completed = true;
        if (found.scrolls > 0 || found.reveals > 0) await this.moment('truth in view', 0, 0, 0);
      }
    }
    await this.trackShift();
    this.log('end', {completed: this.pass.completed, reason: this.pass.reason});
    return this.pass;
  }

  private patchLastMoment(f: {glance: number; scrolls: number; reveals: number}): void {
    const m = this.pass.moments[this.pass.moments.length - 1];
    if (m) { m.glance = f.glance; m.scrolls = f.scrolls; m.reveals = f.reveals; }
  }

  private async afterAct(before: string, step: RouteStep): Promise<void> {
    await this.page.waitForLoadState('load');
    if (step.role === 'link') {
      await this.page.waitForFunction(b => location.href !== b, before, {timeout: 5_000}).catch(() => undefined);
    }
    if (step.await) {
      const w = locate(this.page, step.await);
      const target = step.await.text !== undefined ? w.filter({hasText: step.await.text}) : w;
      await target.first().waitFor({state: 'visible', timeout: 30_000});
    }
    await settle(this.page);
    await quiet(this.page);
  }
}


/**
 * The page's tab order: every element Tab can focus, in the order Tab visits it (a positive tabindex first, then the
 * document order), each by tag, id, href and tabindex. Colour-independent: no label or text, so a theme toggle that
 * names the current theme does not count.
 */
export async function tabOrder(page: Page): Promise<string> {
  return page.evaluate(() => {
    const sel = 'a[href], area[href], button, input, select, textarea, summary, iframe, [tabindex], [contenteditable]:not([contenteditable="false"])';
    const out: Array<{ti: number; i: number; d: string}> = [];
    for (const [i, el] of Array.from(document.querySelectorAll<HTMLElement>(sel)).entries()) {
      if (el.tabIndex < 0 || (el as HTMLButtonElement).disabled || el.closest('[inert]')) continue;
      if (!el.checkVisibility({visibilityProperty: true})) continue;
      const closed = el.closest('details:not([open])');
      if (closed && !(el.tagName === 'SUMMARY' && el.parentElement === closed)) continue;
      out.push({ti: el.tabIndex, i, d: `${el.tagName.toLowerCase()}${el.id ? '#' + el.id : ''}${el.getAttribute('href') ? ' ' + el.getAttribute('href') : ''}${el.tabIndex ? ' ' + el.tabIndex : ''}`});
    }
    out.sort((a, b) => (a.ti > 0 ? a.ti : Infinity) - (b.ti > 0 ? b.ti : Infinity) || a.i - b.i);
    return out.map(o => o.d).join('\n');
  });
}

export type KeyboardResult = {completed: boolean; keys: number; reason: string; measured: string; resolves?: number};

/**
 * The keyboard pass of a second theme without running it: the first theme's, when the two screen-only passes counted
 * the same (actions, looks, steers, steps, glances, moments) and the page had the same tab order at every moment. Tab
 * order, focus and the scroll of PageDown do not depend on colour; anything else that differs runs the pass (undefined).
 */
export function keyboardByTabOrder(first: Pass, firstKb: KeyboardResult, other: Pass): KeyboardResult | undefined {
  const counts = (p: Pass) => JSON.stringify([p.completed, p.actions, p.looks, p.steers, p.timeToAct, p.glances, p.moments.length,
    p.acted.map(a => `${a.role} ${a.name ?? a.pattern}`)]);
  if (counts(first) !== counts(other)) return undefined;
  if (first.tabOrders.length !== other.tabOrders.length || first.tabOrders.some((o, i) => o !== other.tabOrders[i])) return undefined;
  return {...firstKb, measured: 'tab order and counts equal to the first theme'};
}

// Set when the DOM of the document changed; the keyboard pass looks its target up again only then.
const MUTATION_INIT = `(() => {
  window.__uxMutated = true;
  new MutationObserver(() => { window.__uxMutated = true; }).observe(document, {subtree: true, childList: true, attributes: true, characterData: true});
})();`;

/**
 * Keyboard-only second pass: the same controls the screen-only pass acted on, reached with Tab and pressed with Enter.
 * After each Tab it asks whether the focused element is one of the control's elements. It keeps those elements and
 * looks them up by role and name again only after the DOM changed (`resolves` counts the look-ups): the look-up on
 * every Tab cost about twice the Tab itself.
 */
export async function keyboardPass(page: Page, task: Task, acted: Pass['acted'], start: string): Promise<KeyboardResult> {
  await page.addInitScript(MUTATION_INIT);
  await page.goto(start);
  await settle(page);
  await quiet(page);
  let keys = 0;
  let resolves = 0;
  const MAX_TABS = 400;
  const result = (completed: boolean, reason: string): KeyboardResult => ({completed, keys, reason, measured: 'pass', resolves});
  for (const control of acted) {
    const loc = locate(page, control);
    let handles: ElementHandle[] = [];
    const lookUp = async () => {
      await Promise.all(handles.map(h => h.dispose()));
      // Cleared before the look-up: a change during it marks the page again.
      await page.evaluate(() => { (window as unknown as {__uxMutated: boolean}).__uxMutated = false; });
      handles = await loc.elementHandles();
      resolves += 1;
    };
    await lookUp();
    let reached = false;
    for (let tabs = 0; tabs < MAX_TABS; tabs++) {
      await page.keyboard.press('Tab');
      keys += 1;
      const now = await page.evaluate(els => ({hit: els.includes(document.activeElement as Element),
        mutated: (window as unknown as {__uxMutated?: boolean}).__uxMutated !== false}), handles);
      reached = now.hit;
      if (now.mutated) {
        await lookUp();
        reached = await page.evaluate(els => els.includes(document.activeElement as Element), handles);
      }
      if (reached) break;
    }
    await Promise.all(handles.map(h => h.dispose()));
    if (!reached) return result(false, `Tab never reached ${control.role} "${control.name ?? control.pattern}"`);
    const before = page.url();
    await page.keyboard.press('Enter');
    keys += 1;
    const step = task.route.find(s => s.role === control.role && s.name === control.name && s.pattern === control.pattern);
    await page.waitForLoadState('load');
    if (control.role === 'link') await page.waitForFunction(b => location.href !== b, before, {timeout: 5_000}).catch(() => undefined);
    if (step?.await) {
      const w = locate(page, step.await);
      const target = step.await.text !== undefined ? w.filter({hasText: step.await.text}) : w;
      const ok = await target.first().waitFor({state: 'visible', timeout: 30_000}).then(() => true, () => false);
      if (!ok) return result(false, `Enter on "${control.name}" did not show its result`);
    }
    await settle(page);
    await quiet(page);
  }
  const at = new URL(page.url()).pathname.replace(/\/$/, '');
  if (at !== task.truth.path.replace(/\/$/, '')) return result(false, `ended on ${at}`);
  const truth = locate(page, task.truth);
  for (let presses = 0; presses <= 40; presses++) {
    const geos = await geometry(truth, adapter.regions.primary);
    if (geos.some(g => g.inView && g.uncovered)) return result(true, '');
    const above = await truth.first().evaluate(el => el.getBoundingClientRect().top < 0);
    await page.keyboard.press(above ? 'PageUp' : 'PageDown');
    keys += 1;
    await scrollStill(page);
  }
  return result(false, 'truth never came into view');
}
