---
format: aep.planning-md/3
id: architecture-decision-record:gaps-batch2-defaults
kind: architecture-decision-record
status: proposed
title: Defaults taken in gaps batch 2 (G37, G38, G40)
revision: 1
---
## Context

Batch 2 of `epic:gaps-first-private-description` builds G37, G38 and G40. Each needed a choice the
gap report did not make. Every choice below is reversible and was taken as the default without
an operator answer.

## Decisions

- D1 (G37) A part is identified by its name. A renamed part is a removal and an addition: the same
  part has another id in each revision.
- D2 (G37) A changed `in` is a re-home, a changed `held_by` a holder change, any other changed
  field (including `block`) a set-field move.
- D3 (G37) A link is identified by all its fields. A removed and an added link that differ only in
  `to` are one re-link; a changed `from` stays a removal and an addition.
- D4 (G38) A step is one move, or an added part with every move that names it, or a removed part
  with every move that drops its name, closed transitively. A lone new position is always
  refused (`unreachable_parts`, `unknown_link_parts`), so without this no order would exist.
- D5 (G38) The search is depth-first with backtracking: parts are added first and removed last,
  links added before links are removed, each state searched once. The bound is 10000 checked
  designs (`MAX_CHECKS`).
- D6 (G38) `origin` and `summary` are no moves. Two documents of different organizations or types
  are no change: exit 2.
- D7 (G38) Types are read as for the first design. There is no `--assignments`, so `holders`
  rules are not read, as in `orgspec check` without one.
- D8 (G38) Moving accountability from one position to another has no order (re-link changes only
  the target, D3). The blocked fixture shows it.
- D9 (G40) The command is `orgspec simulate <design>...`; one design is admitted.
- D10 (G40) `--decision <class>`, repeatable: each design runs the first named class it has;
  without it, the route its example page opens with.
- D11 (G40) Load flags `--requests-per-day`, `--handling-minutes`, `--days`, `--seed`, with the
  example page's defaults (12, 90, seed 42). `--days` defaults to the longest forum interval of
  the chosen routes plus 7 days, within 14 to 90, the same for every design.
- D12 (G40) Rows: the route (decision_class, scope, decider, forum, forum_minutes), then arrived,
  completed, pending, mean_wait_minutes, decision_latency_seconds. Columns are headed by the file
  path. `--json` prints one object; every error exits 2.
- D13 (G40) Route derivation moved to `crates/orgspec/src/routes.rs`; `orgspec-docs` uses it, and
  the checker crate depends on `orgspec-sim`.

## Consequences

A change of any of these is a new decision and a new commit; none removes data.
