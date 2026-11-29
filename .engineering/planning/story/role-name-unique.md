---
format: aep.planning-md/3
id: story:role-name-unique
kind: story
status: implemented
title: Role name unique in an organization
summary: 'G17: Refuse a role name already taken in the organization.'
tags:
- G17
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T16:56:53Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T16:56:53Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T17:30:51Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Wanted: creating a role whose name another role of the same organization has is refused.

## Acceptance

- `blocks/2-structure/role.yaml` refuses it with a named error, or carries an `# UNMAPPED:`
  comment naming the ESS code and what holds it instead.
- `task check` passes.
