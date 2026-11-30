# R-03 report review

Verdict: fit to send. Every headline number recomputes exactly from the raw sessions and the raw results. Two
exceptions: the trend's `shift/min` sum, which adds rounded values, and the count of result files "one per test".
Default action: send the round with the caveats of § 4. Take UXF-017, UXF-018 and T1 to T6 below into `triage.md`.

Inputs read:

- the round: `report.md`, `round.json`, `shots/` (5 worst moments, 8 contact sheets), all 96 files of `sessions/` and
  all 446 files of `results/`;
- `website/ux/.out/report.json` and `website/ux/.out/moments/`, the same run (results and sessions byte-equal by name);
- R-02's `report.md`, `review-report.md` and `triage.md`, its 96 sessions and 446 results;
- `ux/rounds/trend.md`, `ux/baseline.json` and its versions at `6c01253`, `3fabf3b` (R-01) and `7935c6e` (R-02);
- `ux/adapter.json`, `ux/findings/UXF-007` to `UXF-012`;
- the commits `c465ecf`, `4fd344b`, `815453d`, `fdc0b7a`, `2d334f2`, `51e4cae`, `7fc1ca4`, `d444121`, `5077153`;
- the tool source: `scripts/ux.sh`, `website/ux/tools/ux.ts`, `website/ux/lib/{bot,round,ratchet,reference,adapter}.ts`,
  `website/ux/specs/screen-only.spec.ts`, `website/ux/playwright.config.ts`.

Not present, so not read: operator notes, a round README, questionnaire results (no person in this round).

Run, all local:

- Node scripts over the JSONL and JSON files, kept in the session scratch directory, not in the repository.
- `orgspec-docs --check`, through the build pool: "67 generated files match". The hand-written generated pages of
  `51e4cae` and `7fc1ca4` equal the generator's output, so the caveat in those commits is closed.
- One probe through `slot --here`, output in the scratch directory: `L3 studio-simulation` at both gating viewports,
  once in gate mode and once in round mode. 2 tests each, 8.1 s and 19.2 s.

## 1. Are the numbers right and meaningful?

### Right

The rules are the same as in R-02's review:

- actions = `act` + `steer`;
- looks = `look` + `scroll` + `steer`;
- tta = 1 + scrolls + steers since the last look;
- `layout_shift.per_minute` = `info.shift` ÷ ((2 × actions + looks) ÷ 60), rounded to 4 places.

Results:

- **Metrics.** All 96 sessions × 10 keys match `round.json`, each session's `metrics` line and each result record, with
  0 differences. All 96 sessions completed, on screen and by keyboard. The keyboard pass ran in both themes in all 96
  (`measured: "pass"`), so the light/dark split of `815453d` does not reach a round.
- **Trend row**:
  - matches: actions 76, looks 122, steers 0, tta max 2, glance med 34, glance p95 3, read max 321, read med 5280,
    keys 2892;
  - differs: `shift/min`, see the list below.
- **Theme pairs.** All 48 light/dark pairs are identical in every key and in the raw shift. Light alone: actions 38,
  looks 61, glance med 17, read med 2640, keys 1446.
- **Worst moments.** The five recompute in the same order, with the same glance, scrolls and words.
- **Gates**:
  - 0 failures, 0 known and 0 unknown over the 70 gating page records and the 32 gating task records;
  - `external_requests` is 0 on all 446 records;
  - the measured-only failures are 296 at 768x1024 and 296 at 390x844, each 140 `theme-toggle@top`, 140
    `theme-toggle@mid` and 16 `theme-toggle@task`, all of them UXF-002. This is the same as R-02.
- **Ratchet:**
  - The measured values differ from `ux/baseline.json` in 4 keys: `layout_shift.per_minute` of studio-simulation,
    0.0002 at 1280x720 and 0.0001 at 1366x768 against 0, inside the 0.01 tolerance.
  - The baseline against R-02's (`7935c6e`): 20 lowered, 510 the same, 0 raised. Against `6c01253`, the reference the
    tool used: 54 lowered, 0 raised.
- **The run**: 445 tests passed, 0 flaky, 0 retries, 229.7 s with 6 workers. The slowest test was 17.3 s
  (`L3 studio-experiment-wait@1280x720`), 0 over 60 s, 57 over 5 s; tests summed to 1301 s. The site's build
  (01:49:59) is newer than every source that `build_if_stale` reads. `dirty: false` is correct.

