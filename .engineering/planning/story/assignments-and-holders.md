---
format: aep.planning-md/3
id: story:assignments-and-holders
kind: story
status: implemented
title: Assignments document and rule form holders
summary: 'G5: orgspec-assignments/1 says who holds which position; a holders rule reads it.'
tags:
- G5
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
scope:
- confidence: inferred
  path: crates/orgspec/src/check.rs
- confidence: inferred
  path: crates/orgspec/src/main.rs
- confidence: inferred
  path: crates/orgspec/src/rules.rs
- confidence: inferred
  path: crates/orgspec/src/types.rs
- confidence: inferred
  path: design/organization-types.md
revision: 10
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T14:19:21Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T14:19:21Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T14:38:27Z", actor: "human:operator", revision: 10, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Stated in `design/organization-types.md` § "Gaps found by a first private type", entry G5 (built; the entry left the list).

Wanted beyond that text: the rule form `holders` takes `each`, `min`, `max` and `distinct_from`.

- A document of format `orgspec-assignments/1` names the design's organization and lists
  assignments: a position part of the design and a holder. A holder is an opaque handle the
  organization chooses; it names no party in this repository.
- `orgspec check --assignments <file> <design>` reads it beside the design.
- Rule form `holders`: for each position matching `each`, the number of distinct holders lies in
  `min`..`max`; with `distinct_from` (a selector), no holder of the position also holds a position
  matching it. This is separation of duties by party, which `separate` (by part) cannot say.
- Without an assignments document a `holders` rule counts nothing and the report says so.

## Acceptance

- A fixture pair holds and breaks a `holders` rule with `min`, `max` and `distinct_from`; the test
  names the violations.
- An assignment that names no position of the design is refused (`unknown_assignment`).
- `orgspec check` without `--assignments` reports every `holders` rule as not read.
- `design/organization-types.md` documents both; G5 leaves § "Gaps".
- `task check` passes.
