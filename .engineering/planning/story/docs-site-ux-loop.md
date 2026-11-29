---
format: aep.planning-md/3
id: story:docs-site-ux-loop
kind: story
status: active
title: The documentation site improves in measured, gated rounds
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T21:29:36Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T21:29:36Z", actor: "human:operator", revision: 3}
---
## Outcome

The public documentation site (`website/`) improves in measured rounds that never make a measured
value worse: a layout contract and a screen-only user gate every change, a ratchet holds the
measured values in `ux/baseline.json`, and every finding becomes a test. Three rounds at most,
hill-climbing: a round lands only when it improves at least one ratchet key and worsens none.

## Acceptance

- `ux/` holds the adapter (pages, tasks, viewports, themes, always-visible elements), the baseline,
  one directory per round with `report.md`, `round.json`, `shots/`, the two reviews and `triage.md`,
  and the findings `ux/findings/UXF-nnn.md`.
- The hard gates (no horizontal scroll or overflow, always-visible elements, the screen-only user
  completes every task, axe-core 0 serious or critical in both themes, keyboard completion) and the
  ratchet run in one command and in CI on the Pages workflow; the step ends within 120 s, no test
  over 60 s, no network request beyond the local server.
- No closed S1 or S2 finding without a regression asset that failed before its fix.
- Each round's change set holds at most 5 changes; `ux/rounds/trend.md` shows the ratchet keys per
  round.
