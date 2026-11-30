// The ratchet of SKILL.md § 6 over ux/baseline.json. Every key is lower-is-better. Pure functions, read by
// tools/ux.ts and by specs/ratchet.spec.ts.

export type Tolerance = number | `${number}%`;
export type Entry = {value: number; tolerance: Tolerance; decision?: string};
export type Baseline = {about: string; scenarios: Record<string, Record<string, Entry>>; tolerances: Record<string, Tolerance>};
export type Measured = Record<string, Record<string, number>>;

export const TOLERANCES: Record<string, Tolerance> = {counts: 0, steps: '5%', layout_shift: 0.01};

/** The tolerance class of a key: steps for time_to_act in steps, layout_shift for the shift rate, counts for the rest. */
export function toleranceClass(key: string): keyof typeof TOLERANCES {
  if (key.startsWith('layout_shift.')) return 'layout_shift';
  if (key.includes('_steps.')) return 'steps';
  return 'counts';
}

export function slack(value: number, tol: Tolerance): number {
  return typeof tol === 'string' ? Math.abs(value) * Number(tol.slice(0, -1)) / 100 : tol;
}

const EPS = 1e-9;

/** Every reason the ratchet fails, one line each; empty when it passes. */
export function compare(baseline: Baseline, measured: Measured, reference?: Baseline): string[] {
  const out: string[] = [];
  for (const [scenario, keys] of Object.entries(baseline.scenarios)) {
    for (const [key, e] of Object.entries(keys)) {
      const m = measured[scenario]?.[key];
      if (m === undefined || Number.isNaN(m)) { out.push(`missing value: ${scenario} ${key} (baseline ${e.value})`); continue; }
      const s = slack(e.value, e.tolerance);
      if (m > e.value + s + EPS) out.push(`worse: ${scenario} ${key} ${m} > baseline ${e.value} + tolerance ${e.tolerance}`);
      else if (m < e.value - s - EPS) out.push(`improvement not taken into the baseline: ${scenario} ${key} ${m} < baseline ${e.value} (run with --update)`);
    }
  }
  for (const [scenario, keys] of Object.entries(measured)) {
    for (const key of Object.keys(keys)) {
      if (baseline.scenarios[scenario]?.[key] === undefined) out.push(`not in the baseline: ${scenario} ${key} = ${keys[key]} (run with --update)`);
    }
  }
  if (reference) {
    for (const [scenario, keys] of Object.entries(baseline.scenarios)) {
      for (const [key, e] of Object.entries(keys)) {
        const r = reference.scenarios[scenario]?.[key];
        if (r !== undefined && e.value > r.value + EPS && !e.decision) {
          out.push(`baseline made worse without a decision id: ${scenario} ${key} ${r.value} -> ${e.value}`);
        }
      }
    }
  }
  return out;
}

/**
 * The baseline after --update: an improvement is taken, a value worse within its tolerance keeps the baseline, a value
 * worse beyond it is taken only with a decision id (else it is listed in refused). New keys are taken as measured;
 * keys no longer measured are dropped.
 */
export function update(baseline: Baseline | undefined, measured: Measured, decision?: string): {baseline: Baseline; refused: string[]; dropped: string[]} {
  const scenarios: Baseline['scenarios'] = {};
  const refused: string[] = [];
  const dropped: string[] = [];
  for (const [scenario, keys] of Object.entries(measured).sort(([a], [b]) => a.localeCompare(b))) {
    scenarios[scenario] = {};
    for (const [key, m] of Object.entries(keys).sort(([a], [b]) => a.localeCompare(b))) {
      const tolerance = TOLERANCES[toleranceClass(key)];
      const old = baseline?.scenarios[scenario]?.[key];
      if (!old) { scenarios[scenario][key] = {value: m, tolerance}; continue; }
      if (m <= old.value + EPS) {
        scenarios[scenario][key] = {value: m, tolerance, ...(m >= old.value - EPS && old.decision ? {decision: old.decision} : {})};
      } else if (m <= old.value + slack(old.value, tolerance) + EPS) {
        scenarios[scenario][key] = {...old, tolerance};
      } else if (decision) {
        scenarios[scenario][key] = {value: m, tolerance, decision};
      } else {
        scenarios[scenario][key] = {...old, tolerance};
        refused.push(`${scenario} ${key}: ${old.value} -> ${m} is worse beyond ${tolerance}; take it with --decision <id>`);
      }
    }
  }
  for (const [scenario, keys] of Object.entries(baseline?.scenarios ?? {})) {
    for (const key of Object.keys(keys)) if (measured[scenario]?.[key] === undefined) dropped.push(`${scenario} ${key}`);
  }
  return {
    baseline: {
      about: baseline?.about ?? 'Ratchet of the documentation site UX loop (ux/README.md). Lower is better for every key. Written by `ux ratchet --update`.',
      scenarios,
      tolerances: TOLERANCES,
    },
    refused,
    dropped,
  };
}
