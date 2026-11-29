---
format: aep.planning-md/3
id: story:membership-invitation-by-address
kind: story
status: draft
title: Invite an address that is not yet a party
summary: 'G14: Bind the party to the membership when the invitation is accepted.'
tags:
- G14
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
revision: 1
---
## Outcome

A membership names a party from its start. Wanted: an invitation to an address that is not a
party yet; the party is bound when the invitation is accepted.

## Acceptance

- `blocks/3-people/membership.yaml` invites an address and binds a party on acceptance; accepting
  twice is refused with a named error.
- A scenario shows invite, accept and the refused second accept.
- `task check` passes.
