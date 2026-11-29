---
format: aep.planning-md/3
id: story:change-initiative-capacity
kind: story
status: implemented
title: Moves name their initiative and capacity
summary: 'G39: Blocks initiative and capacity, and the moves that name them.'
tags:
- G39
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
scope:
- confidence: cited
  path: blocks/11-composition/change.yaml
- confidence: cited
  path: blocks/6-direction/initiative.yaml
- confidence: cited
  path: blocks/7-resources/capacity.yaml
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T16:11:09Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T16:11:09Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T16:28:26Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Wanted: the moves of a change name the `initiative` that carries them and the `capacity` they
need. Both blocks are on the second-wave list (`design/building-blocks.md:220-222`).

## Acceptance

- `blocks/6-direction/initiative.yaml` and `blocks/7-resources/capacity.yaml` exist and pass the
  layer check; a move names both.
- `task check` passes.
