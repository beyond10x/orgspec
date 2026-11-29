# R-01 triage

Applied by rule (`ui-iteration-loop` § 3.3). Inputs: `report.md`, `round.json`, `review-heuristics.md`,
`review-report.md`, `ux/findings/UXF-001` to `UXF-006`.

## Caveats

- Light and dark task rows are identical in all 48 pairs; frequencies below count sessions of both themes, so
  they are twice the scenario counts (review-report § 1).
- `layout_shift.per_minute` passes on tolerance only (0.0001 measured, 0.01 tolerance; T3). No change targets it.
- No person ran a session in this round: no survey, no L4, no L5.
- No design decision is open; `decision.md` is not written.

## Did the last change sets move their metrics?

R-01 is the first measured round. No earlier change set.

## Priority

`priority = severity weight × frequency × confidence ÷ cost`; S3 = 1; 96 sessions in the round.

| finding | frequency | confidence | cost | priority |
|---|---|---|---|---|
| UXF-004 two names for one page | 36 / 96 = 0.375 | 2 (heuristic review, report review) | S = 1 | 0.75 |
| UXF-003 waits in seconds at day scale | 24 / 96 = 0.25 | 2 (heuristic review, report review) | S = 1 | 0.50 |
| UXF-005 Building blocks index lists layers only | 24 / 96 = 0.25 | 2 (worst moment 1, heuristic review) | S = 1 | 0.50 |
| UXF-001 sidebar under the navbar mid-page | 10 of 70 pages, 30 gate failures; 0.14 by page | 2 (gate, heuristic review) | S = 1 | 0.29 |
| UXF-006 simulation controls 11.2 px, light colours in dark | 12 / 96 = 0.125 | 1 | S = 1 | 0.125 |
| UXF-002 theme toggle inside the menu below 997 px | measured-only viewports | 1 | M = 2 | not in set |

No S1 finding. Ties: none.

## Change set R-01 (5 changes)

1. UXF-004: one name per page. The home button and the navbar use one label for the getting-started page; the
   examples page heading matches its navbar, sidebar and breadcrumb label. Target: `screen_only.time_to_act_steps.max`
   and `screen_only.looks` of install-linux-musl at 390x844 (measured-only) and no gating key worse. Asset: an L3
   assertion that the labels pointing at one page are equal.
2. UXF-005: the Building blocks index names each domain in its outline or sidebar, so `org.delegation` is reached
   without scrolling two screens. Target: delegation-block `screen_only.actions`, `looks`, `time_to_act_steps.max`.
   Asset: an L3 assertion that each domain of `blocks/` has a link in view from the index.
3. UXF-003: the studio simulator states waits in a unit fit to their size (hours or days), one unit per table.
   Target: `reading_load` of studio-simulation must not get worse. Asset: a Playwright assertion that no wait cell
   shows more than 4 digits before the decimal point and that one table uses one unit.
4. UXF-001: the docs sidebar stays below the navbar on short pages scrolled to mid-page. Target:
   `always_visible.count`; the 30 known-failing entries of UXF-001 leave `ux/known-failing.json`. Asset: the existing
   gate, run red on the known-failing entries first.
5. UXF-006: the simulation's Pause, Next day and Finish run are at least 14 px, take the theme's colours in dark, and
   show disabled by more than shade (the `disabled` attribute and a text or icon cue). Asset: a Playwright assertion
   on font size, theme colour and disabled state.

## Outside the change set

- Report-review findings filed as new records, not built this round: the "Handling time (minutes)" label wraps and
  drops its input by about 24 px at 1366x768 and 1280x720; the studio-simulation truth adds a scroll a reader does not
  need (T11, a change of the truth, not of the site, so it would move a key without a site change).
- Tool defects taken now, separate from the site changes, because they make the round's evidence keepable and its
  ratchet complete: T9 (round raw results overwritten), T6 (round ratchet skips the reference baseline), T2
  (measured-only failures dropped). T1, T3, T4, T5, T7, T8 and T10 wait for the next round's triage.
- UXF-002: Docusaurus puts the toggle in the menu below 997 px by design; measured-only; left open.
