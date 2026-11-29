---
format: aep.planning-md/3
id: story:scope-outside-relationship
kind: story
status: implemented
title: Scope to one outside relationship
summary: 'G25: An assignment, a decision right or a policy scoped to one relationship.'
tags:
- G25
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T16:29:27Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T16:29:27Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T16:51:35Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Wanted: an assignment, a decision right or a policy can be scoped to one outside relationship.

## Acceptance

- The three blocks take the scope; the checker reads it where it reads `scope` today.
- `task check` passes.
