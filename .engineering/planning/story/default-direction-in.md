---
format: aep.planning-md/3
id: story:default-direction-in
kind: story
status: draft
title: Defaults add links in either direction
summary: 'G1: A default with direction: in adds the link to the selected part.'
tags:
- G1
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
revision: 2
---
## Outcome

Stated in `design/organization-types.md` § "Gaps found by a first private type", entry G1. That text is the outcome; it is not repeated here.


## Acceptance

- `design/organization-types.md` documents the addition, and the gap leaves § "Gaps found by a first private type".
- A fixture pair under `crates/orgspec/tests/fixtures/rules/` holds it and breaks it, and the integration test names both.
- `task check` passes.
