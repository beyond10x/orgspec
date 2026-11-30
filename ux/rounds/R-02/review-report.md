# R-02 report review

Verdict: fit to send. Every headline number recomputes exactly from the raw sessions and the raw results. Default
action: send the round with the caveats of § 4. Take T1 (the round ratchet's reference check was empty) and the items
of § 2 into `triage.md`.

Inputs read:

- the round: `report.md`, `round.json`, `shots/` (5 worst moments, 8 contact sheets), all 96 files of `sessions/` and
  all 446 files of `results/`;
- `website/ux/.out/report.json`, the Playwright report of the same run, still on disk;
- R-01's `report.md`, `round.json`, `review-report.md` and `triage.md`;
- `ux/rounds/trend.md`, `ux/baseline.json` and its versions at `df266ee`, `3f99a86` and `7935c6e`;
- `ux/adapter.json`, `ux/known-failing.json`, `ux/README.md`, and `ux/findings/UXF-001` to `UXF-008`, as they were
  before this review;
- the built page `website/build/docs/organizations/studio/index.html`;
- the tool source: `scripts/ux.sh`, `website/ux/tools/ux.ts`, `website/ux/lib/{bot,round,ratchet,adapter}.ts`,
  `website/ux/specs/{screen-only,layout,round}.spec.ts` and `website/ux/playwright.config.ts`.

Not present, so not read: operator notes, a round README, and questionnaire results (no person in this round). The
only thing run was a read-only Node script over the JSONL and JSON files. It lives in the session scratch directory
and is not part of the repository.

## 1. Are the numbers right and meaningful?

### Right

The script rebuilt each session's metrics from its events, with the same rules as R-01's review:

- actions = `act` + `steer`;
- looks = `look` + `scroll` + `steer`;
- tta = 1 + scrolls + the steers since the last look;
- glances from `look`, reading from `moment`, keys from the `keyboard` line;
- `layout_shift.per_minute` from the raw sum in `results/task-*.json` `info.shift`, which is now kept. R-01's T3
  "cannot be recomputed" no longer holds.

Results:

- All 96 sessions × 10 keys match `round.json`, each session's own `metrics` line and each result record: 0
  differences. Every session completed, on screen and by keyboard.
- The trend row matches: actions 76, looks 126, steers 0, tta max 2, glance med 38, glance p95 3, shift 0.0004, read
  max 321, read med 5476, keys 2892.
- The movements against R-01 add up exactly:
  - looks −8: delegation-block 6 → 4 in 4 scenarios;
  - glance med −10: delegation-block 1.5 → 1 (×4), install-linux-musl and render-design 2 → 1 (×4 each);
  - read med −52: delegation-block −20, studio-simulation −32;
  - keys −48: delegation-block 149 → 137 (×4).
- The five worst moments recompute in the same order, with the same glance, scrolls and words.
- Gates:
  - 0 failures, 0 known and 0 unknown over the 70 gating page records and the 32 gating task records.
  - `known-failing.json` is empty, so no failure passes as known.
  - Overflow, truncation, reduced-motion and axe are 0 on all 350 page records.
  - `external_requests` is 0 on all 446 records.
- Measured-only always-visible failures, 296 at 768x1024 and 296 at 390x844. Each splits into:
  - 140 `theme-toggle@top: missing` and 140 `theme-toggle@mid: missing` on the page records (70 pages × 2 themes);
  - 16 `theme-toggle@task: missing` on the task records (8 tasks × 2 themes).

  It is 0 at 1440x900 and at 1024x768. In R-01, UXF-001 caused 28 failures at 1440x900 and 8 at 1024x768.
- My own ratchet:
  - Against `ux/baseline.json`, 4 values differ: `layout_shift.per_minute` of the four gating studio-simulation
    scenarios, 0.0001 measured against 0 in the baseline, within the 0.01 tolerance. No improvement is left untaken,
    no value is missing, and no decision id is set.
  - Against the baseline of R-01's commit (`df266ee`): 36 values lowered, 494 the same, 0 raised, 0 added, 0 removed.
- The run behind the round: 478 tests, all passed, 0 flaky, 0 retries, 307.6 s in round mode. The slowest test took
  14.2 s (`L2 /orgspec/docs/kpis-catalogue`), within the 60 s bound.
- The site measured is the one at `7935c6e`. `website/build/index.html` was built at 00:31:26, and no source file
  that `build_if_stale` reads is newer. `dirty: false` is correct.

### Meaningful, with these limits

- **The round ratchet's reference check compared the baseline with itself (T1).** The merge base with `origin/main`
  (`ea17636`) has no `ux/baseline.json`, so `referenceBaseline()` fell back to `HEAD~1` (`3f99a86`). Its baseline is
  byte-identical to the one at `7935c6e`. The commit message "the round ratchet, now against the reference baseline,
  passes" is literally true, but that check could not fail. My comparison with R-01's baseline (above) shows that
  nothing was hidden: no value was raised.
- **Theme still doubles every row without new information.** All 48 light/dark pairs are identical in every key, and
  so is the raw layout shift, to 17 digits. Trend sums count each scenario twice; in light alone they are actions
  38, looks 63, glance med 19, read med 2738 and keys 1446.
- **The worst moment comes from the task's truth, not from the site (UXF-008, open).** Worst moment 1
  (studio-simulation@1366x768, "after Finish run", 1 scroll, 265 words) has the answer in view: "Run complete. 71
  completed, 97 pending." (`shots/worst-1-studio-simulation_1366x768_light-4.jpg`). The scroll is to the exact text
  `Completed` in the table below. Every studio-simulation scenario carries this scroll and the extra moment.
- **Two tasks of the same kind use different routes, so their `time_to_act_steps` are not comparable.**
  - delegation-block's route goes through the table-of-contents link `Errors` (glance 2, no scroll).
  - agent-rule-irreversible's route has no `Rules` step, so the bot scrolls the window to the rule (worst moment 5,
    glance 3, 1 scroll), while `Rules` is in view in the table of contents
    (`shots/worst-5-agent-rule-irreversible_1366x768_light-2.jpg`).

  The anchor's tta 2 is a choice made in the route.
