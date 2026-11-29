---
format: aep.planning-md/3
id: story:blocks-docs-checker-agree
kind: story
status: draft
title: Blocks, design document and checker name the same values
summary: Channel form, unit basis, attribution, obligation source and cycle rules differ between blocks, building-blocks.md and the checker; 79 of 122 UNMAPPED comments carry no ESS code.
tags:
- review-2026-11-29
revision: 1
---
## Outcome

The blocks, `design/building-blocks.md` and the checker name the same values, and every
`# UNMAPPED:` comment says which ESS limit it works around.

Found on 2026-11-29:

- Channel form: `blocks/9-coordination/channel.yaml:19` has Direct, Group, Broadcast, Queue,
  Board; `crates/orgspec/src/blocks.rs:213` and `building-blocks.md:370` have direct,
  broadcast, queue, record.
- Unit basis `Mixed` (`unit.yaml:24`), attribution `Asserted` (`shared.yaml:106`) and the
  obligation source union Relationship|Named (`obligation.yaml:15`) are missing from
  `building-blocks.md` or the checker.
- `building-blocks.md:235` says a guard refuses a reporting line that closes a cycle;
  `position.yaml:264` refuses only a position reporting to itself.
- A unit cycle through `in` passes the checker; `building-blocks.md` says the checker holds it,
  `organization-types.md` says it is not checked yet.
- 79 of 122 `# UNMAPPED:` comment groups carry no ESS error code (`building-blocks.md:483-484`
  says each does). ESS-COMMAND-004, ESS-COMMAND-001, ESS-COMMAND-009 and ESS-VIEW-009 are
  used in blocks and absent from § "What ESS lacks here". `kpi.yaml:62` puts `UNMAPPED:`
  mid-comment.

## Acceptance

- A script of the gate compares the enumerations the checker accepts with the variants of the
  blocks and fails on a difference; a negative fixture shows it.
- Every `# UNMAPPED:` comment starts a line, names an ESS code or a named non-ESS cause, and
  § "What ESS lacks here" lists each cause; a gate script holds it.
- The unit `in` cycle is refused by the checker or the documents say it is not, in one place.
