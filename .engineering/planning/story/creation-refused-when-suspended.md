---
format: aep.planning-md/3
id: story:creation-refused-when-suspended
kind: story
status: implemented
title: No new membership, unit or role in a suspended organization
summary: 'G16: Refuse creation in a suspended organization, not only a dissolved one.'
tags:
- G16
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T16:56:53Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T16:56:53Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T17:30:51Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Membership, unit and role refuse creation in a dissolved organization. Wanted: the same refusal in
a suspended organization.

## Acceptance

- The three blocks refuse it with a named error; one scenario per block shows it.
- `task check` passes.
