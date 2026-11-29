---
format: aep.planning-md/3
id: story:organization-winding-down
kind: story
status: implemented
title: Organization winding-down state
summary: 'G12: A winding-down state with its command and event; dissolve only from it.'
tags:
- G12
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

`org.organization` allows dissolve from any state. Wanted: a winding-down state, entered by a
command that emits an event, and dissolve allowed only from it.

## Acceptance

- `blocks/1-party/organization.yaml` has the state, the command and the event; dissolve from
  another state is refused with a named error.
- A scenario under `blocks/scenarios/` shows both.
- `task check` passes.
