// ux: the commands of the documentation site UX loop (ux/README.md). Run by scripts/ux.sh with
// `node --experimental-strip-types`.
//
//   ux.ts slowest                              print the ten slowest tests of the last run
//   ux.ts verify                               every gate result present, no unknown failure, no stale known entry
//   ux.ts ratchet [--update] [--decision <id>] compare the measured values with ux/baseline.json (§ 6)
//   ux.ts gate                                 verify, then ratchet
//   ux.ts round <n>                            write ux/rounds/R-nn/ from a run with UX_MODE=round

import {execFileSync} from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import {chromium} from '@playwright/test';
import {checkFindings} from '../lib/findings.ts';
import {entryKey, staleEntries, type Failure, type Known} from '../lib/known.ts';
import {compare, update, type Baseline, type Measured} from '../lib/ratchet.ts';
import {keepRaw, measuredFailures, measuredOnly as measuredOnlyRows, roundRatchet} from '../lib/round.ts';

const here = import.meta.dirname;
const repoRoot = path.resolve(here, '..', '..', '..');
const uxDir = path.join(repoRoot, 'ux');
const outDir = process.env.UX_OUT ?? path.join(repoRoot, 'website', 'ux', '.out');
const resultsDir = path.join(outDir, 'results');
const baselineFile = path.join(uxDir, 'baseline.json');
const readJson = <T>(file: string): T => JSON.parse(fs.readFileSync(file, 'utf8')) as T;

type Viewport = {name: string; width: number; height: number};
type Adapter = {
  site: {sitemap: string; sitemap_origin: string};
  viewports: {gating: Viewport[]; measured: Viewport[]};
  themes: string[];
  tasks: Array<{id: string; anchor: boolean; goal: string}>;
};
type Moment = {n: number; label: string; path: string; glance: number; scrolls: number; reveals: number; reading: number; shot?: string};
type Result = {
  kind: 'page' | 'task';
  id: string;
  gating: boolean;
  failures: Failure[];
  known: string[];
  unknown: Failure[];
  metrics: Record<string, number>;
  info?: {task?: string; anchor?: boolean; viewport?: string; theme?: string; completed?: boolean; reason?: string;
    keyboard?: {completed: boolean; keys: number; reason: string}; moments?: Moment[]};
};

const adapter = readJson<Adapter>(path.join(uxDir, 'adapter.json'));
const known = readJson<Known>(path.join(uxDir, 'known-failing.json'));

function results(): Result[] {
  if (!fs.existsSync(resultsDir)) return [];
  return fs.readdirSync(resultsDir).filter(f => f.endsWith('.json')).sort().map(f => readJson<Result>(path.join(resultsDir, f)));
}

function sitemapPages(): string[] {
  const xml = fs.readFileSync(path.join(repoRoot, adapter.site.sitemap), 'utf8');
  return [...new Set([...xml.matchAll(/<loc>([^<]+)<\/loc>/g)].map(m => m[1].replace(adapter.site.sitemap_origin, '')))].sort();
}

function expectedTaskScenarios(): string[] {
  return adapter.tasks.flatMap(t => adapter.viewports.gating.flatMap(v => adapter.themes.map(th => `${t.id}@${v.name}/${th}`)));
}

const PAGE_KEYS = ['overflow.count', 'axe.serious_critical.light', 'axe.serious_critical.dark'];

/** The ratchet's measured values: every gating task scenario, and the per-page counts as `page:<path>`. */
function measured(rs: Result[]): Measured {
  const out: Measured = {};
  for (const r of rs) {
    if (!r.gating) continue;
    if (r.kind === 'task') {
      const {external_requests: _, ...m} = r.metrics;
      out[r.id] = m;
    } else if (r.kind === 'page') {
      out[`page:${r.id}`] = Object.fromEntries(PAGE_KEYS.map(k => [k, r.metrics[k] ?? Number.NaN]));
    }
  }
  return out;
}

