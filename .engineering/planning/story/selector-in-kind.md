---
format: aep.planning-md/3
id: story:selector-in-kind
kind: story
status: implemented
title: Selector key in_kind
summary: 'G2: Select a part by the kind of the unit its in names.'
tags:
- G2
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

Stated in `design/organization-types.md` § "Gaps found by a first private type", entry G2. That text is the outcome; it is not repeated here.


## Acceptance

- `design/organization-types.md` documents the addition, and the gap leaves § "Gaps found by a first private type".
- A fixture pair under `crates/orgspec/tests/fixtures/rules/` holds it and breaks it, and the integration test names both.
- `task check` passes.
