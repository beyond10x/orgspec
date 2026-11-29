---
format: aep.planning-md/3
id: story:change-block
kind: story
status: draft
title: 'Change block: moves between two design revisions'
summary: 'G37: A typed list of moves between two revisions, derived from the two documents.'
tags:
- G37
- gaps-2026-11-29
relations:
- decomposes: epic:gaps-first-private-description
revision: 1
---
## Outcome

`design/building-blocks.md:225` lists `change` for the second wave: a reorganization as the moves
between two design revisions. Wanted: a typed list of moves (add, remove, re-home, re-link a part
or a link, change `held_by` from human to agent) derived from two design documents.

## Acceptance

- `blocks/11-composition/change.yaml` declares the moves.
- The checker derives the list from two documents; applying it to the first gives the second.
- `task check` passes.
