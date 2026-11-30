# UX loop of the documentation site

The public site (`website/`) improves in measured rounds that never make a measured value worse
(`ui-iteration-loop`). This directory holds the loop's data; the code is under `website/ux/`.

| path | what |
|---|---|
| `adapter.json` | pages (the sitemap of the built site), reader tasks with their truth, viewports, themes, always-visible elements |
| `known-failing.json` | gate failures the site shows today, each tied to a finding |
| `baseline.json` | the ratchet: one value per scenario and key, lower is better |
| `findings/UXF-nnn.md` | one record per finding |
| `rounds/R-nn/` | one round: `report.md`, `round.json`, `shots/`, `sessions/`, `results/` (the raw result of every test, paths relative to the run's output directory); the reviews and `triage.md` are added after the command |
| `rounds/trend.md` | one row per round with the ratchet keys |
| `../website/ux/` | Playwright config, specs (`layout`, `screen-only`, `break`, `ratchet`, `round`, `findings`), `lib/`, `tools/ux.ts` |
| `../scripts/ux.sh` | the command: `check`, `round <n>`, `ratchet`, `inputs` |

## Commands

- `slot --here --tokens 6 task ux` runs every gate and the ratchet (every merge; also a step of
  `.github/workflows/pages.yml`). It builds the site first (`task docs`) when `website/build` is missing or older
  than its sources (`sh scripts/ux.sh inputs` lists them). The step after the build must end within 120 s; it prints its ten slowest tests, and
  Playwright stops a test at 60 s.
- `task ux` checks the site, not the repository. A change that touches a crate (`orgspec-docs` writes the
  generated pages) also runs `slot task check` before its push: pull request 32 went red on `cargo fmt --check`
  after green `task ux` runs.
- `slot --here --tokens 6 --timeout 20m task ux:round -- <n>` runs the gates in round mode (also the
  measured-only viewports, and a JPEG of every moment 0.75 s after it) and writes `rounds/R-nn/`. The next run
  deletes `website/ux/.out/`; the round keeps its raw results in `rounds/R-nn/results/`, its moment JPEGs only as the
  worst moments and the contact sheets.
- `sh scripts/ux.sh ratchet --update` rewrites `baseline.json` from the last run: improvements are taken, a value
  worse within its tolerance keeps the old value, a value worse beyond it needs `--decision <id>` (the round's
  decision, e.g. `R-02`), written beside the value.

No request leaves the local server: every spec aborts requests to another host and counts them
(`external_requests` in each result).

## Gates

Every merge, against the built site, hermetic. A failure that matches an entry of `known-failing.json` passes;
an entry that matches no failure fails the run (its fix landed: remove the entry, close the finding).

| gate | checks | where |
|---|---|---|
| `overflow` | no horizontal document scroll; no painted thing (a line of text, an image, a box with a background or border, a box that clips or scrolls) past the border box of the block that holds it or past the viewport; content inside a box that clips or scrolls horizontally is contained | every page × gating viewport × theme |
| `always-visible` | navbar, theme toggle, and the docs sidebar (from 997 px, on `/orgspec/docs` pages) fully inside the viewport, not clipped by an ancestor, not covered at the centre; at the top of the page and scrolled to the middle, and at every moment of every task | pages and tasks |
| `truncation` | no text cut by an ellipsis, a line clamp or a nowrap clip without its full value in a `title` or `aria-label` | pages |
| `reduced-motion` | with `prefers-reduced-motion: reduce`: no smooth scrolling, no running animation or transition | pages |
| `axe` | axe-core 4.14.1 (through `@axe-core/playwright` 4.14.1), tags `wcag2a, wcag2aa, wcag21a, wcag21aa, wcag22aa`: 0 serious or critical; once per theme and responsive layout (viewports whose style sheets match the same `@media` rules share the result); one `axe.run` in the page (legacy mode: no blank page per pass for `axe.finishRun`) | pages |
| `screen-only` | the screen-only user completes the task: the target page shown with the truth element in view and uncovered | tasks × gating viewport × theme |
| `keyboard` | the same controls reached with Tab and pressed with Enter complete the task; PageDown/PageUp bring the truth into view | tasks |

The break-tests (`website/ux/specs/break.spec.ts`, `ratchet.spec.ts`) show each check failing on a page broken on
purpose, and each rule of the ratchet and of the known-failing list. `round.spec.ts` holds what a round keeps:
its ratchet compares with the reference baseline like the gate and names it (`ratchet.reference` in `round.json`, a
line in `report.md`), the gate failures of the measured-only viewports are kept (`measured_only.<scenario>.failures.<gate>` and `measured_failures` in `round.json`, a table in `report.md`), and
the raw results are copied into the round. `findings.spec.ts` refuses a closed S1 or S2
finding without `regression_asset`. No guidance cue: L0 and gate 6 do not apply; gate 4's "every fix in at most 2
actions" has no fixes on a docs site.

## The screen-only user

Deterministic code (`website/ux/lib/bot.ts`), no model. Each task starts at the site root and follows its route,
the visible link or button names a reader looks for (`adapter.json` `tasks[].route`). For each name it looks for
controls of that role and accessible name:

1. one fully in the viewport and uncovered at its centre: inside the primary content (`article`, or `main` without
   one) is glance 1, elsewhere (navbar, sidebar, table of contents) glance 2;
2. else the shown one nearest the viewport: it scrolls toward it, at most 80 % of the scroller's height per
   scroll, the innermost scroller that hides it first, then the window; glance 3;
3. else it steers: it presses the first visible reveal control (the navigation toggle, "Back to main menu", a
   collapsed sidebar category) and looks again.

It clicks the control's centre with the mouse, waits for the route change, the step's `await` result, and a quiet
DOM (100 ms without mutation). At the end it looks for the truth the same way. The keyboard pass replays the
controls the screen-only pass used, in a fresh page, with Tab (at most 400 per control) and Enter. After each Tab it
asks whether the focused element is one of the control's elements, which it looks up by role and name again only
after the DOM changed.

One test runs a task at one viewport in both themes, one screen-only replay per theme on one page. In the gate the
keyboard pass runs in the light theme; in dark it runs only when the two screen-only passes counted differently or
the page's tab order (every element Tab can focus, by tag, id, href and tabindex, at every moment) differed, else the
dark scenario takes the light pass's result (`measured` in the session's `keyboard` line). A round runs the keyboard
pass in both themes. Light and dark gave the same value of every key in every scenario of R-01 and R-02.

