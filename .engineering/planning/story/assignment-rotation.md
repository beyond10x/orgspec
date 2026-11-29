---
format: aep.planning-md/3
id: story:assignment-rotation
kind: story
status: implemented
title: Assignment rotation
summary: 'G19: A pool of members, a period, an order and an acknowledged handover.'
tags:
- G19
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T16:29:27Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T16:29:27Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T16:51:35Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Wanted: a rotation of an assignment: a pool of members, a period, an order, and a handover the
next holder acknowledges.

## Acceptance

- `blocks/3-people/assignment.yaml` (or a domain beside it) holds the rotation and the handover;
  an unacknowledged handover is visible in a view.
- `task check` passes.
