import {execFileSync} from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import {expect, test} from '@playwright/test';
import {repoRoot} from '../lib/adapter';
import type {Baseline} from '../lib/ratchet';
import {keepRaw, measuredFailures, measuredOnly, measuredOnlyLines, roundRatchet, trendRow, type RoundResult} from '../lib/round';

// Break-tests of what a round keeps (ux/rounds/R-01/review-report.md § 3, T9, T6 and T2): each rule can fail.
const base = (value: number, decision?: string): Baseline => ({
  about: 'test', tolerances: {counts: 0, steps: '5%', layout_shift: 0.01},
  scenarios: {s: {'screen_only.actions': {value, tolerance: 0, ...(decision ? {decision} : {})}}},
});

const ref = (baseline: Baseline | undefined, from = 'first commit of the branch with ux/baseline.json, 6c01253c4d6b') => ({baseline, from});

test('round T6: the round ratchet refuses a baseline made worse than the reference without a decision', () => {
  expect(roundRatchet(base(4), {s: {'screen_only.actions': 4}}, ref(base(3))).problems).toEqual([
    'baseline made worse without a decision id: s screen_only.actions 3 -> 4',
  ]);
  expect(roundRatchet(base(4, 'R-02'), {s: {'screen_only.actions': 4}}, ref(base(3))).problems).toEqual([]);
  expect(roundRatchet(undefined, {s: {'screen_only.actions': 4}}, ref(base(3))).problems).toEqual(['no baseline']);
});

test('round R-03 T6: the round ratchet names the reference baseline it compared with', () => {
  const from = 'first commit of the branch with ux/baseline.json, 6c01253c4d6b (the merge base ea176360e489 with origin/main has none)';
  expect(roundRatchet(base(3), {s: {'screen_only.actions': 3}}, ref(base(3), from))).toEqual({reference: from, problems: []});
  expect(roundRatchet(base(3), {s: {'screen_only.actions': 3}}, ref(undefined, 'none: no earlier baseline in git')))
    .toEqual({reference: 'none: no earlier baseline in git', problems: []});
});

const task = (id: string, gating: boolean, failures: RoundResult['failures']): RoundResult => ({
  kind: 'task', id, gating, failures, metrics: {'screen_only.actions': 2, external_requests: 0},
  info: {completed: true, keyboard: {completed: true}},
});

/** The raw results of a committed round: its records, as tools/ux.ts reads them. */
const roundResults = (id: string): RoundResult[] => {
  const dir = path.join(repoRoot, 'ux', 'rounds', id, 'results');
  return fs.readdirSync(dir).filter(f => f.endsWith('.json')).sort().map(f => JSON.parse(fs.readFileSync(path.join(dir, f), 'utf8')) as RoundResult);
};

test('round R-03 T3: the trend sums the unrounded shift rates and rounds the sum', () => {
  // Two scenarios at 1.5056e-4 each (shift 3.764e-5 over 4 actions and 7 looks), stored rounded as 0.0002.
  const shifted = (id: string): RoundResult => ({...task(id, true, []),
    metrics: {'screen_only.actions': 4, 'screen_only.looks': 7, 'layout_shift.per_minute': 0.0002}, info: {shift: 3.764173719618056e-5}});
  const row = trendRow([shifted('a@1366x768/light'), shifted('a@1366x768/dark'), shifted('a@390x844/light')].map((t, i) => i === 2 ? {...t, gating: false} : t),
    ['layout_shift.per_minute', 'screen_only.looks']);
  expect(row).toEqual({'layout_shift.per_minute': 0.0003, 'screen_only.looks': 14});
  // The committed rounds: unrounded sums 0.000555 (R-02) and 0.000593 (R-03), review-report.md § 1.
  expect(trendRow(roundResults('R-02'), ['layout_shift.per_minute'])['layout_shift.per_minute']).toBe(0.0006);
  expect(trendRow(roundResults('R-03'), ['layout_shift.per_minute'])['layout_shift.per_minute']).toBe(0.0006);
});

