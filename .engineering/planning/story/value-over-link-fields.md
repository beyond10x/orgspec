---
format: aep.planning-md/3
id: story:value-over-link-fields
kind: story
status: draft
title: Rule form value over link fields
summary: 'G7: A value rule reads after, limit and mode of the links it selects.'
tags:
- G7
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
revision: 1
---
## Outcome

Stated in `design/organization-types.md:354` (G7, § "Gaps found by a first private type"). That text is the outcome; it is not repeated here.
Wanted beyond that text: `value` takes a link selector (`carries`, `from`, `to`) and reads `after`, `limit`, `mode`.

## Acceptance

- `design/organization-types.md` documents the addition, and the gap leaves § "Gaps found by a first private type".
- A fixture pair under `crates/orgspec/tests/fixtures/rules/` holds it and breaks it, and the integration test names both.
- `task check` passes.