Numbers that differ:

| number | report | recomputed | by |
|---|---|---|---|
| trend `shift/min`, R-03 | 0.0006 | 0.000593 (sum of unrounded per-scenario rates) | −0.000007 |
| trend `shift/min`, R-02 | 0.0004 | 0.000555 | +0.000155 |
| trend `shift/min` R-02 → R-03 | +50 % | +6.9 % | the reported rise is mostly rounding |
| "results/ (446 files, one per test)" | 446 tests | 446 records from 398 tests (48 task tests × 2 themes + 350 layout tests); 47 other tests write none | − |

### Meaningful, with these limits

- **The `layout_shift.per_minute` rise on studio-simulation@1280x720 (0.0001 → 0.0002) is not a change of the site.**
  - The raw shift is 3.764173719618056e-5 in R-02 and in R-03, equal to 17 digits.
  - Only the denominator moved. UXF-012 cut looks 8 → 7, so the counted "minutes" (2 × 4 + looks) ÷ 60 went
    0.267 → 0.250 and the rate 1.412e-4 → 1.506e-4. That crosses the rounding step at 1.5e-4.
  - At 1366x768 the rate went 1.363e-4 → 1.460e-4, which stays 0.0001 after rounding.
  - So an improvement in looks raises this key (T2), and the trend sum adds rounded values (T3).
- **The shift comes from round mode alone (R-02 T3, now measured, no longer inferred).** The same commit and scenarios
  give shift 0 in gate mode, in all 4 records. Round mode gives exactly the round's value, 3.764e-5 and 3.407e-5. The
  baseline's 0 comes from gate runs. So the round's shift and the baseline's are taken over different spans, and the
  0.01 tolerance is 50× the largest round value (0.0002, gating; 0.0003 at 390x844).
- **The kpi-catalogue task changed its truth inside a site change.** `51e4cae` moved the adapter's truth from heading
  `KPI catalogue` to `KPIs`, and the goal still reads "Find the KPI catalogue." The rows still compare: the last look is
  glance 1 in both rounds. But UXF-008 holds that a truth change lands on its own.
- **The `reading_load` gains of UXF-011 and UXF-012 do not mean less to read:**
  - **UXF-011.** studio-experiment-wait@1280x720 `reading_load.median` 155 → 141 comes from one frame. The
    `truth in view` moment, which exists only because the truth needs a scroll, went 164 → 141 words because 14 px text
    fits fewer words in the view. The other four moments are equal.
  - **UXF-012.** studio-simulation@1366x768 265 → 247 and 247 → 165 come from the anchor jump past the design card
    (UXF-018). At 768x1024 the same jump raised the median 129.5 → 154.5, because more results are in view after the
    run (moment 3: 100 → 153 words).
  - **The other direction.** With tolerance 0, the same key refused the four outline words of UXF-010 (`fdc0b7a`). See
    T5.
- **The R-02 change set against its targets.** The report does not tie the changes to their targets:

  | change | target (R-02 triage) | moved |
  |---|---|---|
  | UXF-010 outline entries | studio tasks looks, glance | not built, left out (`fdc0b7a`); the outline still reads `Parts`, `Links` (`worst-2`); UXF-010 stays open |
  | UXF-007 inputs level | reading_load, glance not worse | no key moved, as the target asks; the round cannot see the fix, only its asset can. The worst-2 shot shows the inputs level, the label wraps upward |
  | UXF-009 one name `KPIs` | kpi-catalogue looks | gating: looks 2, unchanged; read max −2, read med −1 or −1.5 per viewport. Measured-only: worse at 390x844 and 768x1024 (UXF-017) |
  | UXF-012 simulator in view | studio-simulation tta max, glance p95 | neither moved (2 and 3, the UXF-008 scroll); looks −1 per scenario, glance med 3 → 1 at 1280x720 |
  | UXF-011 14 px results | font-size asset | its asset; read med 155 → 141 at 1280x720 (see above) |

  No gating key got worse except the rounding artefact in `shift/min`.
- **Theme still doubles every row**, as in R-02: the trend sums count each scenario twice.
- **The glance scale is unchanged** (R-01 T1). `glance med` in the trend is a sum of 32 medians on a 1–3 scale.

