---
format: aep.planning-md/3
id: story:rule-form-steps
kind: story
status: implemented
title: Rule form steps
summary: 'G4: Require one step of a process before another.'
tags:
- G4
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
scope:
- confidence: cited
  path: crates/orgspec/src/rules.rs
- confidence: cited
  path: crates/orgspec/src/types.rs
revision: 6
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T16:11:09Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-29T16:11:09Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-29T16:28:26Z", actor: "human:operator", revision: 6, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Stated in `design/organization-types.md` § "Gaps found by a first private type", entry G4. That text is the outcome; it is not repeated here.

Wanted beyond that text: per matched process, a step of a given `activity` and role selector comes before another.

## Acceptance

- `design/organization-types.md` documents the addition, and the gap leaves § "Gaps found by a first private type".
- A fixture pair under `crates/orgspec/tests/fixtures/rules/` holds it and breaks it, and the integration test names both.
- `task check` passes.
