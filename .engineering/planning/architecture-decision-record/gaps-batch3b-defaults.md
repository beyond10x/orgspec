---
format: aep.planning-md/3
id: architecture-decision-record:gaps-batch3b-defaults
kind: architecture-decision-record
status: proposed
title: Defaults taken in gaps batch 3b (G41, G42)
revision: 1
---
## Context

Batch 3b builds G41 and G42, which the planning consumer reported after using orgspec 0.2.0 on a
design and put before group 2. Each needed a choice the report did not make. Every choice below is
reversible and was taken as the default without an operator answer.

## Decisions

- D1 (G41) The `--accept` file is what `orgspec check --json` prints, the whole list or one entry;
  only entries of the design's organization are read, and of each violation only `rule` and
  `subject`. A file that is no such JSON, or has no entry for the organization, exits 2.
- D2 (G41) A violation is accepted when rule and subject match; the message text is ignored.
- D3 (G41) The accepted set only shrinks: a violation the first design does not break is dropped,
  and one a step removed may not come back later. The search keeps steps and the set left.
- D4 (G41) Exceptions valid on `--today` are removed first; only the rest is held to the set.
- D5 (G41) An order prints one `kept:` line per accepted violation the last design still breaks;
  `--json` gains `accepted` and `kept`.
- D6 (G41) `change::plan` keeps its signature and calls `plan_accepting` with an empty set.
- D7 (G42) Profiles, invented, one place (`crates/orgspec-sim/src/lib.rs`): human 100 % of the
  handling time, 50 wrong per 1000, 8 h from 09:00; agent 25 %, 100 per 1000, 24 h; mixed 50 %,
  20 per 1000, 12 h from 07:00.
- D8 (G42) A wrong decision is queued again and counted as `reworked`; its latency runs from the
  first arrival. A running counter, not a random draw, picks the wrong ones, so arrivals stay the
  same across designs.
- D9 (G42) A seat works only within its hours and resumes the next day.
- D10 (G42) No flag or file overrides the profiles.
- D11 (G42) A decider without `held_by`, or a unit, is one human seat. `agent_share` and the
  decision `mode` are not read; a mixed position uses the mixed profile on every seat.
- D12 (G42) The example pages and the wasm exports keep their signatures and run one seat that is
  always present and never wrong; the pages and `orgspec simulate` read differently until
  story:example-pages-read-holders.
- D13 (G42) `routes.rs` gains two optional fields on `Part` (`held_by`, `seats`); `DecisionRoute`
  is unchanged.
- D14 (G42) The tests compare JSON numbers exactly with the `serde_json` feature
  `float_roundtrip` as a dev-dependency.

## Consequences

A change of any of these is a new decision and a new commit; none removes data.
