---
format: aep.planning-md/3
id: story:kpi-over-party-agrees
kind: story
status: draft
title: kpi_over_party and the KPI catalogue agree
summary: The type refusal reads a KPI's block, the catalogue holds 12 KPIs over party, membership, assignment and competence blocks.
tags:
- review-2026-11-29
revision: 1
---
## Outcome

The type check refusal `kpi_over_party` and the public KPI catalogue agree on which KPIs may be
read over the blocks that name a party.

`kpi_over_party` (`crates/orgspec/src/typeset.rs:745`, `design/organization-types.md:200`)
refuses a type KPI whose `block` is `party`, `membership`, `assignment` or `competence`
(`blocks::OVER_PARTY`). `kpis/catalogue.yaml` holds 12 KPIs with exactly those blocks, and
`scripts/check-kpis.sh` checks their `over` field, never their `block`. AGENTS.md: "A KPI is
read over a position, a role or a unit, never over a party."

## Acceptance

- One rule decides it: either `kpi_over_party` reads `over` as the catalogue does, or the
  catalogue's 12 KPIs move to a block that names no party.
- `scripts/check-kpis.sh` refuses a catalogue KPI that `kpi_over_party` would refuse in a type,
  and a negative fixture shows it.
- `task check` passes.
