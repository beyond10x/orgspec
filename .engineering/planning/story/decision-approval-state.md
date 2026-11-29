---
format: aep.planning-md/3
id: story:decision-approval-state
kind: story
status: implemented
title: Approval state on a decision record
summary: 'G22: A decision record can wait for and receive a sign-off.'
tags:
- G22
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

Wanted: an approval or sign-off state on a decision record.

## Acceptance

- `blocks/4-authority/decision.yaml` has the state, the command that approves and the refusal of
  an approval by a position without the right.
- `task check` passes.
