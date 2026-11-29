# R-01 heuristic review

10 pass, 5 partial, 0 fail (1 not observed)

Inputs: `report.md`, `shots/` (8 contact sheets, 5 worst moments), the 96 JSONL sessions in `sessions/` (read event by
event; there is no rrweb, so "replay" is the event log with its `t` in ms, cited below in seconds), the adapter's 8
task cards, `references/heuristics.md`. No operator notes and no survey in this round. A probe of the built site
(local server, 1366x768, both themes) measured computed styles and tried an invalid input; its screenshots are kept
only where a finding cites them (`ux/findings/UXF-003.jpg`, `UXF-006.jpg`), since no extra shot was written into the
round dir.

## 1. Heuristics

| # | heuristic | verdict | evidence |
|---|---|---|---|
| 1 | One next thing | pass | `sheet-*` frame 0: the home page has one filled button, "Get started →"; `worst-5-studio-simulation_1366x768_light-2.jpg`: the studio page's simulation panel names its one action in the intro ("Choose a route … and test how long requests wait") and has one filled button, `Run simulation` |
| 2 | State in words | pass | `worst-2-studio-simulation_1366x768_light-4.jpg`: "Run complete. 71 completed, 97 pending. Day 14 of 14"; `worst-4-studio-experiment-wait_1366x768_light-3.jpg`: "Experiment complete."; breadcrumb and "EXAMPLE DESIGNS · 8 OF 9" say where the reader is (`worst-5`). The run buttons show disabled only by shade (UXF-006), but the state is also in words |
| 3 | Nothing required hidden | partial | `ux/findings/UXF-001.jpg`: the sidebar slides under the navbar on 10 short pages (known-failing, 30 gate failures); `ux/findings/UXF-002.jpg` and `kpi-catalogue_390x844_light.jsonl` @ 1.41: the theme toggle exists only inside the menu below 997 px |
| 4 | Stable layout | pass | 84 of 96 sessions `layout_shift.per_minute` 0, the rest 0.0001–0.0003 (`studio-simulation_390x844_light.jsonl` metrics line); sheets show no moved region between frames. Static only: "Handling time (minutes)" wraps and sets its input 24 px lower than its row (`worst-2`) |
| 5 | Provenance of every value | pass | `worst-2`: "spend → founders · direct · human, 1 seat · 14 days · 12 requests/day · 90 min/request · seed 42" above the results; `worst-4`: the same line for the experiment; `worst-5`: the source file `organizations/studio.yaml` in the page card |
| 6 | Errors cheap | not observed | no task enters a value; see § 4 |
| 7 | Words the user can say | partial | `install-linux-musl_390x844_light.jsonl` @ 1.11–1.21: 3 scrolls to "Getting started" while the hero's "Get started →" was in view; `worst-3-studio-simulation_1280x720_light-1.jpg`: navbar "Example designs" opens H1 "Invented designs"; `worst-2`: "Median 680,520 s" (UXF-003, UXF-004) |
| 8 | The reader's time respected | partial | `delegation-block_1366x768_light.jsonl` @ 2.39–2.48: 2 scrolls on the Building blocks index (report worst moment 1, `worst-1`); `studio-simulation_1366x768_light.jsonl` @ 3.63: `Run simulation` below the fold at 1366x768 and 1280x720 (`worst-5`); keyboard pass 131–149 keys for `studio-simulation`, `broken-design`, `delegation-block` at desktop (keyboard lines) |
| 9 | Keyboard and pointer parity | pass | all 96 sessions: keyboard pass `completed: true` (e.g. `delegation-block_1366x768_light.jsonl` keyboard line, 149 keys); report gate `keyboard` pass |
| 10 | Recognition over recall | partial | `worst-1-delegation-block_1366x768_light-1.jpg`: outline and sidebar list "Layer 0 · foundation" … "Layer 12 · evaluation", no domain names; the reader must recall that delegation is in Layer 4 (UXF-005) |
| 11 | Calm by default | pass | report gate `reduced-motion` pass; contact sheets: no banner, toast or moving element between frames; the simulation advances only after `Run simulation` (`worst-2`, "Day 14 of 14"). Sessions ran with reduced motion, so motion without it is not seen |
| 12 | One state vocabulary | pass | `worst-2` "Run complete." and `worst-4` "Experiment complete."; "Baseline" is one word in chips, legend and table (`worst-4`, `ux/findings/UXF-003.jpg`); the run controls keep their names in every state |
| 13 | A wrong cue recovered in one action | pass | max 1 steer in any of the 96 sessions (`kpi-catalogue_390x844_light.jsonl` @ 1.41 "Toggle navigation bar", `broken-design_390x844_light.jsonl` @ 2.41 "On this page"); breadcrumb on every docs page (`worst-1`, `worst-5`) |
| 14 | Unmistakable end state | pass | `worst-2`: "Run complete. 71 completed, 97 pending." in view right after `Finish run` (the count is the task answer; the bot's scroll @ 5.61 was for its truth text "Completed"); `worst-4`: "Experiment complete." |
| 15 | Readable in every theme; key data ≥ 14 px | partial | axe pass both themes (report); dark frames of every sheet readable. `ux/findings/UXF-006.jpg` (dark): `Pause` / `Next day` / `Finish run` at 11.2 px in light-theme grey; probe: result labels ("Completed", "Pending") 13.12 px, daily-values table headers 10.88 px, chart axes 12 px (UXF-006) |
| 16 | Focus follows the work | pass | `sheet-studio-experiment-wait.jpg` frame 2 and `studio-experiment-wait_1366x768_light.jsonl` @ 3.15: "run the studio experiment" lands on the experiment, `Run experiment` at glance 1; `delegation-block_1366x768_light.jsonl` @ 4.41: the "Errors" outline link brings the heading in view at glance 1 |

## 2. Findings filed

| id | title | severity | class | sessions | cost |
|---|---|---|---|---|---|
| UXF-003 | The studio simulator states waits in six- and seven-digit seconds and in minutes | S3 | copy | 24 (`studio-simulation`, `studio-experiment-wait`, all viewports and themes) | S |
| UXF-004 | Two names for one page: "Get started" / "Getting started", "Example designs" / "Invented designs" | S3 | copy | 8 with extra scrolls (`install-linux-musl`, `render-design` at 390x844 and 768x1024); 36 see the heading mismatch | S |
| UXF-005 | On the Building blocks index a domain is found only by scrolling; the outline names layers, not domains | S3 | layout | 24 (`delegation-block`) | S |
| UXF-006 | The simulation's Pause, Next day and Finish run are 11.2 px, keep light-theme colours in dark, and show disabled only by shade | S3 | affordance | 12 (`studio-simulation`) | S |

Heuristic 3's partial is UXF-001 and UXF-002, already filed; not filed again.

Metrics they would move: UXF-004 `screen_only.time_to_act_steps.max` (4 at `install-linux-musl@390x844` and
`render-design@390x844`, measured-only) and `screen_only.looks`; UXF-005 `screen_only.time_to_act_steps.max` 3 and
`glance_cost.p95` 3 of every `delegation-block` scenario; UXF-003 and UXF-006 no measured key (heuristic checklist
lines).

## 3. Decision

no decision this round

Decision: no view, R-01 has no `decision.md` and no B version was measured.

## 4. Not observed

- 6 Errors cheap: no task card enters a value, so no session shows an error. The probe outside the recordings set
  `Requests per day` to -5 and pressed `Run simulation`: the browser's message "Value must be greater than or
  equal to 1." and the line "Inputs changed. Run again to update the results." appeared, and the old result stayed
  under it; one edit fixes it. To show it next round: a task card with a `fill` step that enters an invalid value
  in the simulator and then the valid one, with a moment after each.
- 11 and 15 are judged under reduced motion and at the gating sizes; a session without `reducedMotion: 'reduce'`
  would show whether the day-by-day run animates without cause.