- **`layout_shift` is not a run-to-run variation (T3).** R-01's review read 0.0001 against a baseline of 0 as
  variation between runs. In this round, the raw shift of each studio-simulation viewport is identical in both themes
  to 17 digits (for example 3.4069890536897265e-5 at 1366x768), which points to a deterministic value. The likely
  cause is the difference between round mode and gate mode (inferred, not run): only round mode waits 750 ms and
  takes a screenshot at every moment (`bot.ts` lines 197–202), so it sees late shifts that the gate run behind the
  baseline does not. The 0.01 tolerance is still 100× the largest value (0.0003 at 390x844).
- **The round cannot attribute the studio page's `reading_load` drop to one change.** UXF-003 and UXF-006 both
  changed `/orgspec/docs/organizations/studio`. studio-simulation `reading_load.median` went 204.5 → 189.5 at
  1280x720 and 248 → 247 at 1366x768. UXF-006 claims the drop from the build session's measurement per commit, not
  from the round.
- **The glance scale is unchanged**: `glance med` in the trend is a sum of 32 medians on a 1–3 scale, and the glance
  of a link in the table of contents depends on the viewport (R-01 T1, unfixed).

## 2. Findings the report misses

1. **The studio page's table of contents leaves out its two interactive sections.** On
   `/orgspec/docs/organizations/studio` the "On this page" list holds only `Parts` and `Links`
   (`shots/worst-1-…`, `shots/worst-3-…`).
   - The H2s `Decision simulation` and `Design experiment` are missing from it. In the built HTML their ids are
     React-generated (`_R_q7dalbah_`, `_R_1a7dalbah_`). The experiment's section has the stable anchor
     `#design-experiment`, which the examples page links to; the simulation has none.
   - A reader cannot jump to the simulator from the outline. studio-simulation scrolls once to `Run simulation` at
     every gating viewport (worst moment 4).
   - Affects all 24 sessions of studio-simulation and studio-experiment-wait.
2. **UXF-007 (open) still shows.** `Handling time (minutes)` wraps, and its input sits about 24 px below the other
   three, in both the simulation form and the experiment form at 1366x768 (`worst-1`, `worst-3`). The report does
   not mention open findings that are visible in its shots.
3. **The anchor task agent-rule-irreversible scrolls past an outline link in view.** See § 1. A reader told "find
   the rule" would click `Rules`. The route, or the bot's use of the table of contents, decides whether this scroll
   is counted.
4. **`KPIs` in the navbar opens a page headed `KPI catalogue`.** It is the same kind of two names as UXF-004, which
   names it under "Not covered", but there is no finding record for it. It affects all 24 kpi-catalogue sessions.
5. **UXF-002's count is still wrong.** The record says "140 failures at each of the two viewports". The round has
   296 at each: 280 page checks and 16 task moments. R-01's review flagged the half count; the record was not
   corrected.
6. **R-01's change set moved every target it named.** The report shows the movements but does not tie them to the
   changes:

   | change | target | movement |
   |---|---|---|
   | UXF-004 | install-linux-musl@390x844 tta | 4 → 2 |
   | UXF-004 | install-linux-musl@390x844 looks | 7 → 4 |
   | UXF-004 | glance med of install-linux-musl and render-design at the gating viewports | 2 → 1 |
   | UXF-005 | delegation-block looks | 6 → 4 |
   | UXF-005 | delegation-block tta | 3 → 1 |
   | UXF-005 | delegation-block actions | 3, unchanged |
   | UXF-003 | studio-simulation `reading_load` | not worse |
   | UXF-001 | `always_visible.count` | 30 → 0; known-failing entries gone |
   | UXF-006 | its regression asset only | no metric target |

   No gating key got worse.

