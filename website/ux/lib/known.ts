// Known-failing entries (ux/known-failing.json): a gate failure the site shows today, tied to its finding.
// Pure functions, read by the specs and by tools/ux.ts.

export type Failure = {gate: string; page?: string; task?: string; viewport?: string; theme?: string; detail?: string};
export type KnownEntry = Failure & {finding: string};
export type Known = {about: string; entries: KnownEntry[]};

const FIELDS = ['gate', 'page', 'task', 'viewport', 'theme', 'detail'] as const;

export function entryKey(e: KnownEntry): string {
  return [e.finding, e.gate, e.page ?? '*', e.task ?? '*', e.viewport ?? '*', e.theme ?? '*', e.detail ?? '*'].join(' ');
}

export function matchKnown(f: Failure, entries: KnownEntry[]): KnownEntry | undefined {
  return entries.find(e => FIELDS.every(k => e[k] === undefined || e[k] === '*' || e[k] === f[k]));
}

/** Entries that matched no failure of a full run: their fix landed, so the entry and its finding are closed. */
export function staleEntries(entries: KnownEntry[], matchedKeys: Iterable<string>): KnownEntry[] {
  const matched = new Set(matchedKeys);
  return entries.filter(e => !matched.has(entryKey(e)));
}
