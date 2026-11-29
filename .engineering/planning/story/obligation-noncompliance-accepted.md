---
format: aep.planning-md/3
id: story:obligation-noncompliance-accepted
kind: story
status: implemented
title: 'Obligation outcome: not complying, consequence accepted'
summary: 'G34: Record a decision not to comply with its accepted consequence.'
tags:
- G34
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T17:35:57Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T17:35:57Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T18:45:13Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Wanted: an obligation outcome "decided not to comply, consequence accepted", naming the decision.

## Acceptance

- `blocks/10-control/obligation.yaml` has the outcome and refuses it without a decision.
- `task check` passes.
