---
format: aep.planning-md/3
id: architecture-decision-record:gaps-batch6-defaults
kind: architecture-decision-record
status: proposed
title: Defaults taken for batch 6 (group 4)
revision: 1
---
## Context

Batch 6 builds group 4 of the planning consumer's order: G11, G21, G23, G24, G26, G27, G28, G30,
G33, G34, G35. Each needed choices the gap report did not make. Every choice below is reversible
and was taken as the default without an operator answer.

## Decisions

- D1 (G11) Rule form `forbid` takes `class` (only with `carries: delegates`) and
  `delegated: false` (only with `carries: decides`); `agent_decides_only_reversible` takes
  `delegated: false` and the new `agent_not_delegated_irreversible` refuses an irreversible class
  delegated to an agent-held position, so a broken design is refused by one rule.
- D2 (G21) Each position keeps its own `decides` link marked `any_of: true`; links of one class,
  scope and mode count as one decider.
- D3 (G21) `org.decision.Decider.any_of` is `Optional<List<PositionId>>`: a plain list must
  appear in every scenario input (ESS-AUTHOR-014).
- D4 (G21) `org.design` stores `any_of` and allows a second marked link of one scope; one shared
  mode is held by the checker only (ESS-COMMAND-003).
- D5 (G23) A default wait on an irreversible class is refused (`DefaultWaitOnIrreversibleClass`,
  `bad_value`); that a decision is due the wait after it opens is not held (no time plus
  duration in a guard).
- D6 (G24) `org.decision` records a consultation by seat (`ConsultOnDecision`, `GiveAdvice`,
  view `Consultations`); the outside party is named in the design only: a position takes
  `outside: <relationship part>`, and a `consulted` link may run from a relationship part.
- D7 (G24, G34) Seven synthesized scenarios fail for the existing cause of `DecideDecision`
  (a generated `chosen` that is no option) and are listed under it in `blocks/known-failing.txt`;
  hand-written scenarios reach their outcomes. 32 known failures in all.
- D8 (G26) An output's approver and recipient are stored as given, with no existence check.
- D9 (G27) A reopened work item goes to Open; a Dropped one is not reopened.
- D10 (G28) `PathLevel.via` is stored and not checked (ESS-SPEC-012); `org.design` gets no
  `via`, and its `LinkExists` would refuse a second escalation link to one seat.
- D11 (G30) A reopened escalation is Raised again at the level that resolved it; Exhausted stays
  final. "Whoever holds the item now" is `Holder: Current` (a union variant needs a value).
- D12 (G30) `requested_by` is an optional relationship, not checked to exist.
- D13 (G33) The latest assessment lives on the relationship row, the earlier ones are events;
  evidence is one string; the health fields are also in the `Relationships` view.
- D14 (G34) Accepted non-compliance needs a decision that was taken; it is entered from
  Applicable, Met or Breached and left to Met or not applicable.
- D15 (G35) A policy control is its own entity (`PolicyControl`): an optional `obligation_id` on
  `Control` would break the view `ControlsOfObligation` (ESS-SYNTH-005). A draft policy takes a
  control, a retired one does not.
- D16 `orgspec simulate` reads neither `default_wait` nor `any_of`.

## Consequences

A change of any of these is a new decision and a new commit; none removes data.
