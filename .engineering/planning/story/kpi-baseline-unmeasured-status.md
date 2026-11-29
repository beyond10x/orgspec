---
format: aep.planning-md/3
id: story:kpi-baseline-unmeasured-status
kind: story
status: implemented
title: Unmeasured baseline and target status on a type KPI
summary: 'G44: baseline unmeasured; status draft, report or enforce, with since.'
tags:
- G44
- gaps-2026-11-29b
relations:
- decomposes: epic:gaps-first-private-description
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T16:51:46Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T16:51:46Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T16:57:55Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Reported by the planning consumer. A target status and a baseline stated without a number
("not measured yet") cannot be written. Wanted: `baseline: unmeasured` and
`status: draft|report|enforce` with `since`.

## Acceptance

- A type KPI with `baseline: unmeasured` and a `status` with `since` is accepted; an unknown
  status is refused.
- `task check` passes.
