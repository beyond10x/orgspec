---
format: aep.planning-md/3
id: story:decision-approval-state
kind: story
status: draft
title: Approval state on a decision record
summary: 'G22: A decision record can wait for and receive a sign-off.'
tags:
- G22
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
revision: 1
---
## Outcome

Wanted: an approval or sign-off state on a decision record.

## Acceptance

- `blocks/4-authority/decision.yaml` has the state, the command that approves and the refusal of
  an approval by a position without the right.
- `task check` passes.
