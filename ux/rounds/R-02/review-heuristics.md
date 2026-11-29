# R-02 heuristic review

11 pass, 5 partial, 0 fail

Inputs: `report.md`, `shots/` (8 contact sheets, 5 worst moments), the 96 JSONL sessions in `sessions/` (read event
by event; there is no rrweb and no replay tool, so "replay" is the event log, its `t` in ms cited in seconds), the
adapter's 8 task cards, `references/heuristics.md`. No operator notes and no survey in this round. A probe of the
built site (`website/build`, local server, 1366x768 and 390x844, both themes) took the extra shots
`shots/review-*.png`, measured computed styles, tried an invalid input, ran the simulator without reduced motion and
followed keyboard focus through a run.

## 1. Heuristics

| # | heuristic | verdict | evidence |
|---|---|---|---|
| 1 | One next thing | pass | `sheet-install-linux-musl.jpg` frame 0: the home page has one filled button, `Getting started →`; `shots/review-invalid-input_1366x768_light.png`: the simulation panel has one filled button, `Run simulation`, under one question ("test how long requests wait for a decision") |
| 2 | State in words | pass | `worst-1-studio-simulation_1366x768_light-4.jpg`: "Run complete. 71 completed, 97 pending." and "Day 14 of 14"; the disabled run controls now carry a crossed circle and a dashed border, not only a shade (UXF-006 fix); `worst-3-studio-experiment-wait_1366x768_light-3.jpg`: "Experiment complete." |
| 3 | Nothing required hidden | partial | report § Measured-only: `always-visible` 296 failures at 768x1024 and at 390x844, the theme toggle exists only inside the menu (UXF-002, open); `shots/review-mobile-navbar_390x844_light.png`: navbar shows logo and menu toggle only. UXF-001 fixed: 0 gating failures, known-failing list empty |
| 4 | Stable layout | pass | 84 of 96 sessions `layout_shift.per_minute` 0; the 12 `studio-simulation` sessions 0.0001–0.0003 (`studio-simulation_390x844_light.jsonl` metrics line); no region moves between sheet frames. Static, not a jump: "Handling time (minutes)" still wraps and sets its input about 24 px low (`worst-1`, `worst-3`; UXF-007, open) |
| 5 | Provenance of every value | pass | `shots/review-studio-results_1366x768_dark.png`: "spend → founders · direct · human, 1 seat · 14 days · 12 requests/day · 90 min/request · seed 42" above the results, and a definition line under the tiles ("Decision latency measures arrival to completion …", "Mean wait is the time from arrival to the start of handling …"); `worst-3`: the experiment's own line; `worst-4-studio-simulation_1366x768_light-2.jpg`: source `organizations/studio.yaml` in the page card |
| 6 | Errors cheap | pass | `shots/review-invalid-input_1366x768_light.png` (probe, no task card enters a value): `Requests per day` -5 and `Run simulation` give the browser's "Value must be greater than or equal to 1." at the focused field, no stale result; an empty field gives "Please fill out this field."; one edit and one press run it (fix in 2 actions) |
| 7 | Words the user can say | partial | `kpi-catalogue_1366x768_light.jsonl` @ 1.10–2.25 and `sheet-kpi-catalogue.jpg` frame 1: navbar `KPIs` opens H1 `KPI catalogue` (UXF-009). UXF-004 fixed: `sheet-install-linux-musl.jpg` frame 0 hero `Getting started →`; `worst-2-studio-simulation_1280x720_light-1.jpg` H1 `Example designs` under the navbar item of that name. UXF-003 fixed: `worst-1` "Median 7.9 days" |
| 8 | The reader's time respected | partial | `studio-simulation_1366x768_light.jsonl` @ 3.17–3.20: a scroll to `Run simulation`, the page's one action, below the fold (`worst-4`, report worst moment 4), in 8 of 12 `studio-simulation` sessions (UXF-012); `studio-simulation_1366x768_light.jsonl` @ 5.12 the truth scroll a reader does not need (UXF-008, open). UXF-005 fixed: `delegation-block_1366x768_light.jsonl` @ 2.24 `org.delegation` at glance 1, no scroll |
| 9 | Keyboard and pointer parity | pass | all 96 sessions keyboard line `completed: true` (e.g. `broken-design_1366x768_light.jsonl`, 145 keys); probe: `Run simulation` focused by Tab shows a 2 px outline in dark (`:focus-visible`); Enter on `Finish run` moves focus into the results, next Tab `Catalogue definition` (`shots/review-focus-after-finish_1366x768_light.png`) |
| 10 | Recognition over recall | partial | `worst-4`: `Decision simulation` heading in view, the outline lists only `Parts`, `Links`; same in `worst-1`, `worst-3`, `shots/review-studio-results_1366x768_dark.png` (UXF-010). UXF-005 fixed: `sheet-delegation-block.jpg` frame 1 names the domains per layer |
| 11 | Calm by default | pass | report gate `reduced-motion` pass; sheet frames: no banner, toast or moving element; the run starts only after `Run simulation` (`studio-simulation_1366x768_light.jsonl` @ 3.21 act, 4.14 moment). Probe without reduced motion: no running CSS or Web animation during a run, status "Simulation running." until done |
| 12 | One state vocabulary | pass | `worst-1` "Run complete." and `worst-3` "Experiment complete."; `shots/review-experiment-table_1366x768_light.png`: chip "Every 7d · Baseline", row "Every 7d (baseline)", cell "Baseline", column "Change from baseline", one word; the run controls keep their names in every state |
| 13 | A wrong cue recovered in one action | pass | max 1 steer in any of the 96 sessions (20 sessions with 1: e.g. `kpi-catalogue_390x844_light.jsonl` @ 1.26 "Toggle navigation bar", `broken-design_390x844_light.jsonl` @ 2.24 "On this page"); breadcrumb on every docs page (`worst-4`, `worst-5-agent-rule-irreversible_1366x768_light-2.jpg`) |
| 14 | Unmistakable end state | pass | `worst-1`: "Run complete. 71 completed, 97 pending." in view right after `Finish run`, all three run controls marked disabled; `worst-3`: "Experiment complete." under `Run experiment` |
| 15 | Readable in every theme; key data ≥ 14 px | partial | axe pass both themes (report); `shots/review-studio-results_1366x768_dark.png`: dark readable, run controls in theme colours (UXF-006 fixed). `shots/review-experiment-table_1366x768_light.png`: variant row headers `EVERY 7D (BASELINE)` 10.88 px uppercase, the answer `12.8` 13.6 px; tile values `97 pending`, `Median 7.9 days` 12 px; labels `Completed`, `Pending`, `Mean wait` 13.12 px (UXF-011) |
| 16 | Focus follows the work | pass | `studio-experiment-wait_1366x768_light.jsonl` @ 2.25–3.20: "run the studio experiment" lands on the experiment, `Run experiment` at glance 1; `delegation-block_1366x768_light.jsonl` @ 3.22–4.13: the `Errors` outline link brings the heading in view at glance 1; keyboard focus moves into the results after `Finish run` (`shots/review-focus-after-finish_1366x768_light.png`). The outline marks no active entry in the simulator (counted under 10, UXF-010) |

