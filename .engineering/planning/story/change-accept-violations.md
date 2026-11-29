---
format: aep.planning-md/3
id: story:change-accept-violations
kind: story
status: implemented
title: orgspec change orders moves over accepted violations
summary: 'G41: --accept <violations file>; no step adds a violation beyond them.'
tags:
- G41
- gaps-2026-11-29b
relations:
- decomposes: epic:gaps-first-private-description
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T16:31:20Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T16:31:20Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T16:44:39Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Reported by the planning consumer after using orgspec 0.2.0 on a design. `orgspec change`
refuses when the first design breaks any rule ("the first design breaks N rule(s)"). A real design
carries accepted violations. Wanted: `--accept <violations file>`, so the moves are ordered as long
as no step adds a violation beyond the accepted ones.

## Acceptance

- A fixture pair whose first design breaks a rule: ordered with `--accept`, refused without it.
- A step that adds a violation beyond the accepted ones blocks and is named.
- `task check` passes.
