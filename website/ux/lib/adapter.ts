import fs from 'node:fs';
import path from 'node:path';
import {entryKey, matchKnown, type Failure, type Known} from './known';

export type {Failure} from './known';

export const repoRoot = path.resolve(__dirname, '..', '..', '..');
export const uxDir = path.join(repoRoot, 'ux');
export const outDir = process.env.UX_OUT ?? path.join(repoRoot, 'website', 'ux', '.out');
export const resultsDir = path.join(outDir, 'results');
export const mode: 'gate' | 'round' = process.env.UX_MODE === 'round' ? 'round' : 'gate';
export const momentsDir = path.join(outDir, 'moments');

export type Viewport = {name: string; width: number; height: number};
export type Named = {role: string; name?: string; pattern?: string; level?: number};
export type AlwaysVisible = Named & {id: string; min_width?: number; path_prefix?: string};
export type RouteStep = Named & {fill?: string; await?: Named & {text?: string}};
export type Truth = {path: string; role?: string; name?: string; pattern?: string; level?: number; text?: string; exact?: boolean};
export type Task = {id: string; anchor: boolean; goal: string; route: RouteStep[]; truth: Truth};
export type Adapter = {
  site: {build: string; base_path: string; start: string; ready: string; sitemap: string; sitemap_origin: string; min_pages: number; local_hosts: string[]};
  viewports: {gating: Viewport[]; measured: Viewport[]};
  themes: Array<'light' | 'dark'>;
  axe_tags: string[];
  always_visible: AlwaysVisible[];
  regions: {primary: string; navbar: string; sidebar: string; toc: string};
  reveal: Named[];
  tasks: Task[];
};

export const adapter: Adapter = JSON.parse(fs.readFileSync(path.join(uxDir, 'adapter.json'), 'utf8'));

/**
 * The tests of the screen-only spec: one per task and viewport, replaying the task in every theme on one page.
 * `keyboard` names the themes whose keyboard pass always runs: in the gate the first theme only (in another theme it
 * runs when its tab order or counts differ, bot.ts keyboardByTabOrder), in a round every theme.
 */
export type TaskTest = {task: Task; viewport: Viewport; gating: boolean; themes: Adapter['themes']; keyboard: Adapter['themes']};

export function taskTests(a: Adapter, m: 'gate' | 'round'): TaskTest[] {
  const viewports = [...a.viewports.gating.map(v => ({v, gating: true})), ...(m === 'round' ? a.viewports.measured.map(v => ({v, gating: false})) : [])];
  const keyboard = m === 'round' ? a.themes : a.themes.slice(0, 1);
  return a.tasks.flatMap(task => viewports.map(({v, gating}) => ({task, viewport: v, gating, themes: a.themes, keyboard})));
}

export function sitePages(): string[] {
  const file = path.join(repoRoot, adapter.site.sitemap);
  const xml = fs.readFileSync(file, 'utf8');
  const pages = [...xml.matchAll(/<loc>([^<]+)<\/loc>/g)].map(m => m[1].replace(adapter.site.sitemap_origin, ''));
  const unique = [...new Set(pages)].sort();
  if (unique.length < adapter.site.min_pages) {
    throw new Error(`${file} lists ${unique.length} pages, the adapter expects at least ${adapter.site.min_pages}`);
  }
  return unique;
}

export function nameOption(n: {name?: string; pattern?: string}): string | RegExp | undefined {
  if (n.pattern !== undefined) return new RegExp(n.pattern);
  return n.name;
}

export const known: Known = JSON.parse(fs.readFileSync(path.join(uxDir, 'known-failing.json'), 'utf8'));

export function slug(s: string): string {
  return s.replace(/^\/+|\/+$/g, '').replace(/[^A-Za-z0-9._-]+/g, '_') || 'root';
}

export type ResultRecord = {
  kind: 'page' | 'task' | 'break' | 'findings';
  id: string;
  gating: boolean;
  failures: Failure[];
  known: string[];
  unknown: Failure[];
  metrics: Record<string, number>;
  info?: Record<string, unknown>;
};

export function writeResult(r: Omit<ResultRecord, 'known' | 'unknown'>): ResultRecord {
  const knownKeys: string[] = [];
  const unknown: Failure[] = [];
  for (const f of r.failures) {
    const e = r.gating ? matchKnown(f, known.entries) : undefined;
    if (e) knownKeys.push(entryKey(e)); else unknown.push(f);
  }
  const rec: ResultRecord = {...r, known: [...new Set(knownKeys)], unknown: r.gating ? unknown : []};
  fs.mkdirSync(resultsDir, {recursive: true});
  fs.writeFileSync(path.join(resultsDir, `${r.kind}-${slug(r.id)}.json`), JSON.stringify(rec, null, 1));
  return rec;
}

export function describeFailures(fs_: Failure[]): string {
  return fs_.map(f => `${f.gate} ${f.page ?? f.task ?? ''} ${f.viewport ?? ''} ${f.theme ?? ''}: ${f.detail ?? ''}`).join('\n');
}
