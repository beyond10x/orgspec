---
format: aep.planning-md/3
id: story:escalation-outside-level
kind: story
status: implemented
title: Escalation level outside the organization
summary: 'G29: A level may be a party outside the organization.'
tags:
- G29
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

Wanted: an escalation level may be a party outside the organization.

## Acceptance

- `blocks/9-coordination/escalation.yaml` holds it; `escalation_dead_end` treats it as an end.
- `task check` passes.
