# R-03 heuristic review

12 pass, 4 partial, 0 fail

Inputs: `report.md`, `shots/` (8 contact sheets, 5 worst moments), the 96 JSONL sessions in `sessions/` (read event
by event; no rrweb and no replay tool, so "replay" is the event log, its `t` in ms cited in seconds), the adapter's 8
task cards, `references/heuristics.md`, the open findings UXF-002, UXF-008, UXF-010. No operator notes and no survey
in this round. A probe of the built site (`website/build`, local server, Playwright, both themes, 1440x900 to
390x844) measured element positions after each task route, the studio's outline and font sizes, keyboard focus
through a run, an invalid input and a run without reduced motion; its shots are `shots/review-*.png`.

## 1. Heuristics

| # | heuristic | verdict | evidence |
|---|---|---|---|
| 1 | One next thing | pass | `sheet-install-linux-musl.jpg` frame 0: one filled button on the home page, `Getting started →`; `worst-2-studio-simulation_1280x720_light-4.jpg`: one filled button in the simulator, `Run simulation`, the run controls below it marked disabled after the run |
| 2 | State in words | pass | `worst-2`: "Run complete. 71 completed, 97 pending." and "Day 14 of 14"; disabled controls carry a crossed circle and a dashed border; `worst-3-studio-experiment-wait_1366x768_light-3.jpg`: "Experiment complete." |
| 3 | Nothing required hidden | partial | report § Measured-only: `always-visible` 296 failures at 768x1024 and at 390x844; `shots/review-home_390x844_light.png`: navbar shows logo and menu toggle, no theme toggle in the page until the menu opens (UXF-002, open). 0 gating failures |
| 4 | Stable layout | pass | 84 of 96 sessions `layout_shift.per_minute` 0, the 12 `studio-simulation` sessions 0.0001–0.0003 (metrics lines); `worst-2`: the four simulation inputs start level although `Handling time (minutes)` wraps (UXF-007 fix holds at 1280x720) |
| 5 | Provenance of every value | partial | `worst-2`: run line "spend → founders · direct · human, 1 seat · 14 days · 12 requests/day · 90 min/request · seed 42"; `worst-4-agent-rule-irreversible_1366x768_light-2.jpg`: source `types/agent-operated.yaml` in the page card. But `shots/review-experiment-table_1366x768_dark.png`: legend "Every 7d (baseline) 18.4 days" (day 28, said only by the slider label) and table "12.8" (whole run), both median latency, in one view (UXF-015) |
| 6 | Errors cheap | pass | `shots/review-invalid-input_1366x768_light.png` (probe; no task card enters a value): `Requests per day` -5 and `Run simulation` give "Value must be greater than or equal to 1." with focus on the field, status stays "No simulation has run yet."; 12 and `Run simulation` start the run, 2 actions |
| 7 | Words the user can say | pass | `sheet-kpi-catalogue.jpg` frame 1: navbar `KPIs` opens H1 `KPIs` (UXF-009 fix); `worst-1-studio-simulation_1280x720_light-1.jpg`: navbar `Example designs` opens H1 `Example designs`. At 1024x768 the navbar labels wrap to two lines and the site's sub-label is cut with an ellipsis (`shots/review-studio-open_1024x768_light.png`), still readable |
| 8 | The reader's time respected | partial | `studio-simulation_1280x720_light.jsonl` @ 2.27–2.31: scroll to `studio` on the examples page, report worst moment 1 (UXF-013); `studio-experiment-wait_1366x768_light.jsonl` @ 4.81–4.86: scroll past the chart to the variant table in all 12 sessions, worst moment 3 (UXF-014); `studio-simulation_1024x768_light.jsonl` @ 3.27–3.30 and `studio-experiment-wait_1024x768_light.jsonl` @ 3.09–3.12: run buttons below the fold at 1024x768 and 390x844 (UXF-016); `studio-simulation_1366x768_light.jsonl` @ 5.20–5.23: the truth scroll (UXF-008, open). UXF-012 holds at the gating viewports: `studio-simulation_1366x768_light.jsonl` @ 3.26 `Run simulation` with no scroll |
| 9 | Keyboard and pointer parity | pass | all 96 sessions keyboard line `completed: true` (e.g. `broken-design_1366x768_light.jsonl`, 145 keys); `shots/review-focus-after-finish_1366x768_light.png`: run controls reached by Tab with a 2 px solid outline |
| 10 | Recognition over recall | partial | `worst-2`, `worst-3`: outline lists `Parts`, `Links` while `Decision simulation` and `Experiment results` are in view; probe: the two section headings still carry React ids (`_R_q7dalbah_`, `_R_1a7dalbah_`) and are not in the outline (UXF-010, open) |
| 11 | Calm by default | pass | report gate `reduced-motion` pass; sheet frames: no banner, toast or moving element; probe without reduced motion: 5 running animations at the click on `Run simulation`, 0 in each sample from 250 ms to 1.5 s of the run, status "Simulation running." |
| 12 | One state vocabulary | pass | `worst-2` "Run complete." and `worst-3` "Experiment complete."; `shots/review-experiment-table_1366x768_dark.png`: chip "Every 7d · Baseline", row "Every 7d (baseline)", cell "Baseline", column "Change from baseline". The two latencies of one name are counted under 5 |
| 13 | A wrong cue recovered in one action | pass | max 1 steer in any of the 96 sessions; the 16 with one are `On this page` at 768x1024 and 390x844 (e.g. `install-linux-musl_390x844_light.jsonl` @ 2.36); breadcrumb on every docs page (`worst-4`) |
| 14 | Unmistakable end state | pass | `worst-2`: "Run complete. 71 completed, 97 pending." in view right after `Finish run`, all three run controls disabled; `worst-3`: "Experiment complete." under `Run experiment` |
| 15 | Readable in every theme; key data ≥ 14 px | pass | axe pass in both themes (report); `shots/review-experiment-table_1366x768_dark.png`: variant names in their own case, table values and legend at 14 px or more, readable in dark (UXF-011 fix holds); `shots/review-sim-finish_1366x768_dark.png`: run controls in theme colours. Below 14 px in the simulator only chart axis ticks (12 px) and the decider labels `Decider`, `Held by` (13.12 px; their values are larger). The run buttons render in Arial, the page in Inter (probe), size 14 px |
| 16 | Focus follows the work | pass | `studio-experiment-wait_1366x768_light.jsonl` @ 3.07: `run the studio experiment` lands with `Run experiment` at glance 1 (≥ 1280 px); `delegation-block_1366x768_light.jsonl`: the `Errors` outline link brings the heading in view at glance 1; probe (`shots/review-focus-after-finish_1366x768_light.png`): after Enter on `Finish run` the disabled button drops focus to the body, the next Tab lands on `Catalogue definition` in the results |

