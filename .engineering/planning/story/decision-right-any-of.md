---
format: aep.planning-md/3
id: story:decision-right-any-of
kind: story
status: active
title: Decision right held by any one of several positions
summary: 'G21: One right, several positions, any one of them may decide.'
tags:
- G21
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T17:35:57Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T17:35:57Z", actor: "human:operator", revision: 3}
---
## Outcome

Wanted: a decision right whose decider is any one of several positions.

## Acceptance

- `blocks/4-authority/decision.yaml` and the design format express it; the checker counts such a
  right as one decider of the class.
- `task check` passes.
