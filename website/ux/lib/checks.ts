import AxeBuilder from '@axe-core/playwright';
import type {BrowserContext, Page} from '@playwright/test';
import {adapter, nameOption, type AlwaysVisible} from './adapter';

/** Abort every request that leaves the local server; return a counter of the aborted ones. */
export async function blockExternal(context: BrowserContext): Promise<{count: number; urls: string[]}> {
  const blocked = {count: 0, urls: [] as string[]};
  await context.route('**/*', route => {
    const url = new URL(route.request().url());
    if (url.protocol === 'data:' || url.protocol === 'blob:' || adapter.site.local_hosts.includes(url.hostname)) return route.continue();
    blocked.count += 1;
    if (blocked.urls.length < 10) blocked.urls.push(url.origin + url.pathname);
    return route.abort('blockedbyclient');
  });
  return blocked;
}

/** Wait until the page has loaded and hydrated (the adapter's ready selector), its fonts are ready and two frames were drawn. */
export async function settle(page: Page): Promise<void> {
  await page.waitForLoadState('load');
  await page.locator(adapter.site.ready).waitFor({state: 'attached', timeout: 15_000});
  await page.evaluate(async () => {
    await document.fonts.ready;
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
  });
}

/** Wait until the DOM has not changed for 100 ms (at most 3 s): a state after a route change or a run is complete. */
export async function quiet(page: Page): Promise<void> {
  await page.evaluate(() => new Promise<void>(resolve => {
    let timer = setTimeout(done, 100);
    const limit = setTimeout(done, 3_000);
    const observer = new MutationObserver(() => { clearTimeout(timer); timer = setTimeout(done, 100); });
    observer.observe(document.documentElement, {subtree: true, childList: true, attributes: true, characterData: true});
    function done() { observer.disconnect(); clearTimeout(timer); clearTimeout(limit); resolve(); }
  }));
}

