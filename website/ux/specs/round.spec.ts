import fs from 'node:fs';
import path from 'node:path';
import {expect, test} from '@playwright/test';
import type {Baseline} from '../lib/ratchet';
import {keepRaw, measuredFailures, measuredOnly, roundRatchet, type RoundResult} from '../lib/round';

// Break-tests of what a round keeps (ux/rounds/R-01/review-report.md § 3, T9, T6 and T2): each rule can fail.
const base = (value: number, decision?: string): Baseline => ({
  about: 'test', tolerances: {counts: 0, steps: '5%', layout_shift: 0.01},
  scenarios: {s: {'screen_only.actions': {value, tolerance: 0, ...(decision ? {decision} : {})}}},
});

test('round T6: the round ratchet refuses a baseline made worse than the reference without a decision', () => {
  expect(roundRatchet(base(4), {s: {'screen_only.actions': 4}}, base(3))).toEqual([
    'baseline made worse without a decision id: s screen_only.actions 3 -> 4',
  ]);
  expect(roundRatchet(base(4, 'R-02'), {s: {'screen_only.actions': 4}}, base(3))).toEqual([]);
  expect(roundRatchet(undefined, {s: {'screen_only.actions': 4}}, base(3))).toEqual(['no baseline']);
});

const task = (id: string, gating: boolean, failures: RoundResult['failures']): RoundResult => ({
  kind: 'task', id, gating, failures, metrics: {'screen_only.actions': 2, external_requests: 0},
  info: {completed: true, keyboard: {completed: true}},
});

test('round T2: measured-only failures are kept, per scenario and as a list', () => {
  const miss = {gate: 'always-visible', task: 'kpi', viewport: '390x844', theme: 'light', detail: 'theme-toggle@task: missing'};
  const rs = [task('kpi@390x844/light', false, [miss]), task('kpi@1366x768/light', true, [])];
  expect(measuredOnly(rs)).toEqual({
    'kpi@390x844/light': {'screen_only.actions': 2, completed: 1, keyboard_completed: 1, 'failures.always-visible': 1},
  });
  expect(measuredFailures(rs)).toEqual([miss]);
});

test('round T9: the raw results are kept in the round, with no machine path in them', () => {
  const out = test.info().outputPath('out');
  const round = test.info().outputPath('R-99');
  fs.mkdirSync(path.join(out, 'results'), {recursive: true});
  fs.mkdirSync(path.join(out, 'sessions'), {recursive: true});
  const shot = path.join(out, 'moments', 'kpi_1366x768_light', '00.jpg');
  fs.writeFileSync(path.join(out, 'results', 'task-kpi_1366x768_light.json'),
    JSON.stringify({...task('kpi@1366x768/light', true, []), info: {moments: [{n: 0, shot}]}}));
  fs.writeFileSync(path.join(out, 'sessions', 'kpi_1366x768_light.jsonl'), '{}\n');
  expect(keepRaw(out, round)).toEqual({sessions: 1, results: 1});
  const kept = fs.readFileSync(path.join(round, 'results', 'task-kpi_1366x768_light.json'), 'utf8');
  expect(kept).not.toContain(out);
  expect(JSON.parse(kept).info.moments[0].shot).toBe('moments/kpi_1366x768_light/00.jpg');
  expect(fs.existsSync(path.join(round, 'sessions', 'kpi_1366x768_light.jsonl'))).toBe(true);
});
