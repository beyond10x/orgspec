---
format: aep.planning-md/3
id: story:kpi-direction-none-beside
kind: story
status: implemented
title: KPI direction none and beside
summary: 'G8: A type KPI may have no direction and name the KPI it is read beside.'
tags:
- G8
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

Stated in `design/organization-types.md` § "Gaps found by a first private type", entry G8. That text is the outcome; it is not repeated here.

Wanted beyond that text: `direction: none` in the type format (the block already has `Ignore`), and `beside: <kpi id>` for a measure read only next to another.

## Acceptance

- `design/organization-types.md` documents the addition, and the gap leaves § "Gaps found by a first private type".
- A fixture pair under `crates/orgspec/tests/fixtures/rules/` holds it and breaks it, and the integration test names both.
- `task check` passes.
