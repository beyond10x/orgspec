import fs from 'node:fs';
import path from 'node:path';

// Finding records ux/findings/UXF-nnn.md (SKILL.md § 5). The header is the block between the first two `---` lines,
// one `field: value` per line. No S1 or S2 finding is closed without a regression asset.

export const FIELDS = [
  'id', 'title', 'class', 'severity', 'metric', 'status', 'found_by', 'found_on', 'evidence_recording',
  'evidence_screenshot', 'evidence_lines', 'regression_asset',
] as const;

export type Finding = Record<(typeof FIELDS)[number], string> & {file: string};

const CLASSES = ['layout', 'cue', 'affordance', 'copy', 'noise', 'engine', 'input'];
const SEVERITIES = ['S1', 'S2', 'S3'];
const STATUSES = ['open', 'closed'];
const FOUND_ON = ['A', 'B', 'both'];
const EMPTY = ['', 'none', '-', 'n/a', 'todo', 'tbd'];

export function parseFinding(file: string): Finding {
  const text = fs.readFileSync(file, 'utf8');
  const m = /^---\n([\s\S]*?)\n---\n/.exec(text);
  const header: Record<string, string> = {};
  if (m) {
    for (const line of m[1].split('\n')) {
      const kv = /^([a-z_]+):\s*(.*)$/.exec(line);
      if (kv) header[kv[1]] = kv[2].trim().replace(/^"(.*)"$/, '$1');
    }
  }
  return {...(header as Record<(typeof FIELDS)[number], string>), file};
}

/** Every problem of the records in dir, one line each; empty when the records hold the rules. */
export function checkFindings(dir: string): string[] {
  const problems: string[] = [];
  if (!fs.existsSync(dir)) return [`${dir}: no findings directory`];
  const files = fs.readdirSync(dir).filter(f => f.endsWith('.md') && f !== 'README.md').sort();
  for (const name of files) {
    const file = path.join(dir, name);
    const where = path.basename(file);
    if (!/^UXF-\d{3}\.md$/.test(name)) { problems.push(`${where}: a finding file is named UXF-nnn.md`); continue; }
    const f = parseFinding(file);
    for (const field of FIELDS) if (f[field] === undefined) problems.push(`${where}: header field ${field} is missing`);
    if (f.id !== undefined && f.id !== name.replace(/\.md$/, '')) problems.push(`${where}: id ${f.id} is not the file name`);
    if (f.class !== undefined && !CLASSES.includes(f.class)) problems.push(`${where}: class ${f.class} is not one of ${CLASSES.join('|')}`);
    if (f.severity !== undefined && !SEVERITIES.includes(f.severity)) problems.push(`${where}: severity ${f.severity} is not one of ${SEVERITIES.join('|')}`);
    if (f.status !== undefined && !STATUSES.includes(f.status)) problems.push(`${where}: status ${f.status} is not one of ${STATUSES.join('|')}`);
    if (f.found_on !== undefined && !FOUND_ON.includes(f.found_on)) problems.push(`${where}: found_on ${f.found_on} is not one of ${FOUND_ON.join('|')}`);
    const closedSevere = f.status === 'closed' && (f.severity === 'S1' || f.severity === 'S2');
    if (closedSevere && EMPTY.includes((f.regression_asset ?? '').toLowerCase())) {
      problems.push(`${where}: a closed ${f.severity} finding needs a regression_asset that failed before its fix`);
    }
  }
  return problems;
}
