---
format: aep.planning-md/3
id: story:rule-form-steps
kind: story
status: draft
title: Rule form steps
summary: 'G4: Require one step of a process before another.'
tags:
- G4
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
revision: 2
---
## Outcome

Stated in `design/organization-types.md` § "Gaps found by a first private type", entry G4. That text is the outcome; it is not repeated here.

Wanted beyond that text: per matched process, a step of a given `activity` and role selector comes before another.

## Acceptance

- `design/organization-types.md` documents the addition, and the gap leaves § "Gaps found by a first private type".
- A fixture pair under `crates/orgspec/tests/fixtures/rules/` holds it and breaks it, and the integration test names both.
- `task check` passes.
