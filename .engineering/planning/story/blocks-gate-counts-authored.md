---
format: aep.planning-md/3
id: story:blocks-gate-counts-authored
kind: story
status: implemented
title: The blocks gate fails when synthesis drops a hand-written scenario
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T18:13:11Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T18:13:11Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T18:16:24Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Synthesis drops a hand-written scenario it refuses (one that names a command, view, field or state
the blocks do not declare) and still exits 0, so `scripts/check-blocks-conform.sh` stays green and
the scenario never runs. Seen in batch 6: 3 of 51 hand-written scenarios refused, exit 0. Wanted:
the gate fails when the suite holds fewer hand-written scenarios than `blocks/ess-inputs.yaml`
lists.

## Acceptance

- `scripts/check-blocks-conform.sh` exits non-zero and names both counts when they differ.
- `scripts/check-blocks-conform.test.sh` has a case for each side: equal counts pass, one listed
  scenario missing from the suite fails.
- `task check` passes.
