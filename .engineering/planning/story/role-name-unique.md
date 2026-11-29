---
format: aep.planning-md/3
id: story:role-name-unique
kind: story
status: draft
title: Role name unique in an organization
summary: 'G17: Refuse a role name already taken in the organization.'
tags:
- G17
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
revision: 1
---
## Outcome

Wanted: creating a role whose name another role of the same organization has is refused.

## Acceptance

- `blocks/2-structure/role.yaml` refuses it with a named error, or carries an `# UNMAPPED:`
  comment naming the ESS code and what holds it instead.
- `task check` passes.