## 3. Tool defects T1..Tn

- **T1: the round's reference baseline is empty on a branch whose merge base has no baseline.** `website/ux/tools/ux.ts`
  `referenceBaseline()` (lines 124–137) takes the merge base with `origin/main`, else `HEAD~1`. Input: this round. The
  merge base `ea17636` has no `ux/baseline.json`, and the baseline at `HEAD~1` = `3f99a86` equals the one at `7935c6e`,
  so `roundRatchet` (`lib/round.ts` line 21) could not report a raised value. A round should compare with the
  baseline at the last round's commit (R-01: `3fabf3b`, from its `round.json`). The gate has the same weakness on
  this branch: it checks only the last commit.
- **T2: the Pages section is filled by one open finding.** `ux.ts` lines 353–360 list every record with a count
  above 0. Input: `report.md` § Pages, 140 rows, all `always_visible.count 4`, all UXF-002. Any other page count would
  be lost among them. Group the rows by gate and detail, or leave out failures tied to a named open finding.
- **T3: round mode and gate mode measure `layout_shift` differently, and the tolerance is still 0.01.**
  `website/ux/lib/bot.ts` `moment()` lines 197–202 wait 750 ms and take a screenshot only in round mode, so the
  round's shift (0.0001) and the baseline's value from a gate run (0) are taken over different spans. This is
  inferred: no gate run was made for this review. Input: `results/task-studio-simulation_*` `info.shift`, identical
  in both themes per viewport. `website/ux/lib/ratchet.ts` `TOLERANCES.layout_shift` is 0.01. Partly fixed since
  R-01: the raw shift is now kept in `results/`.
- **T4: worst moments still cover only gating viewports in light theme (R-01 T7), and they include the truth
  artefact.** `ux.ts` lines 273–282. Input:
  - 3 of 5 worst moments are studio-simulation;
  - worst moment 1 is the UXF-008 scroll;
  - the narrow viewports are excluded. Their worst this round is tta 2 too (for example
    `delegation-block@390x844`), so nothing larger is hidden.
- **T5: the contact sheets cannot be read, and their captions mislead (R-01 T10).** `ux.ts` line 300 scales each frame
  to 342 px. Input: `shots/sheet-studio-simulation.jpg`, where no label or number in a frame is legible. The caption's
  "glance" is the glance of the next control, patched in by `bot.ts` `patchLastMoment` (lines 338–341), not of the
  view shown, so the last frame reads "truth in view · glance 0".
- **T6: the round date is in UTC and does not say so.** `ux.ts` line 247 (`toISOString`). Input: the run started
  2026-11-29T23:39Z (`report.json` `startTime`), which is 2026-11-30 00:39 CET; the round commit is dated
  2026-11-30 00:44 +0100. `report.md` and `trend.md` say 2026-11-29.
- **T7: the report leaves out the run's duration and its slowest tests.** `ux.ts` `round()` does not read
  `report.json`. Input: 307.6 s and a slowest test of 14.2 s, both only in `website/ux/.out/report.json`, which the
  next run deletes.
- Carried from R-01, not fixed:
  - T1: glance level by DOM region (`bot.ts` line 85);
  - T4: `reading_load` counts the whole text node (`bot.ts` lines 141–145);
  - T5: the dirty flag includes `website/ux/` (`ux.ts` line 246). It is correct this round only because the tree
    was clean.
  - T8: the keyboard pass records only a total;
  - T11: the studio-simulation truth, now UXF-008, open.

  R-01's T2, T6 and T9 are fixed and their round break-tests exist (`website/ux/specs/round.spec.ts`). T6's fix runs,
  but T1 above makes it empty on this branch.

## 4. Caveats to send with the round

- The light and dark rows are duplicates. Trend sums count each scenario twice.
- The round ratchet's reference check could not fail on this branch (T1). Checked by hand against R-01's baseline:
  0 values raised.
- Worst moment 1 is the open UXF-008: a scroll the task's truth adds, not one the site needs.
- agent-rule-irreversible's tta 2 depends on its route leaving out the outline link `Rules`. It cannot be compared
  with delegation-block, whose route uses `Errors`.
- `layout_shift` of 0.0001 against a baseline of 0 is probably a difference between round mode and gate mode (T3).
  With tolerance 0.01 it cannot fail.
- The round cannot separate the effects of UXF-003 and UXF-006 on the studio page.
- The measured-only 296 + 296 always-visible failures are the open UXF-002 alone (a design decision on whether the
  theme toggle belongs in the narrow menu). UXF-002's own count (140) is wrong.
- The date is UTC; the round ran on 2026-11-30 CET (T6).
- No survey, no operator notes, no round README, and no L4/L5 levels this round.

## 5. Decision

No decision this round:
- R-01's triage opened none;
- no `decision.md` exists;
- the round measured one version, `7935c6e`, with no flag or branch for a B.

Decision: no view, R-02 measured one version only and the round dir holds no A/B measurements.
