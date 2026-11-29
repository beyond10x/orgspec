---
format: aep.planning-md/3
id: story:value-over-link-fields
kind: story
status: implemented
title: Rule form value over link fields
summary: 'G7: A value rule reads after, limit and mode of the links it selects.'
tags:
- G7
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T16:29:27Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-29T16:29:27Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-29T16:51:35Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Stated in `design/organization-types.md` § "Gaps found by a first private type", entry G7. That text is the outcome; it is not repeated here.

Wanted beyond that text: `value` takes a link selector (`carries`, `from`, `to`) and reads `after`, `limit`, `mode`.

## Acceptance

- `design/organization-types.md` documents the addition, and the gap leaves § "Gaps found by a first private type".
- A fixture pair under `crates/orgspec/tests/fixtures/rules/` holds it and breaks it, and the integration test names both.
- `task check` passes.