## Metrics

Per task scenario (`<task>@<viewport>/<theme>`, gating viewports only in the ratchet), all lower is better:

| key | definition |
|---|---|
| `screen_only.actions` | clicks and fills of the screen-only pass, steers included; scrolls are not actions |
| `screen_only.looks` | one per look for a control or the truth, plus one per scroll |
| `screen_only.steers` | reveal actions (menu toggle, category expansion) |
| `screen_only.time_to_act_steps.max` | per control and the truth: 1 + scrolls + steers before it could be used; the maximum |
| `glance_cost.median`, `.p95` | over the glances of the controls and the truth (1, 2, 3 as above); p95 is the nearest-rank value |
| `layout_shift.per_minute` | the layout shifts without recent input (PerformanceObserver `layout-shift`, summed over the task) per minute of a modelled reading time: 2 s per action and 1 s per look, so the value does not depend on the machine's speed |
| `reading_load.max`, `.median` | words of visible text whose line boxes intersect the viewport, at the start, after each action, and once the truth is in view |
| `keyboard.actions` | key presses of the keyboard pass (Tab, Enter, PageDown/PageUp) |

Per page (`page:<path>`): `overflow.count` (document scroll counted once, plus each spilling thing, summed over
gating viewports and themes) and `axe.serious_critical.light` / `.dark` (nodes with a serious or critical
violation, summed over gating viewports).

Tolerances: counts 0 (every key above but these two), steps 5 % (`time_to_act_steps`), `layout_shift` 0.01. The
ratchet fails on a value worse beyond its tolerance, an improvement not taken into the baseline, a missing value, a
measured value without a baseline entry, and a baseline value made worse than the reference baseline without a
`decision`. The reference is the baseline at the merge base with `origin/main`; when the merge base has none, the one
of the first commit of the branch that has one; else the previous commit's. The ratchet prints the commit it used.

## Recording

Each task session is a JSONL file (`website/ux/.out/sessions/`, copied into `rounds/R-nn/sessions/`): a header
line, then the events `start`, `look`, `scroll`, `steer`, `act`, `moment`, `end`, then the keyboard pass and the
metrics. No rrweb, no Playwright trace.
