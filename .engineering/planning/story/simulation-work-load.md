---
format: aep.planning-md/3
id: story:simulation-work-load
kind: story
status: implemented
title: orgspec simulate runs a work load through processes (G45)
relations:
- depends_on: story:simulation-reads-holders
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T17:38:03Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T17:38:03Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T18:21:46Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

G45. `orgspec simulate` models decisions only. A design change that adds seats doing work
(delivery, support, onboarding) and deciding nothing changes no reading, so a target design with
more agent-held seats cannot be compared with the current one. Wanted: `simulate` also runs a work
load through the processes of each design, as `design/building-blocks.md` § Simulation describes
under Load, Flow and Capacity.

## Acceptance

- Work items arrive per process (or per unit that owns it), seeded, the same arrivals across
  designs for one seed.
- Each step of a process is handled by a seat of a position that plays the step's role, using that
  holder's profile: speed, error rate (rework) and hours. A step between two positions is a
  hand-off; an item that waits longer than its path's time limit escalates along the path.
- Readings per design, per unit and per role: throughput, backlog at the end, lead time
  (median and p90) and escalation rate. Text output and `--json`.
- Two designs that differ only by 33 added agent seats on the work role give different work
  readings; the decision readings stay the same.
- `task check` passes within its budget; no test over 60 s.
