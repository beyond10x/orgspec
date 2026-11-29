---
format: aep.planning-md/3
id: story:agent-irreversible-delegation-refused
kind: story
status: implemented
title: Agent-operated type refuses delegating an irreversible class to an agent
summary: 'G11: Close the delegation path to an irreversible class in the agent-operated type.'
tags:
- G11
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T17:35:57Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T17:35:57Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T18:45:12Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The agent-operated type forbids an agent-held position to decide an irreversible decision class.
Wanted: the same type refuses a delegation that passes an irreversible class to an agent-held
position, named as its own rule so a design sees which path broke it.

## Acceptance

- `types/agent-operated.yaml` refuses such a delegation by a rule of its own, with a broken design
  under `organizations/broken/` refused for it alone.
- `task check` passes.
