---
format: aep.planning-md/3
id: story:gate-budget-on-synthesis
kind: story
status: implemented
title: The gate ends within 120 s when the blocks suite is synthesized
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T18:17:00Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T18:17:00Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T19:08:19Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

`slot task check` runs over the 120 s budget whenever `blocks/` changed and the suite must be
synthesized: 136 s on feat/b6-work-escalation (synthesis 69-72 s, 1108 scenarios), 118.8 s on
feat/gaps-batch6 before group 4 (synthesis 62 s), 112 s on feat/b6-relationship-obligation
(synthesis 65 s). With a cached suite the gate takes 43-48 s. Synthesis grows with the scenario
count and group 4 adds about 60 scenarios. Wanted: the gate ends within 120 s on a cache miss.

## Acceptance

- Measured on the build node, back to back: `slot task check` with an empty suite cache, before
  and after, on the same commit; the after figure is under 120 s.
- The fix is one of: synthesis split so it runs beside the Rust steps, more synthesis jobs within
  the slot's share, or synthesis moved to a `slow` lane with a committed suite digest. Which one
  is recorded with the measurement.
- No test over 60 s; `task check` passes.
