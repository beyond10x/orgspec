import {execFileSync} from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import {expect, test} from '@playwright/test';
import {staleEntries, entryKey, matchKnown, type KnownEntry} from '../lib/known';
import {compare, update, type Baseline} from '../lib/ratchet';
import {BASELINE_PATH, referenceBaseline} from '../lib/reference';

// Break-tests of the ratchet (SKILL.md § 6) and of the known-failing list: each rule can fail.
const base = (value: number, extra: Partial<Baseline['scenarios'][string][string]> = {}, key = 'screen_only.actions'): Baseline => ({
  about: 'test', tolerances: {counts: 0, steps: '5%', layout_shift: 0.01},
  scenarios: {s: {[key]: {value, tolerance: key.includes('_steps.') ? '5%' : key.startsWith('layout_shift') ? 0.01 : 0, ...extra}}},
});

test('ratchet: an equal value passes', () => {
  expect(compare(base(3), {s: {'screen_only.actions': 3}})).toEqual([]);
});

test('ratchet: a value worse beyond its tolerance fails', () => {
  expect(compare(base(3), {s: {'screen_only.actions': 4}})).toEqual(['worse: s screen_only.actions 4 > baseline 3 + tolerance 0']);
  expect(compare(base(0, {}, 'layout_shift.per_minute'), {s: {'layout_shift.per_minute': 0.02}})[0]).toMatch(/^worse:/);
  expect(compare(base(0, {}, 'layout_shift.per_minute'), {s: {'layout_shift.per_minute': 0.01}})).toEqual([]);
  expect(compare(base(20, {}, 'screen_only.time_to_act_steps.max'), {s: {'screen_only.time_to_act_steps.max': 21}})).toEqual([]);
  expect(compare(base(20, {}, 'screen_only.time_to_act_steps.max'), {s: {'screen_only.time_to_act_steps.max': 22}})[0]).toMatch(/^worse:/);
});

test('ratchet: an improvement not taken into the baseline fails', () => {
  expect(compare(base(3), {s: {'screen_only.actions': 2}})[0]).toMatch(/^improvement not taken into the baseline/);
});

test('ratchet: a missing value fails, and so does a value without a baseline', () => {
  expect(compare(base(3), {s: {}})).toEqual(['missing value: s screen_only.actions (baseline 3)']);
  expect(compare(base(3), {s: {'screen_only.actions': 3, 'screen_only.looks': 1}})[0]).toMatch(/^not in the baseline/);
});

test('ratchet: a baseline made worse than the reference needs a decision id', () => {
  expect(compare(base(4), {s: {'screen_only.actions': 4}}, base(3))[0]).toMatch(/^baseline made worse without a decision id/);
  expect(compare(base(4, {decision: 'R-02'}), {s: {'screen_only.actions': 4}}, base(3))).toEqual([]);
});

test('ratchet: --update takes improvements and refuses a worse value without a decision', () => {
  expect(update(base(3), {s: {'screen_only.actions': 2}}).baseline.scenarios.s['screen_only.actions'].value).toBe(2);
  const refused = update(base(3), {s: {'screen_only.actions': 4}});
  expect(refused.refused.length).toBe(1);
  expect(refused.baseline.scenarios.s['screen_only.actions'].value).toBe(3);
  const decided = update(base(3), {s: {'screen_only.actions': 4}}, 'R-02');
  expect(decided.baseline.scenarios.s['screen_only.actions']).toEqual({value: 4, tolerance: 0, decision: 'R-02'});
});

test('known-failing: an entry matches by the fields it names, and an unmatched entry is stale', () => {
  const entries: KnownEntry[] = [
    {finding: 'UXF-001', gate: 'axe', page: '/a', detail: 'color-contrast'},
    {finding: 'UXF-002', gate: 'overflow', page: '/b'},
  ];
  expect(matchKnown({gate: 'axe', page: '/a', viewport: '1366x768', theme: 'dark', detail: 'color-contrast'}, entries)?.finding).toBe('UXF-001');
  expect(matchKnown({gate: 'axe', page: '/a', detail: 'region'}, entries)).toBeUndefined();
  expect(matchKnown({gate: 'overflow', page: '/c'}, entries)).toBeUndefined();
  expect(staleEntries(entries, [entryKey(entries[0])]).map(e => e.finding)).toEqual(['UXF-002']);
});

/**
 * A git repository in the test's output directory: `main` (origin/main) with one commit, holding the baseline value
 * `onMain` when given, and a branch off it with one commit per entry of `branch` (a baseline value, or no baseline
 * change). Returns the commit ids, main first.
 */
function branchRepo(dir: string, onMain: number | undefined, branch: Array<number | undefined>): string[] {
  fs.mkdirSync(path.join(dir, 'ux'), {recursive: true});
  const git = (...args: string[]) => execFileSync('git', ['-c', 'user.name=ux', '-c', 'user.email=ux@example.org',
    '-c', 'commit.gpgsign=false', '-c', 'core.hooksPath=/dev/null', ...args], {cwd: dir, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe']}).trim();
  const commit = (i: number, value: number | undefined) => {
    if (value !== undefined) fs.writeFileSync(path.join(dir, BASELINE_PATH), JSON.stringify(base(value)) + '\n');
    else fs.writeFileSync(path.join(dir, `note-${i}`), `${i}\n`);
    git('add', '-A');
    git('commit', '-q', '-m', `commit ${i}`);
    return git('rev-parse', 'HEAD');
  };
  git('init', '-q', '-b', 'main');
  const ids = [commit(0, onMain)];
  git('update-ref', 'refs/remotes/origin/main', 'HEAD');
  git('checkout', '-q', '-b', 'feat');
  for (const [i, v] of branch.entries()) ids.push(commit(i + 1, v));
  return ids;
}

test('ratchet T1: without a baseline at the merge base, the reference is the first commit of the branch that has one', () => {
  // The branch: a commit without a baseline, the first baseline (3), a lower one (2), then one raised again (4).
  const dir = test.info().outputPath('repo');
  const ids = branchRepo(dir, undefined, [undefined, 3, 2, 4]);
  const ref = referenceBaseline(dir);
  expect(ref.from).toBe(`first commit of the branch with ${BASELINE_PATH}, ${ids[2].slice(0, 12)} (the merge base ${ids[0].slice(0, 12)} with origin/main has none)`);
  expect(ref.baseline?.scenarios.s['screen_only.actions'].value).toBe(3);
  expect(compare(base(4), {s: {'screen_only.actions': 4}}, ref.baseline)).toEqual(['baseline made worse without a decision id: s screen_only.actions 3 -> 4']);
  // A value raised one commit before HEAD: the previous commit holds the raised value too, the branch's first does not.
  const dir2 = test.info().outputPath('repo-raised-earlier');
  branchRepo(dir2, undefined, [3, 4, undefined]);
  expect(compare(base(4), {s: {'screen_only.actions': 4}}, referenceBaseline(dir2).baseline)).toEqual(['baseline made worse without a decision id: s screen_only.actions 3 -> 4']);
});

test('ratchet T1: a baseline at the merge base stays the reference', () => {
  const dir = test.info().outputPath('repo');
  const ids = branchRepo(dir, 5, [4, undefined]);
  const ref = referenceBaseline(dir);
  expect(ref.from).toBe(`merge base ${ids[0].slice(0, 12)} with origin/main`);
  expect(ref.baseline?.scenarios.s['screen_only.actions'].value).toBe(5);
});