## 2. Findings filed

| id | title | severity | class | sessions | cost |
|---|---|---|---|---|---|
| UXF-013 | On the Example designs page the studio link is below the fold at 1280x720, 1024x768 and 390x844 | S3 | layout | 6 of 12 `studio-simulation` (2 gating) | S |
| UXF-014 | After Run experiment the variant table, which holds each variant's latency, is below a chart that fills the screen | S3 | layout | 12 `studio-experiment-wait` | S |
| UXF-015 | The experiment shows two latencies for the baseline in one view, 18.4 days under the chart and 12.8 in the table | S2 | copy | 12 `studio-experiment-wait` | S |
| UXF-016 | At 1024x768 and 390x844 the examples still open the studio with Run simulation and Run experiment below the fold | S3 | layout | 8 (`studio-simulation`, `studio-experiment-wait` at 1024x768 and 390x844), measured-only | S |

Metrics they would move: UXF-013 `screen_only.time_to_act_steps.max` and `glance_cost.p95` of `studio-simulation`
at 1280x720 (together with UXF-008; each alone leaves one scroll); UXF-014 the same keys of `studio-experiment-wait`
at every viewport; UXF-016 those keys at the measured-only viewports; UXF-015 no measured key (the truth is the table
row; heuristic checklist line). UXF-015 is S2: it can give a wrong answer, not a slower one.

Already filed and still seen, not filed again: UXF-002 (heuristic 3), UXF-008 (heuristic 8), UXF-010 (heuristic 10).
Filed during this review by another writer and not filed again: UXF-017 (`kpi-catalogue` at 390x844 went from 1
steer and glance 2 in R-02 to 3 scrolls and glance 3, `kpi-catalogue_390x844_light.jsonl` @ 1.17–1.28; the bot now
scrolls to the renamed home link at y 2191 instead of opening the menu) and UXF-018 (the examples open a design at its
simulator, above its card).

Not filed:

- Focus drops to the body after `Finish run` (heuristic 16); the next Tab continues in the results, so it costs no
  action.
- Run buttons in Arial beside Inter text; no time cost.

## 3. Decision

no decision this round

Decision: no view, R-03 has no open decision and no B version was measured.

## 4. Not observed

none. Heuristics 6 (invalid input), 11 (without reduced motion), 15 (font sizes) and 16 (focus after `Finish run`)
rest partly on the probe and its shots, outside the round's recordings. To show them in a recording next round: a
task card with a `fill` step that enters an invalid value in the simulator and then a valid one, a moment after each;
one round session without `reducedMotion: 'reduce'`; a keyboard moment after `Finish run` that records the focused
element.
