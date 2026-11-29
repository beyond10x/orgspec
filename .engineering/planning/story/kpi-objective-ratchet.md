---
format: aep.planning-md/3
id: story:kpi-objective-ratchet
kind: story
status: implemented
title: KPI objective with window, target, ratchet and mode
summary: 'G36: Window, aggregation, minimum samples, target, baseline ratchet, mode and links between KPIs.'
tags:
- G36
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
scope:
- confidence: inferred
  path: blocks/12-evaluation/kpi.yaml
- confidence: inferred
  path: crates/orgspec/src/types.rs
- confidence: inferred
  path: crates/orgspec/src/typeset.rs
- confidence: inferred
  path: design/organization-types.md
revision: 8
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T14:19:21Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T14:19:21Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T14:38:27Z", actor: "human:operator", revision: 8, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A KPI has a unit, a block and a direction. Wanted: how it is read and held:

- a window, an aggregation and a minimum number of samples;
- a target with an operator, and the status the target has;
- a baseline that may only move in the KPI's direction, within a tolerance;
- a mode, report or enforce, with the date enforcing starts and the forum that reviews it;
- input and guardrail links between KPIs.

## Acceptance

- `blocks/12-evaluation/kpi.yaml` holds an objective per KPI with these fields; a baseline moved
  against the KPI's direction past its tolerance is refused with a named error; enforce mode
  without a reviewing forum is refused.
- KPI links (input, guardrail) are rows of `org.kpi`; a link of a KPI to itself is refused.
- The type format accepts `window`, `aggregation`, `min_samples`, `operator`, `inputs` and
  `guardrails` on a KPI; a link to a KPI the set does not declare is refused (`unknown_kpi`).
- `task check` passes.
