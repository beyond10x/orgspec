---
format: aep.planning-md/3
id: story:escalation-outside-request-reopen
kind: story
status: implemented
title: Escalation raised from outside, reopened, current holder
summary: 'G30: Raised by an outside request, reopened, and a level of whoever holds the item.'
tags:
- G30
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T17:35:57Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T17:35:57Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T18:45:13Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Wanted: an escalation raised by an outside party's request; an escalation reopened; and a level
"whoever holds the item now".

## Acceptance

- `blocks/9-coordination/escalation.yaml` holds the three; a scenario shows a reopen.
- `task check` passes.
