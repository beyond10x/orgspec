# R-01 report review

Verdict: fit to send. Every headline number recomputes exactly from the raw sessions. Default action: send the
round with the caveats of § 4, and take the items of § 2 and the tool defects T1–T10 into `triage.md`.

Inputs read: `report.md`, `round.json`, `shots/` (5 worst moments, 8 contact sheets), all 96 files of `sessions/`,
`ux/rounds/trend.md`, `ux/baseline.json`, `ux/adapter.json`, `ux/known-failing.json`, `ux/findings/UXF-001.md` and
`UXF-002.md`, `ux/README.md`, and the tool source: `scripts/ux.sh`, `website/ux/tools/ux.ts`,
`website/ux/lib/{bot,checks,adapter,ratchet}.ts`, `website/ux/specs/{screen-only,layout}.spec.ts`,
`website/ux/playwright.config.ts`. Not present, so not read: operator notes, a round README, a last round
(R-01 is the first), questionnaire results (no person in round 0). Nothing was run except a read-only Node script
over the JSONL files. It lives in the session scratch directory and is not part of the repository.

## 1. Are the numbers right and meaningful?

Right. The script rebuilt each session's metrics from its events:

- actions = `act` + `steer`;
- looks = `look` + `scroll` + `steer`, counting one unlogged failed look before each steer;
- tta = 1 + scrolls + the steers since the last look;
- glances from `look`, reading from `moment`, keys from the `keyboard` line.

Results:

- All 96 sessions × 9 keys match `round.json` and each session's own `metrics` line: 0 differences.
- The trend row matches: actions 76, looks 134, steers 0, tta max 3, glance med 48, glance p95 3, read max 321,
  read med 5528, keys 2940, shift sum 0.0004.
- The five worst moments recompute in the same order with the same glance, scrolls, steers and words.
- The always-visible gate's 30 failures equal the sum of `always_visible.count` over the 10 gating page records:
  4 + 4 + 4 + 2 + 2 + 4 + 4 + 2 + 2 + 2.
- Overflow, truncation, reduced-motion and `external_requests` are 0 on all 350 page records.
- Every measured-only scenario completed, on screen and by keyboard.
- `layout_shift.per_minute` cannot be recomputed: the sessions record no shift value (T3). It is taken from the
  `metrics` line, which agrees with `round.json`.

Meaningful, with these limits:

- **Theme doubles every row without new information.** All 48 light/dark pairs of task scenarios are identical in
  every key. The bot's geometry does not depend on colour. The trend's summed keys (actions 76, looks 134, read med
  5528, keys 2940) count each scenario twice. Theme matters only for axe and always-visible, which are page checks.
- **Trend `glance med` 48 is a sum of 32 medians on a 1–3 scale.** It moves only when a median crosses 1.5 or 2. Read
  it as a count, not as a cost.
- **`layout_shift.per_minute` cannot fail at this size.** studio-simulation measures 0.0001 (0.0003 at 390x844)
  against a baseline of 0 with tolerance 0.01, so the tolerance is 100× the observed value. The baseline was written
  from a different run than this round: it is unchanged since `3fabf3b` and has 0 for all four gating
  studio-simulation scenarios. So the value varies between runs, and the ratchet passes only because of the
  tolerance.
- **The worst-2 moment (studio-simulation@1366x768, "after Finish run", 1 scroll) comes from the truth's definition.**
  The screen already shows the answer: "Run complete. 71 completed, 97 pending." (`shots/worst-2-…-4.jpg`). The
  truth is the exact text `Completed` in a table further down (`adapter.json` task `studio-simulation`), and only
  that costs the scroll. The same applies to the truth scroll at every viewport: tta 2 on the last look in all 12
  studio-simulation sessions.
- **The glance level of a table-of-contents link depends on the viewport.** At 390x844 and 768x1024 the "On this
  page" table of contents sits inside `<article>`, so its links count as glance 1. At desktop sizes they count as
  glance 2 (T1). Narrow and wide glance values are not comparable for install-linux-musl, render-design,
  delegation-block and broken-design.
- **`reading_load` counts too many words in a paragraph cut by the viewport edge.** It counts the whole text node
  when any one of its lines is in view (T4). Values near the fold run high. The max and median still rank pages
  consistently within this round.
