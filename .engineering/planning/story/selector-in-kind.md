---
format: aep.planning-md/3
id: story:selector-in-kind
kind: story
status: draft
title: Selector key in_kind
summary: 'G2: Select a part by the kind of the unit its in names.'
tags:
- G2
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
revision: 1
---
## Outcome

Stated in `design/organization-types.md:346` (G2, § "Gaps found by a first private type"). That text is the outcome; it is not repeated here.

## Acceptance

- `design/organization-types.md` documents the addition, and the gap leaves § "Gaps found by a first private type".
- A fixture pair under `crates/orgspec/tests/fixtures/rules/` holds it and breaks it, and the integration test names both.
- `task check` passes.
