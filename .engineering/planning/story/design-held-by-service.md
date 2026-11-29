---
format: aep.planning-md/3
id: story:design-held-by-service
kind: story
status: implemented
title: held_by service
summary: 'G18: A position may be held by a service, beside human, agent and mixed.'
tags:
- G18
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T16:56:53Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T16:56:53Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T17:30:51Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

`held_by` is human, agent or mixed. Party kinds already include services. Wanted: `held_by:
service` in the design format and in the position block.

## Acceptance

- The checker accepts it; the rules that read `held_by` say how they treat it, in
  `design/building-blocks.md`.
- `task check` passes.