## 2. Findings filed

| id | title | severity | class | sessions | cost |
|---|---|---|---|---|---|
| UXF-009 | The navbar item "KPIs" opens the page named "KPI catalogue" | S3 | copy | 12 (`kpi-catalogue`, all viewports and themes) | S |
| UXF-010 | The studio page's outline lists only "Parts" and "Links"; the simulation and the experiment are missing | S3 | cue | 24 (`studio-simulation`, `studio-experiment-wait`) | S |
| UXF-011 | The simulator's result labels and the experiment's variant names are 10.9 to 13.6 px; the task answers sit in them | S3 | layout | 24 (`studio-simulation`, `studio-experiment-wait`) | S |
| UXF-012 | The Run simulation button is below the fold when the studio page opens at 1366x768, 1280x720, 1024x768 and 390x844 | S3 | layout | 8 of 12 `studio-simulation` | S |

Metrics they would move: UXF-012 `screen_only.time_to_act_steps.max` and `glance_cost.p95` of `studio-simulation`
together with UXF-008 (each alone leaves one scroll); UXF-009, UXF-010 and UXF-011 no measured key (heuristic
checklist lines).

Already filed and still seen, not filed again: UXF-002 (heuristic 3), UXF-007 (heuristic 4), UXF-008 (heuristic 8).

Not filed: the task card `studio-experiment-wait` asks for the baseline's "wait"; the page reports that variant's
median latency (arrival to completion) and defines "mean wait" as a different measure (arrival to start of handling),
which the experiment does not show. That is the card's wording, not the site's.

## 3. Decision

no decision this round

Decision: no view, R-02 has no `decision.md` and no B version was measured.

## 4. Not observed

none. Heuristics 6, 9 (focus after `Finish run`), 11 (without reduced motion) and 15 (font sizes) rest partly on the
probe and its shots, outside the round's recordings. To show them in a recording next round: a task card with a `fill`
step that enters an invalid value in the simulator and then a valid one, a moment after each; one round session
without `reducedMotion: 'reduce'`.
