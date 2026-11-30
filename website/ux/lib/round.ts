// The parts of `ux.ts round` that decide what a round keeps: pure functions over the results of a run, read by
// tools/ux.ts and by specs/round.spec.ts.

import fs from 'node:fs';
import path from 'node:path';
import type {Failure} from './known.ts';
import {compare, type Baseline, type Measured} from './ratchet.ts';

export type RoundResult = {
  kind: 'page' | 'task';
  id: string;
  gating: boolean;
  failures: Failure[];
  metrics: Record<string, number>;
  info?: {completed?: boolean; keyboard?: {completed: boolean}; shift?: number};
};

export type MeasuredOnlyRow = Record<string, number>;

/**
 * The round's ratchet: the gate's rules over the round's measured values, the reference baseline included, and the
 * commit of the reference (lib/reference.ts `from`), so the round says what it compared with.
 */
export function roundRatchet(baseline: Baseline | undefined, measured: Measured,
  reference: {baseline?: Baseline; from: string}): {reference: string; problems: string[]} {
  return {reference: reference.from, problems: baseline ? compare(baseline, measured, reference.baseline) : ['no baseline']};
}

export const round4 = (x: number) => Math.round(x * 10_000) / 10_000;

/**
 * `layout_shift.per_minute` before rounding: the summed shift per minute of a modelled reading time, 2 s per action and
 * 1 s per look (ux/README.md § Metrics).
 */
export function shiftPerMinute(shift: number, actions: number, looks: number): number {
  const minutes = (2 * actions + looks) / 60;
  return minutes > 0 ? shift / minutes : 0;
}

/**
 * The row of ux/rounds/trend.md: each key over the gating task scenarios, `.max` and `.p95` keys as the maximum, the
 * others summed. The shift rate is summed from each scenario's unrounded rate (its raw shift) and the sum rounded.
 */
export function trendRow(tasks: RoundResult[], keys: string[]): Record<string, number> {
  const rows = tasks.filter(t => t.kind === 'task' && t.gating);
  const value = (r: RoundResult, k: string): number | undefined => k === 'layout_shift.per_minute' && r.info?.shift !== undefined
    ? shiftPerMinute(r.info.shift, r.metrics['screen_only.actions'] ?? 0, r.metrics['screen_only.looks'] ?? 0)
    : r.metrics[k];
  return Object.fromEntries(keys.map(k => {
    const vals = rows.map(r => value(r, k)).filter((v): v is number => v !== undefined);
    if (k.includes('.max') || k.endsWith('.p95')) return [k, Math.max(0, ...vals)];
    const total = vals.reduce((a, b) => a + b, 0);
    return [k, k === 'layout_shift.per_minute' ? round4(total) : total];
  }));
}

/** A value of a report table: an integer as it is, a rate below 1 to 4 places, else to 1 place; – when missing. */
export function fmt(x: number | undefined): string {
  if (x === undefined || Number.isNaN(x)) return '–';
  return Number.isInteger(x) ? String(x) : x.toFixed(x < 1 ? 4 : 1);
}

/** A value with `(b x)`, the baseline's, and `(r x)`, the last round's, each when it differs. */
export function cell(v: number | undefined, base: number | undefined, last: number | undefined): string {
  let s = fmt(v);
  if (base !== undefined && v !== undefined && Math.abs(v - base) > 1e-9) s += ` (b ${fmt(base)})`;
  if (last !== undefined && v !== undefined && Math.abs(v - last) > 1e-9) s += ` (r ${fmt(last)})`;
  return s;
}

/**
 * The rows of report.md's measured-only table: scenario, done, keys done, then each key, with `(r x)` where it differs
 * from the last round's `measured_only`.
 */
export function measuredOnlyLines(rows: Record<string, MeasuredOnlyRow>, keys: string[], last?: Record<string, MeasuredOnlyRow>): string[] {
  return Object.keys(rows).sort().map(s => {
    const m = rows[s];
    return `| ${s} | ${m.completed ? 'yes' : 'no'} | ${m.keyboard_completed ? 'yes' : 'no'} | ${keys.map(k => cell(m[k], undefined, last?.[s]?.[k])).join(' | ')} |`;
  });
}

/**
 * One row per measured-only task scenario: its metrics, whether the screen-only and keyboard passes completed, and
 * `failures.<gate>`, the number of gate failures the scenario showed (they do not gate there, but they are kept).
 */
export function measuredOnly(tasks: RoundResult[]): Record<string, MeasuredOnlyRow> {
  const out: Record<string, MeasuredOnlyRow> = {};
  for (const r of tasks.filter(t => t.kind === 'task' && !t.gating)) {
    const {external_requests: _, ...m} = r.metrics;
    const row: MeasuredOnlyRow = {...m, completed: r.info?.completed ? 1 : 0, keyboard_completed: r.info?.keyboard?.completed ? 1 : 0};
    for (const f of r.failures ?? []) row[`failures.${f.gate}`] = (row[`failures.${f.gate}`] ?? 0) + 1;
    out[r.id] = row;
  }
  return out;
}

/** The gate failures of the records that do not gate (measured-only viewports), in the order of the records. */
export function measuredFailures(rs: RoundResult[]): Failure[] {
  return rs.filter(r => !r.gating).flatMap(r => r.failures ?? []);
}

/**
 * Copy what a later run would delete from outDir into the round directory: the task sessions, and the raw result of
 * every test (results/*.json) so the round's numbers can be recomputed. A path into outDir inside a result (a moment's
 * screenshot) is written relative to outDir, so no machine path enters the repository. The per-moment screenshots
 * themselves are not kept: the worst moments and the contact sheets are.
 */
export function keepRaw(outDir: string, roundDir: string): {sessions: number; results: number} {
  const counts = {sessions: 0, results: 0};
  const sessions = path.join(outDir, 'sessions');
  fs.mkdirSync(path.join(roundDir, 'sessions'), {recursive: true});
  for (const f of fs.existsSync(sessions) ? fs.readdirSync(sessions) : []) {
    fs.copyFileSync(path.join(sessions, f), path.join(roundDir, 'sessions', f));
    counts.sessions += 1;
  }
  const results = path.join(outDir, 'results');
  fs.mkdirSync(path.join(roundDir, 'results'), {recursive: true});
  const prefix = path.resolve(outDir) + path.sep;
  for (const f of fs.existsSync(results) ? fs.readdirSync(results).filter(x => x.endsWith('.json')).sort() : []) {
    const value = JSON.parse(fs.readFileSync(path.join(results, f), 'utf8'), (_k, v: unknown) =>
      typeof v === 'string' && v.startsWith(prefix) ? v.slice(prefix.length).split(path.sep).join('/') : v);
    fs.writeFileSync(path.join(roundDir, 'results', f), JSON.stringify(value, null, 1) + '\n');
    counts.results += 1;
  }
  return counts;
}
