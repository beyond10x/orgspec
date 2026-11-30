# R-03 triage

Applied by rule (`ui-iteration-loop` § 3.3). Inputs: `report.md`, `round.json`, `review-heuristics.md`,
`review-report.md`, `ux/findings/UXF-001` to `UXF-018`.

## Caveats

- The two reviewers filed findings at the same time and collided on UXF-013 and UXF-014. The report reviewer moved its
  records to UXF-017 and UXF-018; the heuristic reviewer wrote its UXF-013 and UXF-014 again. The six records are
  distinct; no two describe the same moment.
- `layout_shift.per_minute` of studio-simulation@1280x720 went 0.0001 to 0.0002 with the same raw shift (3.764e-5 in
  both rounds): the rate's minutes come from the bot's steps, and UXF-012 removed a look (review-report T2). The shift
  is seen in round mode only (T1). No site change caused it.
- The trend's `shift/min` 0.0004 to 0.0006 sums rounded values; unrounded it is 0.000555 to 0.000593 (T3).
- This is the third and last round of this loop. The R-03 change set is held by the gate and the ratchet on each
  merge; no R-04 round measures it.
- No person ran a session; no survey, no L4, no L5. No design decision is open.

## Did the last change sets move their metrics?

| change (R-02) | target | moved |
|---|---|---|
| UXF-007 four inputs on one line | studio-simulation reading_load, glance_cost not worse | held: no key moved, asset green |
| UXF-009 navbar and heading `KPIs` | kpi-catalogue looks | yes at gating viewports (8 keys); worse below 997 px, UXF-017 |
| UXF-012 Run simulation in view | studio-simulation tta max, glance p95 | yes: looks 8 to 7, glance median 3 to 1 at 1280x720 |
| UXF-011 experiment text at 14 px | asset only | yes: asset green; reading_load median 155 to 141 at 1280x720 |
| UXF-010 studio outline | looks, glance_cost | left out: 12 keys worse (commit fdc0b7a) |

## Priority

`priority = severity weight × frequency × confidence ÷ cost`; S2 = 3, S3 = 1; all cost S = 1; 96 sessions.

| finding | frequency | confidence | priority |
|---|---|---|---|
| UXF-015 two latencies for one variant in one view (S2) | 12 / 96 = 0.125 | 1 | 0.375 |
| UXF-014 variant table below a chart that fills the screen | 12 / 96 = 0.125 | 2 (worst moment 3, heuristic review) | 0.25 |
| UXF-016 run controls below the fold at 1024x768, 390x844 | 8 / 96 = 0.083 | 2 (recordings, heuristic review) | 0.17 |
| UXF-013 studio link below the fold on Example designs | 6 / 96 = 0.0625 | 2 (worst moment 1, heuristic review) | 0.125 |
| UXF-017 KPIs task scrolls three screens below 997 px | 4 / 96 = 0.042 | 2 (recordings, report review) | 0.083 |
| UXF-018 examples open a design at its simulator | 0 (no task reads a design) | 1 | 0 |
| UXF-010 studio outline | 24 / 96 | 2 | left out in R-02, 12 keys worse |
| UXF-008 studio-simulation truth adds a scroll | 12 / 96 | 2 | waits, a truth change |
| UXF-002 theme toggle in the menu below 997 px | measured-only | 1 | not in set (cost M) |

## Change set R-03 (5 changes)

1. UXF-015: one latency per variant in one view. The chart legend and the table name which value each is (the day
   shown and the run's median) so no two different numbers carry the same label. Asset: an assertion that every
   latency label in the experiment results names its scope, and that no two latency values for one variant share one
   label.
2. UXF-014: after `Run experiment` the variant results are in view without a scroll at both gating viewports (the
   table or a result line above the chart). Target: studio-experiment-wait `time_to_act_steps.max`, `glance_cost`.
   Asset: an L3 assertion that the baseline row or the result line is fully in view after the run at 1366x768 and
   1280x720.
3. UXF-016: `Run simulation` and `Run experiment` are in view after the examples' links at 1024x768 and 390x844 too.
   Target: studio tasks at those viewports, measured-only. Asset: the UXF-012 assertion extended to both viewports.
4. UXF-013: the studio link of Example designs is in view at 1280x720. Target: studio-simulation@1280x720
   `time_to_act_steps.max`, `screen_only.looks`. Asset: an assertion that every design link of the index is in the
   first view at the gating viewports.
5. UXF-017: the KPIs task below 997 px is back to at most one steer and no scroll past one screen. A fix names the
   home card and the navbar link alike without moving the card three screens down, or puts the card in the first
   view. Target: kpi-catalogue at 390x844 and 768x1024 back to the R-02 values (tta max 2, looks 3). Asset: an L3
   assertion at 390x844.

A change that makes any gating key worse is left out, as UXF-010 was. A change at a measured-only viewport
(UXF-016, UXF-017) makes no measured-only value worse elsewhere either.

## Tool changes, separate from the site changes

- T6: `round.json` and the ratchet's output name the reference baseline they compared with.
- T7: `build_if_stale` in `scripts/ux.sh` also watches `website/product.json`.
- T3: the trend sums unrounded values and rounds the sum.
- T4: the measured-only table compares with the last round.
- T1, T2 (the shift rate's clock and its round-only shift) and T5 (the bot scrolls before it tries a menu) change keys
  without a site change; they wait for a round with no site change to the same tasks. UXF-008 waits for the same
  reason. UXF-018 needs a task that reads a design; it waits for that task.
