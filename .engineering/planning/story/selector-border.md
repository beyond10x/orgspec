---
format: aep.planning-md/3
id: story:selector-border
kind: story
status: implemented
title: Selector key border
summary: 'G3: Select parts by whether the design''s border lists them.'
tags:
- G3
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

Stated in `design/organization-types.md` § "Gaps found by a first private type", entry G3. That text is the outcome; it is not repeated here.

Wanted beyond that text: the key is usable in `forbid` and `value`.

## Acceptance

- `design/organization-types.md` documents the addition, and the gap leaves § "Gaps found by a first private type".
- A fixture pair under `crates/orgspec/tests/fixtures/rules/` holds it and breaks it, and the integration test names both.
- `task check` passes.