/** Wait until no scroll position of the page moved for 3 frames (at most 3 s): keyboard scrolling may animate. */
export async function scrollStill(page: Page): Promise<void> {
  await page.evaluate(() => new Promise<void>(resolve => {
    const t0 = performance.now();
    const position = () => {
      let s = `${window.scrollX},${window.scrollY}`;
      for (const el of Array.from(document.querySelectorAll('*'))) if (el.scrollTop || el.scrollLeft) s += `;${el.scrollTop},${el.scrollLeft}`;
      return s;
    };
    let last = position();
    let still = 0;
    const tick = () => {
      const now = position();
      still = now === last ? still + 1 : 0;
      last = now;
      if (still >= 3 || performance.now() - t0 > 3_000) resolve(); else requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
  }));
}

/** Switch the colour scheme the page sees; the site follows the system choice when none is stored. */
export async function setTheme(page: Page, theme: 'light' | 'dark'): Promise<void> {
  await page.emulateMedia({colorScheme: theme, reducedMotion: 'reduce'});
  await page.waitForFunction(t => document.documentElement.dataset.theme === t, theme, {timeout: 5_000});
  await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
}

/**
 * Gate 1: no horizontal document scroll, and no painted thing (a line of text, a replaced element, an element with a
 * background or border, a box that clips or scrolls) runs past the border box of the block that holds it or past the
 * viewport. Content inside a box that clips or scrolls horizontally is contained and not counted.
 */
export async function overflow(page: Page): Promise<{documentScroll: number; spills: string[]}> {
  return page.evaluate(() => {
    const root = document.documentElement;
    const vw = root.clientWidth;
    const documentScroll = Math.max(0, root.scrollWidth - vw, document.body.scrollWidth - vw);
    const spills: string[] = [];
    const blockOf = (el: Element | null): Element | null => {
      for (let e = el; e; e = e.parentElement) {
        const d = getComputedStyle(e).display;
        if (!d.startsWith('inline') && d !== 'contents') return e;
      }
      return null;
    };
    const contained = (el: Element | null): boolean => {
      for (let e = el; e && e !== root && e !== document.body; e = e.parentElement) {
        if (getComputedStyle(e).overflowX !== 'visible') return true;
      }
      return false;
    };
    const free = (el: Element): boolean => {
      const p = getComputedStyle(el).position;
      return p === 'absolute' || p === 'fixed';
    };
    const describe = (el: Element, text?: string): string => {
      const cls = typeof el.className === 'string' && el.className ? '.' + el.className.split(/\s+/)[0] : '';
      const t = (text ?? el.textContent ?? '').trim().replace(/\s+/g, ' ').slice(0, 40);
      return `${el.tagName.toLowerCase()}${el.id ? '#' + el.id : ''}${cls}${t ? ` "${t}"` : ''}`;
    };
    const past = (r: DOMRect, box: DOMRect | null): number => {
      let by = Math.max(r.right - vw, -r.left, 0);
      if (box) by = Math.max(by, r.right - box.right, box.left - r.left);
      return by;
    };
    const painted = (el: Element, cs: CSSStyleDeclaration): boolean => {
      if (/^(IMG|svg|CANVAS|VIDEO|IFRAME|INPUT|SELECT|TEXTAREA|BUTTON|PRE|TABLE)$/.test(el.tagName)) return true;
      if (cs.overflowX !== 'visible') return true;
      if (cs.backgroundImage !== 'none') return true;
      if (!/rgba\(.*,\s*0\)$|transparent/.test(cs.backgroundColor)) return true;
      return ['Top', 'Right', 'Bottom', 'Left'].some(s => parseFloat(cs.getPropertyValue(`border-${s.toLowerCase()}-width`)) > 0 &&
        cs.getPropertyValue(`border-${s.toLowerCase()}-style`) !== 'none');
    };
    for (const el of Array.from(document.body.querySelectorAll('*'))) {
      if (el.closest('svg') && el.tagName !== 'svg') continue;
      if (!el.checkVisibility({opacityProperty: true, visibilityProperty: true})) continue;
      const r = el.getBoundingClientRect();
      if (r.width === 0 || r.height === 0) continue;
      const cs = getComputedStyle(el);
      if (!painted(el, cs) || contained(el.parentElement)) continue;
      const box = free(el) ? null : blockOf(el.parentElement)?.getBoundingClientRect() ?? null;
      if (r.left >= vw || r.right <= 0) continue;
      const by = past(r, box);
      if (by > 1) spills.push(`${describe(el)} +${Math.round(by)}px`);
    }
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    const range = document.createRange();
    for (let n = walker.nextNode(); n; n = walker.nextNode()) {
      if (!n.textContent || !n.textContent.trim()) continue;
      const parent = n.parentElement;
      if (!parent || parent.closest('svg') || !parent.checkVisibility({opacityProperty: true, visibilityProperty: true})) continue;
      if (contained(parent)) continue;
      const block = blockOf(parent);
      const box = block && !free(block) ? block.getBoundingClientRect() : null;
      range.selectNodeContents(n);
      for (const line of Array.from(range.getClientRects())) {
        if (line.width === 0 || line.left >= vw || line.right <= 0) continue;
        const by = past(line, box);
        if (by > 1) {
          spills.push(`text in ${describe(parent, n.textContent)} +${Math.round(by)}px`);
          break;
        }
      }
    }
    return {documentScroll, spills: [...new Set(spills)]};
  });
}

/** Gate 2: each always-visible element that applies is inside the viewport, not clipped and not covered at its centre. */
export async function alwaysVisible(page: Page, state: string): Promise<string[]> {
  const width = page.viewportSize()?.width ?? 0;
  const path = new URL(page.url()).pathname;
  const problems: string[] = [];
  for (const item of adapter.always_visible as AlwaysVisible[]) {
    if (item.min_width !== undefined && width < item.min_width) continue;
    if (item.path_prefix !== undefined && !path.startsWith(item.path_prefix)) continue;
    const loc = page.getByRole(item.role as Parameters<Page['getByRole']>[0], {name: nameOption(item), exact: item.pattern === undefined});
    const reasons = await loc.evaluateAll(els => els.map(el => {
      const r = el.getBoundingClientRect();
      const vw = document.documentElement.clientWidth;
      const vh = window.innerHeight;
      if (!el.checkVisibility({opacityProperty: true, visibilityProperty: true}) || r.width === 0 || r.height === 0) return 'not shown';
      if (r.left < -0.5 || r.top < -0.5 || r.right > vw + 0.5 || r.bottom > vh + 0.5) {
        const edges = [r.top < -0.5 ? 'top' : '', r.right > vw + 0.5 ? 'right' : '', r.bottom > vh + 0.5 ? 'bottom' : '', r.left < -0.5 ? 'left' : ''];
        return `outside the viewport at the ${edges.filter(Boolean).join(' and ')}`;
      }
      for (let a = el.parentElement; a && a !== document.documentElement; a = a.parentElement) {
        const cs = getComputedStyle(a);
        if (cs.overflowX === 'visible' && cs.overflowY === 'visible') continue;
        const c = a.getBoundingClientRect();
        if (r.left < c.left - 0.5 || r.top < c.top - 0.5 || r.right > c.right + 0.5 || r.bottom > c.bottom + 0.5) return `clipped by ${a.tagName.toLowerCase()}`;
      }
      const hit = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2);
      if (!hit || !(el === hit || el.contains(hit))) {
        const cls = hit && typeof hit.className === 'string' && hit.className ? '.' + hit.className.split(/\s+/)[0].replace(/_[A-Za-z0-9]{4}$/, '') : '';
        return `covered at its centre by ${hit ? hit.tagName.toLowerCase() + cls : 'nothing'}`;
      }
      return '';
    }));
    if (reasons.length === 0) problems.push(`${item.id}@${state}: missing`);
    else if (!reasons.includes('')) problems.push(`${item.id}@${state}: ${reasons[0]}`);
  }
  return problems;
}

