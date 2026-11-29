---
format: aep.planning-md/3
id: story:agent-irreversible-delegation-refused
kind: story
status: draft
title: Agent-operated type refuses delegating an irreversible class to an agent
summary: 'G11: Close the delegation path to an irreversible class in the agent-operated type.'
tags:
- G11
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
revision: 1
---
## Outcome

The agent-operated type forbids an agent-held position to decide an irreversible decision class.
Wanted: the same type refuses a delegation that passes an irreversible class to an agent-held
position, named as its own rule so a design sees which path broke it.

## Acceptance

- `types/agent-operated.yaml` refuses such a delegation by a rule of its own, with a broken design
  under `organizations/broken/` refused for it alone.
- `task check` passes.
