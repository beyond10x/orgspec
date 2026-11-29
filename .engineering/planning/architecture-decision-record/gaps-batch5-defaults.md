---
format: aep.planning-md/3
id: architecture-decision-record:gaps-batch5-defaults
kind: architecture-decision-record
status: proposed
title: Defaults taken for batch 5 (group 3)
revision: 1
---
## Context

Batch 5 builds group 3 of the planning consumer's order: G12, G13, G14, G15, G16, G17, G18. Each
needed a choice the gap report did not make. Every choice below is reversible and was taken as the
default without an operator answer.

## Decisions

- D1 (G12) An organization is wound down from Forming, Operating or Suspended; nothing takes it
  back to Operating.
- D2 (G12) A refused dissolve has its own error, `NotWindingDown`, outcome `not-winding-down`
  (was `wrong-state` with `OrganizationStateConflict`): breaking, in the CHANGELOG.
- D3 (G12, G16) Membership, unit and role refuse creation in a suspended or dissolved
  organization, not in one that winds down.
- D4 (G13) `founded_by` is checked to exist only; a retired founder is accepted (`# UNMAPPED:`).
- D5 (G18) `HeldBy` moves to `org.shared.HeldBy` so a position (layer 2) can name it: breaking
  for a consumer that names `org.design.HeldBy`.
- D6 (G18) `org.position` holds `held_by` and changes it with `SetHeldBy`; a holder kind that
  does not fit the current holders is not refused there (`# UNMAPPED:`).
- D7 (G18) A service has its own simulation profile, invented: 10 % of the handling time,
  10 wrong per 1000, 24 h.
- D8 (G18) The rules of `agent-operated` (`held_by: [agent, mixed]`) stay agent-only; a selector
  matches a service only when it names `service`.
- D9 (G14) The address is `org.membership.Address`, a string of the membership block; it
  identifies no entity. Fixtures use `@example.org`.
- D10 (G14) One entity: a membership's `party_id` is optional, also in `MemberJoined`,
  `MembershipEnded` and the views: breaking.
- D11 (G14) The view `MembershipsOfParty` is removed; a filter on the optional `party_id` fails
  in synthesis (ESS-SYNTH-005) or the interpreter. Readers filter `Memberships`: breaking.
- D12 (G14) Joining an address invitation no party redeemed is not refused (ESS-SYNTH-003); the
  KPI `member_without_party` counts it.
- D13 (G14) The accept command is `RedeemInvitation`: synthesis takes the first command by name
  to reach Active, and `AcceptInvitation` sent an unregistered party.
- D14 (G15) An invited membership counts as open; a party may hold open memberships of two
  organizations. A redeemed address invitation is not held to it (ESS-COMMAND-009); the KPI
  `membership_open_twice` counts it.
- D15 (G17) A role name taken twice is counted by the KPI `role_name_taken_twice`, not refused:
  the guard made synthesis reach no drafted role (ESS-SYNTH-004), about 100 scenarios lost. A
  retired role's name is free again.
- D16 (G14-G17) The three new KPIs are `planned`; nothing computes them yet.

## Consequences

A change of any of these is a new decision and a new commit; none removes data.
