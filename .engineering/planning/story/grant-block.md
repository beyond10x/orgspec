---
format: aep.planning-md/3
id: story:grant-block
kind: story
status: implemented
title: Grant block
summary: 'G20: A grant of an action on a resource to a membership or a position, revoked, reviewed.'
tags:
- G20
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
scope:
- confidence: inferred
  path: AGENTS.md
- confidence: inferred
  path: blocks/0-foundation/shared.yaml
- confidence: inferred
  path: blocks/4-authority/grant.yaml
- confidence: inferred
  path: design/building-blocks.md
- confidence: inferred
  path: kpis/catalogue.yaml
revision: 9
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T14:19:21Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T14:19:21Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T14:38:27Z", actor: "human:operator", revision: 9, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Decision rights cover a decision class in a unit, not an action on a resource. Wanted: a block
`grant`: a membership or a position is granted an action on a resource until revoked; a grant is
revoked before the membership ends; a grant is reviewed periodically.

## Acceptance

- `blocks/4-authority/grant.yaml` (domain `org.grant`): grant, revoke and review commands with
  their events and named errors; a grant names a membership or a position, never a party.
- A grant to a membership that is not active is refused; review of a revoked grant is refused.
- The KPI catalogue holds a count of grants still open after their membership ended.
- `design/building-blocks.md` lists the block; `AGENTS.md` adds `grant` to the blocks that may
  name a membership.
- `task check` passes, the layer check included.
