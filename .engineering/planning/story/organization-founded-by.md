---
format: aep.planning-md/3
id: story:organization-founded-by
kind: story
status: draft
title: Organization founded_by
summary: 'G13: An optional field naming the party that asked for the founding.'
tags:
- G13
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
revision: 1
---
## Outcome

Wanted: an optional `founded_by` on an organization, the party that asked for the founding.

## Acceptance

- `blocks/1-party/organization.yaml` has the optional field on the entity and on the founding
  command and event.
- `task check` passes.
