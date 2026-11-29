---
format: aep.planning-md/3
id: story:agent-escalation-ends-at-human
kind: story
status: implemented
title: Agent escalation chain ends at a human seat
summary: 'G9: A type rule follows escalates from an agent seat to its end.'
tags:
- G9
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
scope:
- confidence: inferred
  path: crates/orgspec/src/rules.rs
- confidence: inferred
  path: crates/orgspec/src/types.rs
- confidence: inferred
  path: organizations/broken
- confidence: inferred
  path: types/agent-operated.yaml
revision: 9
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T14:19:21Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T14:19:21Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T14:38:27Z", actor: "human:operator", revision: 9, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The type rule `agent_position_escalates` (`types/agent-operated.yaml`) checks that an agent-held
position has one `escalates` link. Nothing checks where the chain of `escalates` links ends: it
can run from agent seat to agent seat and stop at an agent seat that decides a class.

Wanted: a rule form that follows a link from each selected part to the ends of its chains, and
a rule of the agent-operated type that every `escalates` chain from an agent-held position ends at
a position held by humans.

## Acceptance

- Rule form `chain` (`each`, `carries`, `ends`): a chain that closes a cycle, or a chain end that
  does not match `ends`, is a violation. A part with no outgoing link starts no chain; a `links`
  rule with `min: 1` requires one.
- `types/agent-operated.yaml` declares `agent_escalation_ends_at_human`; every example design of
  that type passes it.
- `organizations/broken/agent_escalation_ends_at_human.yaml` is refused for that rule alone.
- A fixture pair under `crates/orgspec/tests/fixtures/rules/` holds and breaks the form.
- `task check` passes.
