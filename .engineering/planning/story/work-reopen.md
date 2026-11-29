---
format: aep.planning-md/3
id: story:work-reopen
kind: story
status: implemented
title: Reopen a finished work item
summary: 'G27: A finished work item can be reopened.'
tags:
- G27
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

Wanted: a finished work item can be reopened, with its event.

## Acceptance

- `blocks/8-work/work.yaml` has the transition and the event; a scenario shows it.
- `task check` passes.
