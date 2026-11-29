---
format: aep.planning-md/3
id: architecture-decision-record:gaps-batch4-defaults
kind: architecture-decision-record
status: proposed
title: Defaults taken in gaps batch 4 (group 2)
revision: 1
---
## Context

Batch 4 builds group 2 of the planning consumer's order: G1, G2, G6, G7, G8, G19, G22, G25, G29,
G31. Each needed a choice the gap report did not make. Every choice below is reversible and was
taken as the default without an operator answer.

## Decisions

- D1 (G1) With `direction: in` a default names the other end under `from`; `to` there, or `from`
  on an `out` default, is a format error.
- D2 (G2) `in_kind` reads only a part's `in`, not `convenes` or `for`, and only unit kinds.
- D3 (G7) A link `value` rule reads `after`, `limit`, `mode`; another field is `unknown_key`;
  `each` beside `carries`, or `from`/`to` without `carries`, is a format error.
- D4 (G8) `direction: none` requires `beside: <kpi id>` and the other way round; `baseline` with
  `none` is refused as with `target`.
- D5 (G8) `scripts/check-kpis.sh` and the docs generator are unchanged: neither reads a type
  KPI's direction.
- D6 (G1) The refusal of `same` says "of the other end of a default".
- D7 (G1-G8) `accepted/full.yaml` keeps using every key of the format.
- D8 (G31) A party outside appears in a design as a `relationship` part, by its tie, never by who
  it is.
- D9 (G31) Outside parties go in `outside`, not `convenes`; the block refuses a forum of no own
  part (`NobodyConvened`).
- D10 (G31) A forum naming an outside party twice is refused; for `convenes` this is
  `# UNMAPPED:` (ESS compares no two union values).
- D11 (G29) Any relationship part ends an escalation; which tie is allowed is a type rule's.
- D12 (G6) Only a forum is reached through the parts it convenes; `unreachable_parts` is as
  strict as before for every other part.
- D13 (G6) A forum has one unit for `same: unit` and `within` only when it convenes exactly one
  unit; a forum of the organization counts as in it.
- D14 (G6, G29) `org.forum.convenes` is a list and `org.escalation` path levels hold `asks`
  (was `position_id`): breaking block changes, in the CHANGELOG.
- D15 (G25) The three scopes live in `org.relationship` (layer 5), not on assignment, decision and
  policy (layers 3, 4); the design file and the checker take `scope` directly.
- D16 (G25) `org.design.ScopeNotUnit` is renamed `ScopeNotUnitOrRelationship`: breaking, in the
  CHANGELOG.
- D17 (G22) A sign-off has its own id (`SignOffId`); keyed by the decision ESS refuses it
  (ESS-COMMAND-004), so one sign-off per decision is not enforced.
- D18 (G22) A decision copies its right's `approver` when opened.
- D19 (G19) The rotation lives in `assignment.yaml`; the turn order is the pool list; a rotation
  belongs to a position.
- D20 (G19, G22, G25) No new KPIs: no new block.
- D21 (G25) Scope fixtures live under `tests/fixtures/scope/`: `rules/designs` is counted against
  the rule forms.
- D22 (G19) Errors that collide with event names are `RotationAlreadyEnded` and
  `RelationshipAlreadyEnded`.

## Consequences

A change of any of these is a new decision and a new commit; none removes data.
