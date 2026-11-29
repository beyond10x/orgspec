import fs from 'node:fs';
import path from 'node:path';
import {expect, test} from '@playwright/test';
import {adapter, describeFailures, mode, momentsDir, outDir, slug, writeResult, type Failure, type Viewport} from '../lib/adapter';
import {installShiftObserver, keyboardPass, median, p95, ScreenOnlyUser} from '../lib/bot';
import {blockExternal, settle} from '../lib/checks';

// L3 screen-only user, then the keyboard-only second pass, for every task at every gating viewport in every theme.
// A round (UX_MODE=round) also runs the measured-only viewports, recorded without gating, and keeps a screenshot of
// every moment 0.75 s after it.
const viewports: Array<Viewport & {gating: boolean}> = [
  ...adapter.viewports.gating.map(v => ({...v, gating: true})),
  ...(mode === 'round' ? adapter.viewports.measured.map(v => ({...v, gating: false})) : []),
];

const round4 = (x: number) => Math.round(x * 10_000) / 10_000;

for (const task of adapter.tasks) {
  for (const vp of viewports) {
    for (const theme of adapter.themes) {
      const scenario = `${task.id}@${vp.name}/${theme}`;
      test(`L3 ${scenario}`, async ({page, context}) => {
        const blocked = await blockExternal(context);
        await page.setViewportSize({width: vp.width, height: vp.height});
        await page.emulateMedia({colorScheme: theme, reducedMotion: 'reduce'});
        await installShiftObserver(page);
        const shots = mode === 'round' ? path.join(momentsDir, slug(scenario)) : undefined;
        const bot = new ScreenOnlyUser(page, scenario, shots);
        const pass = await bot.run(task, adapter.site.start);
        const kb = pass.completed ? await keyboardPass(page, task, pass.acted, adapter.site.start) : {completed: false, keys: 0, reason: 'the screen-only pass did not complete'};
        await settle(page);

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
          {type: 'keyboard', completed: kb.completed, keys: kb.keys, reason: kb.reason},
          {type: 'metrics', ...metrics},
        ];
        fs.writeFileSync(path.join(outDir, 'sessions', `${slug(scenario)}.jsonl`), lines.map(l => JSON.stringify(l)).join('\n') + '\n');

        const rec = writeResult({kind: 'task', id: scenario, gating: vp.gating, failures, metrics: {...metrics, external_requests: blocked.count},
          info: {task: task.id, anchor: task.anchor, viewport: vp.name, theme, completed: pass.completed, reason: pass.reason,
            keyboard: kb, moments: pass.moments, shift: pass.shift}});
        expect(rec.unknown, describeFailures(rec.unknown)).toEqual([]);
      });
    }
  }
}
