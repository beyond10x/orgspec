# R-02 triage

Applied by rule (`ui-iteration-loop` § 3.3). Inputs: `report.md`, `round.json`, `review-heuristics.md`,
`review-report.md`, `ux/findings/UXF-001` to `UXF-012`.

## Caveats

- Light and dark task rows are still identical; frequencies count sessions of both themes (96 in the round).
- The ratchet's "baseline never made worse" check compared the baseline with an identical one, because the merge
  base with `origin/main` has no baseline file (review-report T1). The report reviewer compared R-01 and R-02 by
  hand: 36 values lowered, 0 raised.
- `layout_shift.per_minute` 0.0001 against a baseline of 0 passes on its 0.01 tolerance only.
- No person ran a session; no survey, no L4, no L5. No design decision is open.

## Did the last change sets move their metrics?

| change (R-01) | target | moved |
|---|---|---|
| UXF-004 one name per page | install-linux-musl 390x844 tta max, looks | yes: 4 to 2, 7 to 4 |
| UXF-005 domains on the Building blocks index | delegation-block looks, tta max | yes: 6 to 4, 3 to 1 |
| UXF-003 waits in one fitting unit | studio-simulation reading load not worse | held: unchanged |
| UXF-001 sidebar below the navbar | always_visible.count | yes: 30 to 0 |
| UXF-006 simulation controls | heuristic 15 checklist line | yes: confirmed by the heuristic review |

## Priority

`priority = severity weight × frequency × confidence ÷ cost`; all S3 = 1, all cost S = 1.

| finding | frequency | confidence | priority |
|---|---|---|---|
| UXF-010 studio outline lists only Parts and Links | 24 / 96 = 0.25 | 2 (both reviews) | 0.50 |
| UXF-007 "Handling time (minutes)" label wraps, input drops 24 px | 24 / 96 = 0.25 | 2 (both reviews, two worst-moment shots) | 0.50 |
| UXF-009 navbar `KPIs` opens `KPI catalogue` | 12 / 96 = 0.125 | 2 (both reviews) | 0.25 |
| UXF-012 `Run simulation` below the fold | 8 / 96 = 0.083 | 2 (worst moment, heuristic review) | 0.17 |
| UXF-011 experiment variant names 10.88 px, answer 13.6 px | 12 / 96 = 0.125 | 1 | 0.125 |
| UXF-008 studio-simulation truth adds a scroll | 12 / 96 | 2 | not a site change, see below |
| UXF-002 theme toggle in the menu below 997 px | measured-only | 1 | not in set (cost M, Docusaurus default) |

## Change set R-02 (5 changes)

1. UXF-010: the studio page's interactive sections get stable heading ids and appear in its table of contents.
   Target: studio-simulation and studio-experiment-wait `screen_only.looks`, `glance_cost`. Asset: an assertion that
   every `h2` of the page is in the outline with a non-generated id.
2. UXF-007: the four simulation inputs keep one baseline at 1366x768 and 1280x720 (no wrapped label, inputs on one
   line). Target: studio-simulation `reading_load` and `glance_cost` not worse. Asset: an assertion that the inputs'
   top edges differ by at most 2 px at both gating viewports.
3. UXF-009: the navbar label and the page heading of the KPI catalogue match. Target: kpi-catalogue
   `screen_only.looks`. Asset: the UXF-004 label-equality assertion extended to this page.
4. UXF-012: `Run simulation` is in view at both gating viewports when the simulation section is reached. Target:
   studio-simulation `time_to_act_steps.max` and `glance_cost.p95`. Asset: an L3 assertion that the control is fully
   in the viewport after the bot reaches the section.
5. UXF-011: the experiment's variant names and its answer are at least 14 px, tile values and result labels at least
   14 px, in both themes. Asset: a font-size assertion over those elements.

## Tool changes, separate from the site changes

- T1 (R-02 report review): when the merge base has no baseline, the "never made worse" check compares against the
  first commit of the branch that has one, and says which commit it used.
- Gate budget: the ux step ran 57 to 104 s and one run at load 41 ran out at 115 s with 24 tests not run. A step
  that comes within 20 s of its budget is a budget defect here (`~/beyond10x/AGENTS.md` § Tests stay fast). Cut the
  step's work so it ends at or under 75 s on this host at the load of the gate run, without dropping a gating check
  (for example: one axe pass per page and layout, theme-identical task replays run once and checked for both themes
  by colour-independent keys only). Report before and after times.
- UXF-008 (the truth of studio-simulation forces a scroll to a table cell) waits: changing the truth moves a key
  without a site change, so it goes in a round with no site change to the same task.
