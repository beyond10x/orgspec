---
format: aep.planning-md/3
id: architecture-decision-record:gaps-batch3-defaults
kind: architecture-decision-record
status: proposed
title: Defaults taken in gaps batch 3 (G3, G4, G10, G39)
revision: 1
---
## Context

Batch 3 of `epic:gaps-first-private-description` builds G3, G4, G10 and G39, group 1 of the
order the planning consumer gave. Each needed a choice the gap report did not make. Every choice
below is reversible and was taken as the default without an operator answer.

## Decisions

- D1 (G3) `border: true` selects the parts the design's top-level `border` list names; `false`
  those it does not. A part has no border field of its own.
- D2 (G3) A `border` value other than true or false is a read error (exit 2).
- D3 (G4) The form is `steps` with keys `each`, `first`, `then`.
- D4 (G4) A step matcher takes `activity`, `role` (the role part's name) and `role_kind`; another
  key is `unknown_key`, an undeclared role kind `unknown_kind`, an activity outside the list a
  read error.
- D5 (G4) `steps` checks only processes with a matching `then` step; there is no `required` key.
- D6 (G3, G4) No public type uses `border` or `steps`, so no broken design is added for them.
- D7 (G10) An exception naming no type rule or no subject is refused by the structural rule
  `unknown_exception` (a gate), with `organizations/broken/unknown_exception.yaml`.
- D8 (G10) A subject is a part, a link written `from->to:carries`, or the organization; without
  links a `forbid` violation could not be excepted.
- D9 (G10) A structural rule cannot be excepted.
- D10 (G10) An exception holds on its expiry day and counts as none from the next day.
- D11 (G10) An excepted violation does not count in its rule's KPI; it is listed under `excepted`.
- D12 (G10) The summary line adds ", N excepted" only when N > 0; `--json` always has `excepted`.
- D13 (G10) `--today` defaults to the system clock in UTC, with no new dependency.
- D14 (G10) A badly shaped exception (missing or unknown key, impossible date) is a read error.
- D15 (G10) `orgspec change` applies exceptions and takes `--today`, so a design `check` passes
  only through an exception is not reported as blocked. Exceptions are carried from the first
  revision; a change of exceptions alone is no move.
- D16 (G39) A capacity belongs to a position, never a membership, so `capacity` stays out of
  `OVER_PARTY` and can carry KPIs.
- D17 (G39) Over-allocation is refused on a running total the allocating command states, as for
  budget spend (no arithmetic in an ESS 0.99.2 guard); that the total equals the sum is
  `# UNMAPPED:` and counted by the gate KPI `capacity_over_allocated`.
- D18 (G39) An initiative's budget is its own amount, not a link to `org.budget` (layer 7 lies
  above layer 6).
- D19 (G39) Re-budgeting sets amount and period together; a later end is a re-budget.
- D20 (G39) Initiative and capacity sit on the move, both optional; a capacity comes with
  `needs_hours` (whole hours, at least 1) and hours with a capacity.
- D21 (G39) An allocation without an initiative counts as running work.
- D22 (G39) Opening an initiative requires a Committed goal; that the goal belongs to the same
  organization is `# UNMAPPED:`, as in the goal block.
- D23 (G39) Initiative and capacity are no design parts; `orgspec change` does not fill the new
  move fields.

## Consequences

A change of any of these is a new decision and a new commit; none removes data.