type ReportJson = {suites: Suite[]; stats: {expected: number; unexpected: number; skipped: number; flaky: number; duration: number}};
type Suite = {title: string; suites?: Suite[]; specs?: Array<{title: string; file: string; tests: Array<{results: Array<{duration: number; status: string}>}>}>};

function slowest(): void {
  const file = path.join(outDir, 'report.json');
  if (!fs.existsSync(file)) { console.log('ux: no report.json, no slowest tests to print'); return; }
  const report = readJson<ReportJson>(file);
  const rows: Array<[number, string]> = [];
  const walk = (s: Suite) => {
    for (const spec of s.specs ?? []) for (const t of spec.tests) for (const r of t.results) rows.push([r.duration, `${spec.file} › ${spec.title}`]);
    for (const c of s.suites ?? []) walk(c);
  };
  report.suites.forEach(walk);
  rows.sort((a, b) => b[0] - a[0]);
  console.log(`ux: ten slowest of ${rows.length} tests (Playwright timeout 60 s each):`);
  for (const [ms, name] of rows.slice(0, 10)) console.log(`  ${(ms / 1000).toFixed(1).padStart(6)} s  ${name}`);
  const s = report.stats;
  console.log(`ux: ${s.expected} passed, ${s.unexpected} failed, ${s.flaky} flaky, ${s.skipped} skipped in ${(s.duration / 1000).toFixed(1)} s`);
}

function verify(rs: Result[]): string[] {
  const problems: string[] = [];
  const pages = new Set(rs.filter(r => r.kind === 'page' && r.gating).map(r => r.id));
  for (const p of sitemapPages()) if (!pages.has(p)) problems.push(`no layout result for page ${p}`);
  const tasks = new Set(rs.filter(r => r.kind === 'task' && r.gating).map(r => r.id));
  for (const s of expectedTaskScenarios()) if (!tasks.has(s)) problems.push(`no screen-only result for ${s}`);
  for (const r of rs) for (const f of r.unknown ?? []) problems.push(`gate ${f.gate} fails on ${f.page ?? f.task} ${f.viewport} ${f.theme}: ${f.detail}`);
  for (const e of staleEntries(known.entries, rs.flatMap(r => r.known ?? []))) {
    problems.push(`known-failing entry matches nothing, its fix landed: remove it from ux/known-failing.json and close ${e.finding} (${entryKey(e)})`);
  }
  for (const p of checkFindings(path.join(uxDir, 'findings'))) problems.push(`findings: ${p}`);
  return problems;
}

