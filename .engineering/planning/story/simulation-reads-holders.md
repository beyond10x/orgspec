---
format: aep.planning-md/3
id: story:simulation-reads-holders
kind: story
status: implemented
title: The simulation reads held_by and seats
summary: 'G42: a behaviour profile per holder kind, so a human to agent move shows in the readings.'
tags:
- G42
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

Reported by the planning consumer. The simulation reads only deciders, forums and intervals,
so moving seats from humans to agents changes no reading. Wanted: the simulation reads `held_by`
and `seats`, with a behaviour profile per holder kind (speed, error rate, hours), so a move from
human to agent shows in throughput and latency.

## Acceptance

- Two designs that differ only in `held_by` of the decider give different readings under one
  load and seed; the same seed gives the same bytes.
- The profiles are stated and documented.
- `task check` passes, the test under the 60 s bound.
