---
format: aep.planning-md/3
id: story:organization-founded-by
kind: story
status: implemented
title: Organization founded_by
summary: 'G13: An optional field naming the party that asked for the founding.'
tags:
- G13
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

Wanted: an optional `founded_by` on an organization, the party that asked for the founding.

## Acceptance

- `blocks/1-party/organization.yaml` has the optional field on the entity and on the founding
  command and event.
- `task check` passes.
