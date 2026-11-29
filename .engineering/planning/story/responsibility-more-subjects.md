---
format: aep.planning-md/3
id: story:responsibility-more-subjects
kind: story
status: implemented
title: Responsibility for forum, channel, escalation path, decision class and KPI
summary: 'G32: A position answers for these, as for an offering or an asset.'
tags:
- G32
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
scope:
- confidence: inferred
  path: blocks/10-control/responsibility.yaml
- confidence: inferred
  path: blocks/12-evaluation/kpi.yaml
- confidence: inferred
  path: crates/orgspec/src/blocks.rs
- confidence: inferred
  path: crates/orgspec/src/structure.rs
revision: 8
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T14:19:21Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T14:19:21Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T14:38:27Z", actor: "human:operator", revision: 8, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

`org.responsibility` names offerings, assets, goals, processes, policies, budgets, agreements,
relationships, risks, obligations and units. Wanted: a position answers for a forum, a channel, an
escalation path, a decision class or a KPI.

## Acceptance

- `org.responsibility.Subject` gains forum, channel, escalation path and decision class.
- A KPI's accountable position is a row of `org.kpi`, keyed by the KPI: responsibility is layer
  10 and kpi layer 12, so the edge is turned around.
- In a design, an `accountable` link may end at a forum, a channel or a decision class; two such
  links to one of them are refused (`subject_with_two_accountables`); none is not refused, so a
  type requires one with a `links` rule.
- `task check` passes, the layer check included.