test('round R-03 T4: the measured-only table marks a value that differs from the last round', () => {
  const keys = ['screen_only.looks', 'screen_only.time_to_act_steps.max'];
  const row = (looks: number, tta: number) => ({'screen_only.looks': looks, 'screen_only.time_to_act_steps.max': tta, completed: 1, keyboard_completed: 1});
  expect(measuredOnlyLines({'k@390x844/light': row(5, 4), 'n@390x844/light': row(3, 1)}, keys,
    {'k@390x844/light': row(3, 2), 'n@390x844/light': row(3, 1)})).toEqual([
    '| k@390x844/light | yes | yes | 5 (r 3) | 4 (r 2) |',
    '| n@390x844/light | yes | yes | 3 | 1 |',
  ]);
  // The committed rounds: kpi-catalogue at 390x844 went tta 2 -> 4 and looks 3 -> 5 from R-02 to R-03 (UXF-017).
  const measured = (id: string) => (JSON.parse(fs.readFileSync(path.join(repoRoot, 'ux', 'rounds', id, 'round.json'), 'utf8')) as
    {measured_only: Record<string, Record<string, number>>}).measured_only;
  const r03 = measured('R-03');
  expect(measuredOnlyLines({'kpi-catalogue@390x844/light': r03['kpi-catalogue@390x844/light']}, keys, measured('R-02')))
    .toEqual(['| kpi-catalogue@390x844/light | yes | yes | 5 (r 3) | 4 (r 2) |']);
});

test('round T2: measured-only failures are kept, per scenario and as a list', () => {
  const miss = {gate: 'always-visible', task: 'kpi', viewport: '390x844', theme: 'light', detail: 'theme-toggle@task: missing'};
  const rs = [task('kpi@390x844/light', false, [miss]), task('kpi@1366x768/light', true, [])];
  expect(measuredOnly(rs)).toEqual({
    'kpi@390x844/light': {'screen_only.actions': 2, completed: 1, keyboard_completed: 1, 'failures.always-visible': 1},
  });
  expect(measuredFailures(rs)).toEqual([miss]);
});

/** Every file or directory the site's build reads outside website/src: its imports by @site/ and by relative path out of
 * src, the relative paths of the config files, and the docs plugin's include globs. Paths relative to the repository. */
function siteInputs(): string[] {
  const web = path.join(repoRoot, 'website');
  const rel = (abs: string) => path.relative(repoRoot, abs).split(path.sep).join('/');
  const out = new Set<string>();
  const sources = (dir: string): string[] => fs.readdirSync(dir, {withFileTypes: true}).flatMap(e =>
    e.isDirectory() ? sources(path.join(dir, e.name)) : /\.(tsx?|jsx?|cjs|mjs|css)$/.test(e.name) ? [path.join(dir, e.name)] : []);
  const config = fs.readdirSync(web).filter(f => /\.(ts|cjs|mjs|js)$/.test(f) && f !== 'playwright.config.ts').map(f => path.join(web, f));
  for (const file of [...sources(path.join(web, 'src')), ...config]) {
    const text = fs.readFileSync(file, 'utf8');
    for (const m of text.matchAll(/['"]@site\/([^'"]+)['"]/g)) out.add(rel(path.join(web, m[1])));
    for (const m of text.matchAll(/['"](\.\.?\/[^'"]+)['"]/g)) {
      const target = path.resolve(path.dirname(file), m[1]);
      if (!target.startsWith(path.join(web, 'src') + path.sep)) out.add(rel(target));
    }
  }
  const include = /include:\s*\[([^\]]*)\]/.exec(fs.readFileSync(path.join(web, 'docusaurus.config.ts'), 'utf8'))?.[1] ?? '';
  for (const m of include.matchAll(/'([^'*]+)\//g)) out.add(m[1].split('/')[0]);
  return [...out].sort();
}

test('round R-03 T7: the build check watches every source of the site outside website/src', () => {
  const watched = execFileSync('sh', [path.join(repoRoot, 'scripts', 'ux.sh'), 'inputs'], {encoding: 'utf8'}).split('\n').filter(Boolean);
  const inputs = siteInputs();
  expect(inputs).toEqual(expect.arrayContaining(['website/product.json', 'website/sidebars.ts', 'docs', 'design']));
  const unwatched = inputs.filter(i => !watched.some(w => i === w || i.startsWith(w + '/')));
  expect(unwatched, `inputs of the site build that scripts/ux.sh build_if_stale does not watch (watched: ${watched.join(' ')})`).toEqual([]);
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
