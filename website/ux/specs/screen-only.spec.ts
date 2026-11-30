import fs from 'node:fs';
import path from 'node:path';
import {expect, test, type Page} from '@playwright/test';
import {adapter, describeFailures, mode, momentsDir, outDir, slug, taskTests, writeResult, type Failure, type ResultRecord, type Task, type Viewport} from '../lib/adapter';
import {installShiftObserver, keyboardByTabOrder, keyboardPass, median, p95, ScreenOnlyUser, type KeyboardResult, type Pass} from '../lib/bot';
import {blockExternal, settle} from '../lib/checks';

// L3 screen-only user, then the keyboard-only second pass, for every task at every gating viewport in every theme
// (lib/adapter.ts taskTests). One test runs a task at one viewport in each of its themes, one replay per theme, on one
// page. The keyboard pass runs in the themes the plan names; in another theme it is the first theme's pass when the
// tab order was the same at every moment and the screen-only passes counted the same (keyboardByTabOrder), else it
// runs there too. A round (UX_MODE=round) also runs the measured-only viewports, recorded without gating, runs every
// keyboard pass, and keeps a screenshot of every moment 0.75 s after it.
const round4 = (x: number) => Math.round(x * 10_000) / 10_000;

async function replay(page: Page, task: Task, vp: Viewport, theme: 'light' | 'dark', scenario: string): Promise<Pass> {
  // A replay after another starts like a fresh page: nothing the site stored survives.
  if (page.url().startsWith('http')) await page.evaluate(() => { localStorage.clear(); sessionStorage.clear(); });
  await page.emulateMedia({colorScheme: theme, reducedMotion: 'reduce'});
  const shots = mode === 'round' ? path.join(momentsDir, slug(scenario)) : undefined;
  return new ScreenOnlyUser(page, scenario, shots).run(task, adapter.site.start);
}

function record(task: Task, vp: Viewport & {gating: boolean}, theme: string, scenario: string, pass: Pass, kb: KeyboardResult, blocked: number): ResultRecord {
  const minutes = (2 * pass.actions + pass.looks) / 60;
  const metrics: Record<string, number> = {
    'screen_only.actions': pass.actions,
    'screen_only.looks': pass.looks,
    'screen_only.steers': pass.steers,
    'screen_only.time_to_act_steps.max': Math.max(0, ...pass.timeToAct),
    'glance_cost.median': median(pass.glances),
    'glance_cost.p95': p95(pass.glances),
    'layout_shift.per_minute': round4(minutes > 0 ? pass.shift / minutes : 0),
    'reading_load.max': Math.max(0, ...pass.reading),
    'reading_load.median': median(pass.reading),
    'keyboard.actions': kb.keys,
  };
  const at = {task: task.id, viewport: vp.name, theme};
  const failures: Failure[] = [];
  if (!pass.completed) failures.push({...at, gate: 'screen-only', detail: pass.reason});
  if (!kb.completed) failures.push({...at, gate: 'keyboard', detail: kb.reason});
  for (const p of pass.visibility) failures.push({...at, gate: 'always-visible', detail: p});

  fs.mkdirSync(path.join(outDir, 'sessions'), {recursive: true});
  const lines = [
    {type: 'header', scenario, task: task.id, goal: task.goal, anchor: task.anchor, viewport: vp.name, theme, mode, recorder: 'ux/lib/bot.ts JSONL'},
    ...pass.events,
    {type: 'keyboard', completed: kb.completed, keys: kb.keys, reason: kb.reason, measured: kb.measured},
    {type: 'metrics', ...metrics},
  ];
  fs.writeFileSync(path.join(outDir, 'sessions', `${slug(scenario)}.jsonl`), lines.map(l => JSON.stringify(l)).join('\n') + '\n');

  return writeResult({kind: 'task', id: scenario, gating: vp.gating, failures, metrics: {...metrics, external_requests: blocked},
    info: {task: task.id, anchor: task.anchor, viewport: vp.name, theme, completed: pass.completed, reason: pass.reason,
      keyboard: kb, moments: pass.moments, shift: pass.shift}});
}

for (const t of taskTests(adapter, mode)) {
  const vp = {...t.viewport, gating: t.gating};
  const name = `${t.task.id}@${vp.name}${t.themes.length === 1 ? `/${t.themes[0]}` : ''}`;
  test(`L3 ${name}`, async ({page, context}) => {
    const blocked = await blockExternal(context);
    await page.setViewportSize({width: vp.width, height: vp.height});
    await installShiftObserver(page);
    const unknown: Failure[] = [];
    let first: {pass: Pass; kb: KeyboardResult} | undefined;
    for (const theme of t.themes) {
      const scenario = `${t.task.id}@${vp.name}/${theme}`;
      const before = blocked.count;
      const pass = await replay(page, t.task, vp, theme, scenario);
      let kb: KeyboardResult;
      if (!pass.completed) kb = {completed: false, keys: 0, reason: 'the screen-only pass did not complete', measured: 'pass'};
      else if (t.keyboard.includes(theme) || !first) kb = await keyboardPass(page, t.task, pass.acted, adapter.site.start);
      else kb = keyboardByTabOrder(first.pass, first.kb, pass) ?? await keyboardPass(page, t.task, pass.acted, adapter.site.start);
      await settle(page);
      first ??= {pass, kb};
      unknown.push(...record(t.task, vp, theme, scenario, pass, kb, blocked.count - before).unknown);
    }
    expect(unknown, describeFailures(unknown)).toEqual([]);
  });
}