## 2. Findings the report misses

1. **A measured-only regression: kpi-catalogue below 997 px (filed as UXF-017).**
   - What moved, in both themes:
     - 390x844: tta 2 → 4, looks 3 → 5, glance med 1.5 → 2, p95 2 → 3;
     - 768x1024: glance med 1.5 → 2, p95 2 → 3.
   - Why: the renamed home card `KPIs` now matches the route, so the bot scrolls three screens down the home page
     instead of opening the menu.
   - kpi-catalogue@390x844 start (tta 4, 3 scrolls) is the worst moment of the round at any viewport.
   - The report shows none of it: the measured-only table has no last-round values (T4), and the worst moments cover the
     gating viewports only (R-02 T4).
2. **The examples now open every design that has a decision route at its simulator (filed as UXF-018).**
   - After `studio` the first view holds no page heading: only the end of the design card, then `Decision simulation`
     (`shots/review-studio-simulation_1366x768_light-2.jpg`, frame 2 of `sheet-studio-simulation.jpg`).
   - No task opens an example to read the design, so the ratchet saw only the gain.
3. **UXF-010's sections are still missing from the outline**, which reads `Parts`, `Links` in every studio frame
   (`worst-2`, `review-studio-simulation_1366x768_light-2.jpg`). The report does not say that change 1 of the R-02
   change set was left out.
4. **Three of the five worst moments are scrolls to a truth, not to a control**:
   - worst 2, the UXF-008 scroll;
   - worst 3, the scroll to the `(baseline)` row after `Run experiment`;
   - worst 4, agent-rule-irreversible scrolling past the outline (R-02 § 2.3, open).

   Only worst 1, the scroll to `studio` on the examples index at 1280x720, is a control the reader needs. It was there
   in R-02 too.
5. **The R-03 commit message and `report.md` call the shift rise a movement** ("shift/min 0.0004 -> 0.0006"). It is the
   rounding artefact of § 1.

## 3. Tool defects T1..Tn

R-02's list, against `c465ecf`, `4fd344b` and `815453d`:

- **R-02 T1 (empty reference baseline): partly fixed by `c465ecf`.**
  - What works: the reference is now the branch's first baseline (`6c01253`). It is 54 values away from the current
    one, so the check can fail. It has a test (`specs/ratchet.spec.ts`).
  - What remains:
    - a round still does not compare with the last round's commit, so a key raised since R-02 but still below its
      `6c01253` value would pass;
    - the round does not record which reference it used (T6).
- **R-02 T2 to T7 remain:**
  - T2: the Pages section is 140 rows of UXF-002 (`ux.ts` 331–339).
  - T3: round and gate mode measure the shift differently; now measured, see § 1.
  - T4: the worst moments cover gating viewports and light only (`ux.ts` 252–261). This round they hide the worst
    moment, kpi-catalogue@390x844 with tta 4.
  - T5: the contact sheets cannot be read, and their captions carry the next look's glance (`ux.ts` 275–279).
  - T6: the date is UTC (`ux.ts` 226). It is harmless this round only because the run started at 00:52Z.
  - T7: the report leaves out the run's duration and slowest tests: 229.7 s, 17.3 s, only in `.out/report.json`.
- **`4fd344b` and `815453d` fix none of T1–T7.** They are the gate-budget item of the R-02 triage. What `815453d`
  changes in measurement: one page per viewport for both themes, and in gate mode the dark keyboard pass copies the
  light one ("tab order and counts equal to the first theme", seen in the probe). A round still measures both themes:
  96 of 96 keyboard passes ran, and the raw shift equals R-02's to 17 digits.
- **Carried from R-01, unchanged:** T1 glance by DOM region (`bot.ts` 221), T4 `reading_load` counts whole text nodes
  (`bot.ts` 141–147), T5 the dirty flag includes `website/ux/` (`ux.ts` 225), T8 the keyboard pass records only a
  total, and T11 the studio-simulation truth (UXF-008, open).

New in R-03:

