---
format: aep.planning-md/3
id: story:kpi-owner-selector
kind: story
status: draft
title: A type KPI names its owner
summary: 'G43: an owner selector on a type KPI.'
tags:
- G43
- gaps-2026-11-29b
relations:
- decomposes: epic:gaps-first-private-description
revision: 1
---
## Outcome

Reported by the planning consumer. Neither a design nor a type can name the position that
owns a KPI. G32 lets a position answer for a KPI part, but type KPIs are not parts. Wanted: an
`owner` selector on a type KPI, or KPI parts in a design.

## Acceptance

- A type KPI names its owner; a design where the owner selects no position is refused.
- `task check` passes.
