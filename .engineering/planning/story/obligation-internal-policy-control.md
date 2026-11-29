---
format: aep.planning-md/3
id: story:obligation-internal-policy-control
kind: story
status: implemented
title: Control for an internal policy
summary: 'G35: A control meets an internal policy, not only an external obligation.'
tags:
- G35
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

Wanted: a control can meet an internal policy, not only an external obligation.

## Acceptance

- `blocks/10-control/obligation.yaml` (or policy) holds the control and its evidence for a policy.
- `task check` passes.
