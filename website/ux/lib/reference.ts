// The reference baseline of the ratchet's "baseline never made worse" check: which earlier ux/baseline.json the
// current one is compared with. Read by tools/ux.ts (gate and round) and by specs/ratchet.spec.ts.

import {execFileSync} from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import type {Baseline} from './ratchet.ts';

export const BASELINE_PATH = 'ux/baseline.json';

/** Run git in a repository; undefined when it fails (no such ref, no such file at a commit). */
export function gitIn(repo: string): (args: string[]) => string | undefined {
  return args => {
    try {
      return execFileSync('git', args, {cwd: repo, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore']});
    } catch {
      return undefined;
    }
  };
}

/**
 * The baseline to compare with: the one at the merge base with origin/main; when the merge base has none (the branch
 * that adds the loop), the one of the first commit of the branch that has one; else the previous commit's. `from`
 * names the commit used.
 */
export function referenceBaseline(repo: string): {baseline?: Baseline; from: string} {
  const git = gitIn(repo);
  const rel = BASELINE_PATH;
  const base = git(['merge-base', 'HEAD', 'origin/main'])?.trim();
  if (base) {
    const text = git(['show', `${base}:${rel}`]);
    if (text) return {baseline: JSON.parse(text) as Baseline, from: `merge base ${base.slice(0, 12)} with origin/main`};
    const touched = (git(['rev-list', '--reverse', `${base}..HEAD`, '--', rel]) ?? '').split('\n').filter(Boolean);
    for (const c of touched) {
      const first = git(['show', `${c}:${rel}`]);
      if (!first) continue;
      return {baseline: JSON.parse(first) as Baseline,
        from: `first commit of the branch with ${rel}, ${c.slice(0, 12)} (the merge base ${base.slice(0, 12)} with origin/main has none)`};
    }
  }
  const file = path.join(repo, rel);
  const head = git(['show', `HEAD:${rel}`]);
  const current = fs.existsSync(file) ? fs.readFileSync(file, 'utf8') : undefined;
  if (head && head !== current) return {baseline: JSON.parse(head) as Baseline, from: 'HEAD (the baseline has uncommitted changes)'};
  const prev = git(['show', `HEAD~1:${rel}`]);
  if (prev) return {baseline: JSON.parse(prev) as Baseline, from: 'HEAD~1'};
  return {from: 'none: no earlier baseline in git'};
}
