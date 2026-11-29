---
format: aep.planning-md/3
id: story:blocks-suite-shared-cache
kind: story
status: implemented
title: The blocks suite is synthesized once per digest across worktrees and CI runs
summary: 'Gate at 117 s of 120 s, synthesis 62 s: share the suite cache on the build node and in CI.'
scope:
- confidence: cited
  path: .github/workflows/gate.yml
- confidence: cited
  path: scripts/check-blocks-conform.sh
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T16:33:38Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-29T16:33:38Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-29T16:40:13Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

`slot task check` on the build node ran 117 s at the merge of gaps batch 3 (orgspec#17), 3 s
under the 120 s budget; synthesis of the blocks suite was 62 s of it. The suite was cached by the
digest of its sources, but under the tree's own `target/blocks-conform/`: every new worktree and
every CI run synthesized it again. Ordered by the operator before group 2.

Wanted: the synthesized suite is kept by digest across worktrees and runs, so the gate
synthesizes only when `blocks/` changed.

## Acceptance

- On a slot build node the suite cache lives in `$CARGO_TARGET_DIR/blocks-conform-suites`, which
  every worktree of the repository shares; a second gate run of the same sources reads the suite
  from the cache.
- CI restores and saves the cache with `actions/cache` under the suite's digest.
- The cache keeps a bounded number of suites; a script test covers its location and pruning.
- `task check` passes.