- **The report header is wrong about uncommitted site changes.** It says "commit `3fabf3b0bad2` with uncommitted site
  changes". Between `3fabf3b` and the round commit `df266ee`, the only change under the paths the dirty check reads
  is `website/ux/tools/ux.ts`: three lines of report wording. The measured site is the one at `3fabf3b` (T5).
- **The round's "ratchet pass" is a weaker check than the gate's.** `ux.ts round` compares without the reference
  baseline, so a baseline made worse at the merge base would not show here (T6). Nothing is affected this round:
  `baseline.json` is unchanged since `3fabf3b`.

## 2. Findings the report misses

1. **The round's worst steps-to-act are not in "Worst moments".** install-linux-musl and render-design at 390x844 have
   tta 4: three window scrolls on the home page to reach the in-content "Getting started" link
   (`sessions/install-linux-musl_390x844_light.jsonl` t=1109–1210). The bot never opens the navigation menu, where
   the link sits one steer away. The section ranks only gating viewports in light theme, so it lists tta 3 at most.
2. **The "Handling time (minutes)" label wraps at 1366x768 and 1280x720.** Its input then sits about 24 px below the
   other three inputs of the row. This happens in both the simulation form and the experiment form of `/orgspec/docs/organizations/studio`
   (`shots/worst-2-studio-simulation_1366x768_light-4.jpg`, `shots/worst-4-studio-experiment-wait_1366x768_light-3.jpg`).
   No gate catches it.
3. **Decision latency is shown in seconds at a scale of days.** The simulation shows "Median 680,520 s"
   (`worst-2`). The experiment chart's axis reads "1.9M" under "Daily median decision latency (s)" (`worst-4`).
4. **The page title does not match its link name.** The page that the navbar, sidebar and breadcrumb all call
   "Example designs" has the H1 "Invented designs" (`shots/worst-3-studio-simulation_1280x720_light-1.jpg`). Three
   tasks (studio-simulation, studio-experiment-wait, broken-design) land on it.
5. **Keyboard cost at desktop sizes is 3–10× the narrow cost.** keyboard.actions:

   | task | desktop | 768x1024 / 390x844 |
   |---|---|---|
   | broken-design | 145 | 14 |
   | delegation-block | 149 | 51 |
   | studio-simulation | 131 | 41–42 |

   The sidebar and the article come before the right-hand table of contents in tab order. The pass does not use
   Docusaurus' "Skip to main content" link, and it records no per-control count (T8). The report shows these
   numbers but does not flag them.
6. **UXF-001's page list is incomplete for 1440x900.** At 1440x900 the sidebar fault hits 14 pages: the 10 that
   UXF-001 names plus `/orgspec/docs/blocks/4-authority`, `9-coordination`, `10-control` and `11-composition`
   (report § Pages). The record states the count, 28, but names only the 10 gating pages.
7. **UXF-002's failure count is half the round's.** UXF-002 says "140 failures at each of the two viewports". The
   round's page records add up to 280 per viewport: 70 pages × 2 themes × top and mid, `always_visible.count` 4 on
   every `@390x844` and `@768x1024` record. Its `evidence_recording` (`kpi-catalogue_390x844_light.jsonl @ moment 1`)
   holds no visibility data (T2).

## 3. Tool defects T1..Tn

- **T1: glance level by DOM region, not visual region.** `website/ux/lib/bot.ts` `geometry()` (`el.closest(primarySel)`,
  line 85) with `adapter.json` `regions.primary` = `article, …`. The mobile table of contents
  (`theme-doc-toc-mobile`) is inside `<article>`: in `website/build/docs/getting-started/index.html` the article spans
  offsets 18422–61561 and the table of contents starts at 19054. Input:
  `sessions/install-linux-musl_390x844_light.jsonl` t=2427, "Linux" scores glance 1 after the steer "On this page".
  At 1366x768 the same link scores glance 2. This contradicts `ux/README.md` ("elsewhere (navbar, sidebar, table of
  contents) glance 2").
