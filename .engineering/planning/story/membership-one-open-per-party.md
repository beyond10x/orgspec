---
format: aep.planning-md/3
id: story:membership-one-open-per-party
kind: story
status: draft
title: One open membership per party and organization
summary: 'G15: Refuse a second open membership of one party in one organization.'
tags:
- G15
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
revision: 1
---
## Outcome

Wanted: a second membership of one party in one organization, while the first is not ended, is
refused.

## Acceptance

- `blocks/3-people/membership.yaml` refuses it with a named error, or carries an `# UNMAPPED:`
  comment naming the ESS code and what holds it instead.
- `task check` passes.
