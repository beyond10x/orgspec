import {expect, test} from '@playwright/test';
import {staleEntries, entryKey, matchKnown, type KnownEntry} from '../lib/known';
import {compare, update, type Baseline} from '../lib/ratchet';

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