- **T2: measured-only gate failures are dropped.** In `website/ux/lib/adapter.ts` `writeResult`, `unknown` is `[]` for
  non-gating records. `website/ux/tools/ux.ts` `round()` (lines 266–270) copies only metrics and completion into
  `measured_only`. `Result.info.measured_failures` is declared and never written. So always-visible failures seen
  during measured-only task sessions (the bot's `pass.visibility`) appear nowhere in the round. Input: every
  390x844 and 768x1024 task session, where the theme toggle is missing per UXF-002.
- **T3: layout shift cannot be recomputed and its tolerance is too loose.** `website/ux/specs/screen-only.spec.ts`
  line 41 writes only the rate rounded to 4 decimals. The raw `pass.shift` goes to the results info, which
  `round.json` does not keep, and no session event carries a shift. `website/ux/lib/ratchet.ts` `TOLERANCES.layout_shift`
  is 0.01, 100× the largest value measured (0.0001 gating, 0.0003 at 390x844).
- **T4: `reading_load` counts too many words near the viewport edge.** `website/ux/lib/bot.ts` `readingLoad()`
  (lines 141–145) adds every word of a text node when any one of its line boxes intersects the viewport. It also
  counts text under the fixed navbar and text clipped by an overflow ancestor. Input: `worst-2`, where the
  paragraph cut at the bottom edge counts in full.
- **T5: the dirty flag counts the UX tooling as site changes.** `website/ux/tools/ux.ts` line 245 runs
  `git status --porcelain -- website …`, which includes `website/ux/`. Input: `git diff 3fabf3b df266ee -- website docs design types kpis organizations` shows only `website/ux/tools/ux.ts`, yet the report says
  "uncommitted site changes".
- **T6: the round's ratchet skips the reference baseline.** `website/ux/tools/ux.ts` line 261 calls
  `compare(baseline, measured(rs))` without its third argument, `referenceBaseline()`. The report's ratchet row is
  not the gate's ratchet described in `ux/README.md` § Metrics.
- **T7: worst moments come only from gating viewports in light theme.** `website/ux/tools/ux.ts` lines 275–284. Input:
  the tta 4 moments of install-linux-musl and render-design at 390x844 (§ 2.1) are left out. This is a design choice,
  but the section's title promises the round's worst moments.
- **T8: the keyboard pass records only a total.** `website/ux/lib/bot.ts` `keyboardPass()` returns `keys` for the
  whole pass, and the session's `keyboard` line has no per-control Tab count. Input: broken-design@1366x768, 145
  keys, with no way to tell which control costs them.
- **T9: the round's raw results are not kept.** `scripts/ux.sh` `run_gates` deletes `website/ux/.out` on every run.
  The round copies sessions, worst shots and sheets but not `results/*.json` or the per-moment shots. Input:
  `website/ux/.out/` was rewritten at 23:24, after the round at 23:22, and now holds 102 gate-mode results instead of
  the round's 446.
- **T10: the contact sheets cannot be read.** `website/ux/tools/ux.ts` line 302 scales each frame to a quarter of the
  viewport width (342 px at 1366). Input: `shots/sheet-studio-simulation.jpg`, where no label, number or status line
  in a frame can be read.
- **T11: the studio-simulation truth adds a scroll a reader does not need.** In `ux/adapter.json`, task
  `studio-simulation` has truth `text: "Completed", exact: true`. The status line shows the completed count first.
  Input: `sessions/studio-simulation_1366x768_light.jsonl` t=5609–5641 with `worst-2`. This raises tta and
  `reading_load` for every studio-simulation scenario by one scroll and one moment.

## 4. Caveats to send with the round

- The light and dark rows are duplicates. Trend sums count each scenario twice.
- The header's "uncommitted site changes" is wrong: the site is `3fabf3b` as committed (T5).
- `layout_shift` varies between runs: 0 in the baseline, 0.0001 in this round. With tolerance 0.01 it cannot fail at
  this size (T3).
- Narrow and wide glance values are not comparable for links in the table of contents (T1).
- Worst moments and contact sheets cover gating viewports only. The worst tta (4) is at 390x844 (§ 2.1).
- Measured-only always-visible failures during tasks are not recorded (T2). UXF-002's "140" is 280 by the round's
  page records.
- No survey, no operator notes, no round README, no last round, and no L4/L5 levels this round.

## 5. Decision

No decision this round: the round dir holds no A and B measurements.

Decision: no view, R-01 measured one version only and the round dir holds no A/B measurements.