function git(args: string[]): string | undefined {
  try {
    return execFileSync('git', args, {cwd: repoRoot, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore']});
  } catch {
    return undefined;
  }
}

/** The baseline to compare with: the one at the merge base with origin/main, else the previous commit's. */
function referenceBaseline(): {baseline?: Baseline; from: string} {
  const rel = 'ux/baseline.json';
  const base = git(['merge-base', 'HEAD', 'origin/main'])?.trim();
  if (base) {
    const text = git(['show', `${base}:${rel}`]);
    if (text) return {baseline: JSON.parse(text) as Baseline, from: `merge base ${base.slice(0, 12)} with origin/main`};
  }
  const head = git(['show', `HEAD:${rel}`]);
  const current = fs.existsSync(baselineFile) ? fs.readFileSync(baselineFile, 'utf8') : undefined;
  if (head && head !== current) return {baseline: JSON.parse(head) as Baseline, from: 'HEAD (the baseline has uncommitted changes)'};
  const prev = git(['show', `HEAD~1:${rel}`]);
  if (prev) return {baseline: JSON.parse(prev) as Baseline, from: 'HEAD~1'};
  return {from: 'none: no earlier baseline in git'};
}

function ratchet(args: string[]): number {
  const m = measured(results());
  if (Object.keys(m).length === 0) { console.error('ux ratchet: no measured values; run the gates first'); return 1; }
  const current = fs.existsSync(baselineFile) ? readJson<Baseline>(baselineFile) : undefined;
  const di = args.indexOf('--decision');
  const decision = di >= 0 ? args[di + 1] : undefined;
  if (di >= 0 && !decision) { console.error('ux ratchet: --decision needs an id'); return 2; }
  if (args.includes('--update')) {
    const u = update(current, m, decision);
    fs.writeFileSync(baselineFile, JSON.stringify(u.baseline, null, 1) + '\n');
    for (const d of u.dropped) console.log(`ux ratchet: dropped (no longer measured): ${d}`);
    for (const r of u.refused) console.error(`ux ratchet: refused: ${r}`);
    console.log(`ux ratchet: wrote ${path.relative(repoRoot, baselineFile)} (${Object.keys(u.baseline.scenarios).length} scenarios)`);
    return u.refused.length ? 1 : 0;
  }
  if (!current) { console.error('ux ratchet: no ux/baseline.json; write the first one with --update'); return 1; }
  const ref = referenceBaseline();
  const problems = compare(current, m, ref.baseline);
  const keys = Object.values(current.scenarios).reduce((n, s) => n + Object.keys(s).length, 0);
  console.log(`ux ratchet: ${keys} keys in ${Object.keys(current.scenarios).length} scenarios, reference baseline: ${ref.from}`);
  for (const p of problems) console.error(`ux ratchet: ${p}`);
  console.log(problems.length ? `ux ratchet: FAIL (${problems.length})` : 'ux ratchet: pass');
  return problems.length ? 1 : 0;
}

function gate(): number {
  const problems = verify(results());
  for (const p of problems) console.error(`ux verify: ${p}`);
  const byGate = new Map<string, {failures: number; findings: Set<string>}>();
  for (const r of results()) {
    if (!r.gating) continue;
    for (const f of r.failures) {
      const g = byGate.get(f.gate) ?? {failures: 0, findings: new Set<string>()};
      g.failures += 1;
      byGate.set(f.gate, g);
    }
    for (const k of r.known ?? []) {
      const g = byGate.get(k.split(' ')[1]);
      if (g) g.findings.add(k.split(' ')[0]);
    }
  }
  for (const name of GATES) {
    const g = byGate.get(name);
    console.log(`ux gate ${name}: ${g ? `known-failing (${g.failures} failures, ${[...g.findings].sort().join(', ')})` : 'pass'}`);
  }
  console.log(problems.length ? `ux verify: FAIL (${problems.length})` : 'ux verify: pass');
  const r = ratchet([]);
  return problems.length || r ? 1 : 0;
}

const GATES = ['overflow', 'always-visible', 'truncation', 'reduced-motion', 'axe', 'screen-only', 'keyboard'];

// ---- round ----------------------------------------------------------------------------------------------------

const TREND_KEYS = [
  'screen_only.actions', 'screen_only.looks', 'screen_only.steers', 'screen_only.time_to_act_steps.max',
  'glance_cost.median', 'glance_cost.p95', 'layout_shift.per_minute', 'reading_load.max', 'reading_load.median', 'keyboard.actions',
];
const SHORT: Record<string, string> = {
  'screen_only.actions': 'actions', 'screen_only.looks': 'looks', 'screen_only.steers': 'steers',
  'screen_only.time_to_act_steps.max': 'tta max', 'glance_cost.median': 'glance med', 'glance_cost.p95': 'glance p95',
  'layout_shift.per_minute': 'shift/min', 'reading_load.max': 'read max', 'reading_load.median': 'read med', 'keyboard.actions': 'keys',
};

function fmt(x: number | undefined): string {
  if (x === undefined || Number.isNaN(x)) return '–';
  return Number.isInteger(x) ? String(x) : x.toFixed(x < 1 ? 4 : 1);
}

function sum(xs: number[]): number { return xs.reduce((a, b) => a + b, 0); }

function cell(v: number | undefined, base: number | undefined, last: number | undefined): string {
  let s = fmt(v);
  if (base !== undefined && v !== undefined && Math.abs(v - base) > 1e-9) s += ` (b ${fmt(base)})`;
  if (last !== undefined && v !== undefined && Math.abs(v - last) > 1e-9) s += ` (r ${fmt(last)})`;
  return s;
}

async function sheet(html: string, file: string, width: number): Promise<void> {
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({viewport: {width, height: 200}});
    await page.setContent(html, {waitUntil: 'load'});
    await page.screenshot({path: file, fullPage: true, type: 'jpeg', quality: 70});
  } finally {
    await browser.close();
  }
}

function img(file: string): string {
  return `data:image/jpeg;base64,${fs.readFileSync(file).toString('base64')}`;
}

async function round(nArg: string | undefined): Promise<number> {
  const n = Number(nArg);
  if (!Number.isInteger(n) || n < 1) { console.error('ux round: give the round number, e.g. `ux round 1`'); return 2; }
  const id = `R-${String(n).padStart(2, '0')}`;
  const roundsDir = path.join(uxDir, 'rounds');
  const dir = path.join(roundsDir, id);
  const rs = results();
  const tasks = rs.filter(r => r.kind === 'task');
  if (!tasks.some(r => !r.gating)) { console.error('ux round: the results hold no measured-only scenarios; run the gates with UX_MODE=round first'); return 1; }
  fs.rmSync(dir, {recursive: true, force: true});
  fs.mkdirSync(path.join(dir, 'shots'), {recursive: true});
  fs.mkdirSync(path.join(dir, 'sessions'), {recursive: true});

  const commit = git(['rev-parse', '--short=12', 'HEAD'])?.trim() ?? 'unknown';
  const dirty = (git(['status', '--porcelain', '--', 'website', 'docs', 'design', 'types', 'kpis', 'organizations']) ?? '').trim() !== '';
  const date = new Date().toISOString().slice(0, 10);
  const baseline = fs.existsSync(baselineFile) ? readJson<Baseline>(baselineFile) : undefined;
  const lastId = fs.existsSync(roundsDir)
    ? fs.readdirSync(roundsDir).filter(d => /^R-\d+$/.test(d) && Number(d.slice(2)) < n && fs.existsSync(path.join(roundsDir, d, 'round.json'))).sort().pop()
    : undefined;
  const last = lastId ? readJson<{scenarios: Record<string, Record<string, number>>}>(path.join(roundsDir, lastId, 'round.json')) : undefined;

  // Gates.
  const gating = rs.filter(r => r.gating);
  const gates = GATES.map(g => {
    const fs_ = gating.flatMap(r => r.failures.filter(f => f.gate === g));
    const findings = [...new Set(gating.flatMap(r => (r.known ?? []).filter(k => k.split(' ')[1] === g).map(k => k.split(' ')[0])))].sort();
    const unknown = gating.flatMap(r => (r.unknown ?? []).filter(f => f.gate === g)).length;
    return {gate: g, failures: fs_.length, unknown, findings, result: unknown ? 'fail' : fs_.length ? 'known-failing' : 'pass'};
  });
  const ref = referenceBaseline();
  const ratchetProblems = roundRatchet(baseline, measured(rs), ref.baseline);

  // Scenarios.
  const scen: Record<string, Record<string, number>> = {};
  for (const r of tasks.filter(t => t.gating)) { const {external_requests: _, ...m} = r.metrics; scen[r.id] = m; }
  const measuredOnly = measuredOnlyRows(tasks);
  const pages: Record<string, Record<string, number>> = {};
  for (const r of rs.filter(p => p.kind === 'page')) pages[r.id] = r.metrics;

  // Worst moments: the views where finding the next control cost most (steps to act, then glance, then words).
  const moments = tasks.filter(t => t.gating && t.info?.theme === adapter.themes[0]).flatMap(t =>
    (t.info?.moments ?? []).map(m => ({scenario: t.id, ...m, tta: 1 + m.scrolls + m.reveals})));
  moments.sort((a, b) => b.tta - a.tta || b.glance - a.glance || b.reading - a.reading || a.scenario.localeCompare(b.scenario) || a.n - b.n);
  const worst: typeof moments = [];
  for (const m of moments) {
    if (worst.length >= 5) break;
    const taskId = m.scenario.split('@')[0];
    if (worst.some(w => w.scenario.split('@')[0] === taskId && w.label === m.label)) continue;
    worst.push(m);
  }
  const worstShots: string[] = [];
  for (const [i, w] of worst.entries()) {
    const name = `worst-${i + 1}-${w.scenario.replace(/[^A-Za-z0-9._-]+/g, '_')}-${w.n}.jpg`;
    if (w.shot && fs.existsSync(w.shot)) { fs.copyFileSync(w.shot, path.join(dir, 'shots', name)); worstShots.push(name); } else worstShots.push('');
  }

  // Contact sheets: each task's moments at the first gating viewport, one row per theme.
  const vp0 = adapter.viewports.gating[0];
  const sheets: string[] = [];
  for (const t of adapter.tasks) {
    const rows = adapter.themes.map(th => {
      const r = tasks.find(x => x.id === `${t.id}@${vp0.name}/${th}`);
      const cells = (r?.info?.moments ?? []).filter(m => m.shot && fs.existsSync(m.shot)).map(m =>
        `<figure><img src="${img(m.shot!)}"><figcaption>${th} · ${m.n} ${m.label.replace(/</g, '&lt;')} · glance ${m.glance}, scrolls ${m.scrolls}, words ${m.reading}</figcaption></figure>`);
      return `<div class="row">${cells.join('')}</div>`;
    });
    const html = `<!doctype html><html><head><style>body{margin:8px;font:12px sans-serif;background:#ddd}.row{display:flex;gap:6px;margin-bottom:6px}
      figure{margin:0;background:#fff;padding:3px}img{width:${Math.round(vp0.width / 4)}px;display:block}h1{font-size:14px;margin:0 0 6px}</style></head>
      <body><h1>${t.id} — ${t.goal.replace(/</g, '&lt;')} (${vp0.name}, frames 0.75 s after each moment)</h1>${rows.join('')}</body></html>`;
    const name = `sheet-${t.id}.jpg`;
    const cols = Math.max(1, ...adapter.themes.map(th => tasks.find(x => x.id === `${t.id}@${vp0.name}/${th}`)?.info?.moments?.length ?? 0));
    await sheet(html, path.join(dir, 'shots', name), 16 + cols * (Math.round(vp0.width / 4) + 12));
    sheets.push(name);
  }

  // Sessions and the raw results: the next run deletes outDir.
  const kept = keepRaw(outDir, dir);
  // Failures at the measured-only viewports, by gate and viewport: they do not gate, but they are kept.
  const measuredFails: Record<string, Record<string, number>> = {};
  for (const f of measuredFailures(rs)) {
    const byViewport = measuredFails[f.gate] ??= {};
    byViewport[f.viewport ?? '?'] = (byViewport[f.viewport ?? '?'] ?? 0) + 1;
  }

  const roundJson = {
    round: id, date, commit, dirty, recording: 'JSONL per task session (sessions/), from website/ux/lib/bot.ts; no rrweb, no Playwright trace',
    gates, ratchet: {problems: ratchetProblems}, scenarios: scen, measured_only: measuredOnly, measured_failures: measuredFails, pages,
    worst: worst.map((w, i) => ({...w, shot: worstShots[i] || undefined})), sheets, raw: {results: kept.results, sessions: kept.sessions},
    missing_inputs: ['survey (no person in round 0)', 'L4 keyed replay and L5 probe (not built: no paid APIs)', 'review-heuristics.md and review-report.md (two review agents run after this command)', 'triage.md'],
  };
  fs.writeFileSync(path.join(dir, 'round.json'), JSON.stringify(roundJson, null, 1) + '\n');

  // report.md
  const L: string[] = [];
  L.push(`# ${id}: documentation site UX round`, '');
  L.push(`Date ${date}, commit \`${commit}\`${dirty ? ' with uncommitted site changes' : ''}. Written by \`ux round ${n}\` (scripts/ux.sh). Baseline: \`ux/baseline.json\`; last round: ${lastId ?? 'none'}.`, '');
  L.push('## Gates (every merge)', '', '| gate | result | failures | findings |', '|---|---|---|---|');
  for (const g of gates) L.push(`| ${g.gate} | ${g.result} | ${g.failures} | ${g.findings.join(', ') || '–'} |`);
  L.push(`| ratchet | ${ratchetProblems.length ? 'fail' : 'pass'} | ${ratchetProblems.length} | – |`, '');
  if (ratchetProblems.length) { L.push('Ratchet problems:', ''); for (const p of ratchetProblems.slice(0, 20)) L.push(`- ${p}`); L.push(''); }
  L.push('## Metrics per scenario (gating viewports)', '', 'Lower is better. `(b x)`: the baseline value when it differs; `(r x)`: the last round\'s when it differs. Anchor tasks are marked ⚓.', '');
  L.push(`| scenario | ${TREND_KEYS.map(k => SHORT[k]).join(' | ')} |`, `|---|${TREND_KEYS.map(() => '---').join('|')}|`);
  for (const s of Object.keys(scen).sort()) {
    const anchor = adapter.tasks.find(t => t.id === s.split('@')[0])?.anchor ? ' ⚓' : '';
    L.push(`| ${s}${anchor} | ${TREND_KEYS.map(k => cell(scen[s][k], baseline?.scenarios[s]?.[k]?.value, last?.scenarios[s]?.[k])).join(' | ')} |`);
  }
  L.push('', '## Measured-only viewports (not gated)', '', `| scenario | done | keys done | ${TREND_KEYS.map(k => SHORT[k]).join(' | ')} |`, `|---|---|---|${TREND_KEYS.map(() => '---').join('|')}|`);
  for (const s of Object.keys(measuredOnly).sort()) {
    const m = measuredOnly[s];
    L.push(`| ${s} | ${m.completed ? 'yes' : 'no'} | ${m.keyboard_completed ? 'yes' : 'no'} | ${TREND_KEYS.map(k => fmt(m[k])).join(' | ')} |`);
  }
  const failedMeasured = tasks.filter(t => !t.gating && !t.info?.completed);
  if (failedMeasured.length) { L.push(''); for (const t of failedMeasured) L.push(`- ${t.id}: ${t.info?.reason}`); }
  const measuredViewports = adapter.viewports.measured.map(v => v.name);
  L.push('', 'Gate failures at the measured-only viewports (page records and task moments; not gated):', '');
  L.push(`| gate | ${measuredViewports.join(' | ')} |`, `|---|${measuredViewports.map(() => '---').join('|')}|`);
  const failedGates = Object.keys(measuredFails).sort();
  for (const g of failedGates) L.push(`| ${g} | ${measuredViewports.map(v => String(measuredFails[g][v] ?? 0)).join(' | ')} |`);
  if (failedGates.length === 0) L.push(`| – | ${measuredViewports.map(() => '0').join(' | ')} |`);
  const gatingPages = rs.filter(p => p.kind === 'page' && p.gating).length;
  L.push('', '## Pages', '', `${gatingPages} pages of the sitemap, ${Object.keys(pages).length - gatingPages} measured-only page records (\`<page>@<viewport>\`). Records with a count above 0; a gating record sums both gating viewports and both themes:`, '');
  L.push('| page | counts |', '|---|---|');
  let anyPage = false;
  for (const p of Object.keys(pages).sort()) {
    const nz = Object.entries(pages[p]).filter(([, v]) => v > 0);
    if (nz.length) { anyPage = true; L.push(`| ${p} | ${nz.map(([k, v]) => `${k} ${v}`).join(', ')} |`); }
  }
  if (!anyPage) L.push('| – | none |');
  L.push('', '## Worst moments', '', 'Ranked by steps to act on the next control (1 + scrolls + steers), then glance cost, then words in view; theme light, one per task and moment.', '');
  for (const [i, w] of worst.entries()) {
    L.push(`${i + 1}. ${w.scenario}, moment ${w.n} "${w.label}" on \`${w.path}\`: glance ${w.glance}, ${w.scrolls} scrolls, ${w.reveals} steers, ${w.reading} words in view.`);
    if (worstShots[i]) L.push('', `   ![${w.scenario} moment ${w.n}](shots/${worstShots[i]})`, '');
  }
  L.push('', '## Contact sheets', '', `Each task's moments at ${vp0.name}, both themes, frames 0.75 s after each moment.`, '');
  for (const s of sheets) L.push(`- [${s}](shots/${s})`);
  L.push('', '## Missing inputs', '');
  for (const m of roundJson.missing_inputs) L.push(`- ${m}`);
  L.push('', `Recording: ${roundJson.recording}. Raw results: \`results/\` (${kept.results} files, one per test), sessions: \`sessions/\` (${kept.sessions} files).`, '');
  fs.writeFileSync(path.join(dir, 'report.md'), L.join('\n'));

  // trend.md
  const trend = path.join(roundsDir, 'trend.md');
  const agg = (k: string) => {
    const vals = Object.values(scen).map(s => s[k]).filter(v => v !== undefined);
    return k.includes('.max') || k.endsWith('.p95') ? Math.max(0, ...vals) : sum(vals);
  };
  const header = ['# Trend of the documentation site UX loop', '',
    'One row per round. Ratchet keys over the gating task scenarios: `.max` and `.p95` keys as the maximum, the others summed. Lower is better.', '',
    `| round | date | commit | gates pass | known-failing | ratchet | ${TREND_KEYS.map(k => SHORT[k]).join(' | ')} |`,
    `|---|---|---|---|---|---|${TREND_KEYS.map(() => '---').join('|')}|`];
  let lines = fs.existsSync(trend) ? fs.readFileSync(trend, 'utf8').trimEnd().split('\n') : header;
  lines = lines.filter(l => !l.startsWith(`| ${id} |`));
  lines.push(`| ${id} | ${date} | ${commit} | ${gates.filter(g => g.result === 'pass').length}/${gates.length} | ${gates.filter(g => g.result === 'known-failing').map(g => g.gate).join(', ') || '–'} | ${ratchetProblems.length ? 'fail' : 'pass'} | ${TREND_KEYS.map(k => fmt(agg(k))).join(' | ')} |`);
  fs.writeFileSync(trend, lines.join('\n') + '\n');

  console.log(`ux round: wrote ${path.relative(repoRoot, dir)}/ (report.md, round.json, ${worstShots.filter(Boolean).length} worst shots, ${sheets.length} contact sheets, sessions/) and appended ux/rounds/trend.md`);
  return 0;
}

async function main(): Promise<number> {
  const [cmd, ...args] = process.argv.slice(2);
  switch (cmd) {
    case 'slowest': slowest(); return 0;
    case 'verify': { const p = verify(results()); for (const x of p) console.error(`ux verify: ${x}`); return p.length ? 1 : 0; }
    case 'ratchet': return ratchet(args);
    case 'gate': return gate();
    case 'round': return round(args[0]);
    default:
      console.error('usage: ux.ts slowest | verify | ratchet [--update] [--decision <id>] | gate | round <n>');
      return 2;
  }
}

process.exitCode = await main();
