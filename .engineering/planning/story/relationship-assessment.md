---
format: aep.planning-md/3
id: story:relationship-assessment
kind: story
status: active
title: Relationship assessment
summary: 'G33: An assessment event (healthy, at risk, unhappy) with evidence.'
tags:
- G33
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T17:35:57Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T17:35:57Z", actor: "human:operator", revision: 3}
---
## Outcome

Wanted: an assessment of a relationship (healthy, at risk, unhappy) recorded as an event with its
evidence.

## Acceptance

- `blocks/5-value/relationship.yaml` has the command, the event and a view of the latest
  assessment.
- `task check` passes.
