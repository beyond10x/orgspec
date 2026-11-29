---
format: aep.planning-md/3
id: architecture-decision-record:gaps-batch1-defaults
kind: architecture-decision-record
status: proposed
title: Defaults taken in batch 1 of the gap epic
summary: Ten reversible design defaults for G20, G5, G36, G9 and G32.
relations:
- decides: epic:gaps-first-private-description
revision: 1
---
## Context

Batch 1 of `epic:gaps-first-private-description` builds G20, G5, G36, G9 and G32. Each needed a
choice the gap report did not make. Every choice below is reversible and was taken as the
default without an operator answer; each is also stated in the commit that made it.

## Decisions

- D1 (G9) A `chain` rule does not count a part with no outgoing link; a `links` rule with
  `min: 1` requires one. So each broken design is refused for one rule.
- D2 (G9) `agent_escalation_ends_at_human` ends at a position held by humans. A governing unit
  is no seat and does not count as an end.
- D3 (G5) Without an assignments document a `holders` rule is not read: no count, no KPI, listed
  under `unread` and in the summary line. A design stays checkable by readers who may not see
  who holds which seat.
- D4 (G5) A holder is an opaque handle. The checker compares handles and reads nothing else.
- D5 (G32) A forum, a channel and a decision class may have one accountable position and need
  none; a type requires one with a `links` rule. Every existing design stays valid.
- D6 (G32) The position that answers for a KPI is `org.kpi.KpiAccountability`, not a row of
  `org.responsibility`: KPI is layer 12, responsibility layer 10.
- D7 (G36) The baseline ratchet stores a floor (the worst admissible baseline) instead of a
  tolerance, because ESS 0.99.2 has no arithmetic in a guard. The floor only moves the way the
  KPI improves.
- D8 (G36) `inputs` and `guardrails` of a type KPI resolve within the type set; the catalogue is
  not read.
- D9 (G20) A grant names a membership or a position, never a party. `AGENTS.md` adds `grant` to
  the blocks that may name a membership. `grant` is not in `OVER_PARTY`.
- D10 (G20) Action and resource are names local to `org.grant`; position existence is not
  guarded (the guard cost synthesis four scenarios, ESS-SYNTH-003).

## Consequences

A change of any of these is a new decision and a new commit; none removes data.
