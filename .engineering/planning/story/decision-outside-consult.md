---
format: aep.planning-md/3
id: story:decision-outside-consult
kind: story
status: active
title: Consult an outside party; seats held by an outside organization
summary: 'G24: A decision may consult an outside party, and a seat may be held from outside.'
tags:
- G24
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T17:35:57Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T17:35:57Z", actor: "human:operator", revision: 3}
---
## Outcome

Wanted: a decision consults a party outside the organization; a seat is marked as held by an
outside organization.

## Acceptance

- The decision block records the consultation; the position or design format marks the seat.
- `task check` passes.
