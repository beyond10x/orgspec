---
format: aep.planning-md/3
id: story:type-rule-exception
kind: story
status: implemented
title: Dated exception from a type rule
summary: 'G10: An exception names a rule, a subject, a reason and an expiry.'
tags:
- G10
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
scope:
- confidence: cited
  path: crates/orgspec/src/check.rs
- confidence: cited
  path: crates/orgspec/src/design.rs
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T16:11:09Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T16:11:09Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T16:28:26Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A design that breaks a type rule on purpose, for a while, has no way to say so. Wanted: a dated
exception from a type rule: the rule id, the subject, the reason and the expiry. An exception
that has expired counts as no exception.

## Acceptance

- A design may list exceptions; a violation covered by one that has not expired is reported as
  excepted and is not gated.
- An exception that names no rule of the design's types, or no part, is refused.
- `task check` passes.
