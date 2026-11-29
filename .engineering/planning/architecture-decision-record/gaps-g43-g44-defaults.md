---
format: aep.planning-md/3
id: architecture-decision-record:gaps-g43-g44-defaults
kind: architecture-decision-record
status: proposed
title: Defaults taken for G43 and G44
revision: 1
---
## Context

G43 and G44 were reported by the planning consumer after using orgspec 0.2.0 and come right
after group 2. Each needed a choice the report did not make. Every choice below is reversible
and was taken as the default without an operator answer.

## Decisions

- D1 (G43) A KPI owner that selects no position is the structural rule `kpi_without_owner`.
- D2 (G43) An owner without `block` means `block: position`; another block makes the type
  unreadable.
- D3 (G43) An owner may match several positions; all are listed. Exactly one is not required.
- D4 (G43) The report always has `owners` (KPI id to matching positions).
- D5 (G43) `open-source-project` names the maintainer as owner of
  `contributions_accepted_share`; `organizations/broken/kpi_without_owner.yaml` breaks it.
- D6 (G44) `mode`/`enforce_from` are the plan, `status`/`since` the stage now; they must agree
  (enforce with mode report, enforce before enforce_from, draft or report after enforce_from
  are refused).
- D7 (G44) `status` and `since` need each other; an unknown status makes the type unreadable.
- D8 (G44) `baseline: unmeasured` is refused with `tolerance` and with `status: enforce`; it
  still needs `direction: higher` or `lower`.
- D9 (G44) `enforce_from` must be a calendar date (was any NNNN-NN-NN).
- D10 (G44) `org.kpi` does not mirror the stage and the unmeasured baseline yet.

## Consequences

A change of any of these is a new decision and a new commit; none removes data.
