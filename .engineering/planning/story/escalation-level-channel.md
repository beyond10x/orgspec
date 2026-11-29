---
format: aep.planning-md/3
id: story:escalation-level-channel
kind: story
status: implemented
title: Escalation level names a channel
summary: 'G28: A level names a channel; a seat may be contacted again later.'
tags:
- G28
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

Wanted: an escalation level names a channel, and the same seat may appear again at a later level.

## Acceptance

- `blocks/9-coordination/escalation.yaml` holds both; the design format reads `via` on an
  `escalates` link.
- `task check` passes.
