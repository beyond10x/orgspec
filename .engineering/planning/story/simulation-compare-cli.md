---
format: aep.planning-md/3
id: story:simulation-compare-cli
kind: story
status: implemented
title: Compare designs under one load on the command line
summary: 'G40: Run the simulation on two or more designs and print KPI readings side by side.'
tags:
- G40
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
scope:
- confidence: cited
  path: crates/orgspec-sim
- confidence: cited
  path: crates/orgspec/src/main.rs
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T15:10:48Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T15:10:48Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T15:32:33Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The example pages run the decision-queue model of `crates/orgspec-sim/` in the browser only.
Wanted: a command that runs it on two or more designs (current, each intermediate step, target)
under one load and prints the KPI readings side by side.

## Acceptance

- The command prints one column per design and one row per KPI; one seed gives the same bytes.
- `task check` passes, with the command's test under the 60 s bound.
