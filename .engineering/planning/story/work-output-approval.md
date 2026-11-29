---
format: aep.planning-md/3
id: story:work-output-approval
kind: story
status: active
title: Approve an output before it leaves
summary: 'G26: Approval voided when the output changes.'
tags:
- G26
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T17:35:57Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T17:35:57Z", actor: "human:operator", revision: 3}
---
## Outcome

Wanted: an output is approved before it leaves the organization, and a change of the output voids
the approval.

## Acceptance

- `blocks/8-work/work.yaml` refuses sending an unapproved output and voids an approval on change.
- `task check` passes.
