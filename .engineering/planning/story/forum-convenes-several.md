---
format: aep.planning-md/3
id: story:forum-convenes-several
kind: story
status: implemented
title: A forum convenes several parts
summary: 'G6: convenes takes the organization or a list, and such a forum is reached.'
tags:
- G6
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

Stated in `design/organization-types.md` § "Gaps found by a first private type", entry G6. That text is the outcome; it is not repeated here.

Wanted beyond that text: the checker accepts the organization or a list of parts in `convenes` (the block already allows a list), and a forum with `convenes` counts as reached.

## Acceptance

- `design/organization-types.md` documents the addition, and the gap leaves § "Gaps found by a first private type".
- A fixture pair under `crates/orgspec/tests/fixtures/rules/` holds it and breaks it, and the integration test names both.
- `task check` passes.
