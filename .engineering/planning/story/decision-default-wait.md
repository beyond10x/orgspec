---
format: aep.planning-md/3
id: story:decision-default-wait
kind: story
status: implemented
title: Default wait time per decision class
summary: 'G23: Whether a default may be taken depends on a wait, not only on reversibility.'
tags:
- G23
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T17:35:57Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T17:35:57Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T18:45:12Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Today whether a default may be taken depends only on reversibility. Wanted: a default wait time per
decision class.

## Acceptance

- The decision class carries the wait; the block and the design format document it.
- `task check` passes.