- **T1: `layout_shift.per_minute` is only measured in round mode, and its baseline only in gate mode.**
  - Where: `website/ux/lib/bot.ts` `moment()` 199–204 waits 750 ms and takes a screenshot only when `shotsDir` is set
    (round mode).
  - Input: the probe at `d444121`, studio-simulation at both gating viewports. Gate mode gives `info.shift` 0 in all 4
    records; round mode gives 3.764173719618056e-5 (1280x720) and 3.4069890536897265e-5 (1366x768), the round's
    values exactly.
  - Effect: the ratchet compares a round value with a gate baseline that cannot see the same shifts.
- **T2: the shift rate's "minutes" are counted from the bot's own steps, so fewer looks raise the rate.**
  - Where: `website/ux/specs/screen-only.spec.ts` 25 (`(2 * pass.actions + pass.looks) / 60`) and 33.
  - Input: studio-simulation@1280x720, the same raw shift in R-02 and R-03; looks 8 → 7 turned the rate 0.0001 into
    0.0002.
- **T3: the trend sums values already rounded to 4 places.**
  - Where: `screen-only.spec.ts` 14 and 33 (`round4`), summed by `tools/ux.ts` `agg` 354–357.
  - Input: R-02 0.0004 against 0.000555 unrounded; R-03 0.0006 against 0.000593.
- **T4: the measured-only table never compares with the last round.**
  - Where: `tools/ux.ts` 318–322 prints `fmt(m[k])` without `cell(...)`; `round.json` `measured_only` is not read back.
  - Input: kpi-catalogue@390x844 tta 2 → 4, looks 3 → 5, glance p95 2 → 3, and studio-simulation@768x1024 read med
    129.5 → 154.5, all unmarked in `report.md`.
- **T5: the bot scrolls any distance toward a shown control before it tries one reveal control.**
  - Where: `website/ux/lib/bot.ts` `find` 225–245 (`reveal` only when no shown element can be scrolled into view).
  - Input: kpi-catalogue@390x844 R-03, 3 scrolls to the home card `KPIs`, where R-02 used one steer to the menu link.
    The route's cost depends on whether some link lower on the page shares the name.
  - Related: `reading_load` counts words in view with tolerance 0 (`lib/ratchet.ts` 127–133). Larger type and an anchor
    jump lower it (UXF-011, UXF-012), and an outline entry raises it (UXF-010 refused, `fdc0b7a`). The key rewards
    pushing words out of the view.
- **T6: the round does not say which reference baseline its ratchet used.**
  - Where: `tools/ux.ts` 241–242 computes `ref.from` and drops it; `round.json` `ratchet` holds only `problems`.
  - Input: R-03 `round.json` `{"problems":[]}`. The reference was `6c01253`, and only rerunning `referenceBaseline()`
    tells.
- **T7: `build_if_stale` does not watch `website/product.json`.**
  - Where: `scripts/ux.sh` 29–31. The home page imports `website/product.json` (`website/src/pages/index.tsx` 4).
  - Input: `51e4cae` changed the home card title in `website/product.json`. A round run on an older build would have
    measured the old home page. This round's build is newer (01:49:59 against 01:33:35).
- **T8: the report says "one per test" for the raw results.**
  - Where: `tools/ux.ts` 349.
  - Input: 446 records from 445 tests. Since `815453d` a task test writes two records and 47 tests write none.

## 4. Caveats to send with the round

- The `shift/min` rise 0.0004 → 0.0006 is rounding of a rate whose denominator fell with looks. The raw shift did not
  change. The shift is also a round-mode-only value: gate mode measures 0.
- A measured-only regression at the narrow viewports: kpi-catalogue tta 2 → 4 at 390x844 (UXF-017). The report does not
  show it.
- The studio `reading_load` gains come from larger type and from the anchor jump past the design card, not from less
  text. The anchor jump has a reader cost that no task measures (UXF-018).
- UXF-010 was left out of the change set and stays open. UXF-007 moved no key, as its target asked, and is shown fixed
  by its asset and the shots.
- The ratchet's reference is the branch's first baseline, not R-02's. Checked by hand against R-02's baseline: 20
  lowered, 0 raised.
- Light and dark rows are duplicates. Three of five worst moments are truth scrolls.
- The kpi-catalogue truth changed inside a site change.
- No survey, no operator notes, no round README, no L4/L5.

## 5. Decision

No decision this round:

- the R-02 triage opened none;
- no `decision.md` exists;
- the round measured one version, `d444121`.

Decision: no view, R-03 measured one version only and the round dir holds no A/B measurements.
