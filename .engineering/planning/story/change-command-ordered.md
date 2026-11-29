---
format: aep.planning-md/3
id: story:change-command-ordered
kind: story
status: implemented
title: orgspec change prints an order of valid steps
summary: 'G38: Every intermediate design passes orgspec check, or the blocking rule is named.'
tags:
- G38
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
scope:
- confidence: cited
  path: crates/orgspec/src/change.rs
- confidence: cited
  path: crates/orgspec/src/main.rs
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T15:10:48Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T15:10:48Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T15:32:33Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Wanted: `orgspec change <from.yaml> <to.yaml>` prints the moves of the change block in an order
in which every intermediate design passes `orgspec check` under its type. Where no order exists,
it names the rule that blocks it.

## Acceptance

- A fixture pair with an order and one without; the second names the blocking rule.
- The command's run time is bounded and stated for the largest example design.
- `task check` passes.