/** Text cut by an ellipsis, a line clamp or a nowrap clip, whose full value is neither in a title nor in an aria-label. */
export async function truncation(page: Page): Promise<string[]> {
  return page.evaluate(() => {
    const out: string[] = [];
    for (const el of Array.from(document.body.querySelectorAll<HTMLElement>('*'))) {
      const cs = getComputedStyle(el);
      const clamp = cs.getPropertyValue('-webkit-line-clamp');
      const ellipsis = cs.textOverflow === 'ellipsis';
      const nowrapClip = cs.whiteSpace === 'nowrap' && (cs.overflowX === 'hidden' || cs.overflowX === 'clip');
      const clamped = clamp !== '' && clamp !== 'none';
      if (!ellipsis && !nowrapClip && !clamped) continue;
      if (!el.checkVisibility({opacityProperty: true, visibilityProperty: true})) continue;
      if (el.clientWidth <= 1 || el.clientHeight <= 1) continue;
      const cut = el.scrollWidth > el.clientWidth + 1 || (clamped && el.scrollHeight > el.clientHeight + 1);
      const text = (el.textContent ?? '').trim().replace(/\s+/g, ' ');
      if (!cut || !text) continue;
      const full = [el.getAttribute('title'), el.getAttribute('aria-label'), el.closest('[title]')?.getAttribute('title')]
        .some(v => v && v.replace(/\s+/g, ' ').includes(text));
      if (!full) out.push(`${el.tagName.toLowerCase()}${typeof el.className === 'string' && el.className ? '.' + el.className.split(/\s+/)[0] : ''} "${text.slice(0, 40)}"`);
    }
    return [...new Set(out)];
  });
}

/** With prefers-reduced-motion: reduce, the page scrolls without smoothing and runs no animation or transition. */
export async function reducedMotion(page: Page): Promise<string[]> {
  return page.evaluate(() => {
    const out: string[] = [];
    if (getComputedStyle(document.documentElement).scrollBehavior === 'smooth') out.push('html scroll-behavior: smooth');
    for (const a of document.getAnimations()) {
      if (a.playState !== 'running') continue;
      const t = a.effect?.getTiming();
      const duration = typeof t?.duration === 'number' ? t.duration : 0;
      if (duration <= 10 && t?.iterations !== Infinity) continue;
      const name = a instanceof CSSAnimation ? a.animationName : a instanceof CSSTransition ? 'transition ' + a.transitionProperty : 'animation';
      const target = (a.effect as KeyframeEffect | null)?.target;
      out.push(`${name} on ${target ? target.tagName.toLowerCase() : 'unknown'} (${Math.round(duration)} ms${t?.iterations === Infinity ? ', infinite' : ''})`);
    }
    return [...new Set(out)];
  });
}

/**
 * The responsive layout the page is in: the conditions of every @media rule of its style sheets with whether each
 * matches now. Two viewports with one signature get the same rules applied, so axe-core runs once for both.
 */
export async function mediaSignature(page: Page): Promise<string> {
  return page.evaluate(() => {
    const seen = new Map<string, boolean>();
    const walk = (rules: CSSRuleList) => {
      for (const rule of Array.from(rules)) {
        if (rule instanceof CSSMediaRule) {
          seen.set(rule.conditionText, matchMedia(rule.conditionText).matches);
          walk(rule.cssRules);
        } else if (rule instanceof CSSGroupingRule) {
          walk(rule.cssRules);
        }
      }
    };
    for (const sheet of Array.from(document.styleSheets)) {
      try { walk(sheet.cssRules); } catch { /* a sheet of another origin cannot be read */ }
    }
    return [...seen].sort(([a], [b]) => a.localeCompare(b)).map(([c, m]) => `${m ? '+' : '-'}${c}`).join('\n');
  });
}

export type AxeOutcome ={serious: number; critical: number; rules: string[]; ms: number};

/**
 * Gate 5: axe-core violations of impact serious or critical, counted by node, with the rule ids. One axe.run in the
 * page (legacy mode): the default runs axe.runPartial per frame and axe.finishRun in a blank page opened per pass, which
 * cost about three quarters of each pass; the site has no frames, and axe.run still checks same-origin ones.
 */
export async function axe(page: Page): Promise<AxeOutcome> {
  const t = Date.now();
  const result = await new AxeBuilder({page}).withTags(adapter.axe_tags).options({resultTypes: ['violations']}).setLegacyMode().analyze();
  const bad = result.violations.filter(v => v.impact === 'serious' || v.impact === 'critical');
  return {
    serious: bad.filter(v => v.impact === 'serious').reduce((n, v) => n + v.nodes.length, 0),
    critical: bad.filter(v => v.impact === 'critical').reduce((n, v) => n + v.nodes.length, 0),
    rules: bad.map(v => v.id),
    ms: Date.now() - t,
  };
}
