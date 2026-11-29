---
format: aep.planning-md/3
id: story:release-test-without-git
kind: story
status: implemented
title: scripts/release.test.sh passes without .git, so the gate runs on the build node
scope:
- confidence: cited
  path: AGENTS.md
- confidence: cited
  path: scripts/release.test.sh
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T15:36:59Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-29T15:42:43Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-29T15:49:38Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

`slot task check` sends the whole gate to the build node. The node receives a copy of the tree
without `.git`, and `scripts/release.test.sh` fails there with "fatal: not a git repository"
(seen 2026-11-29 by both implementors of gaps batch 2). `AGENTS.md` names
`slot --local task check` as a stopgap: the task runs on this host and only the cargo calls go to
the node. Wanted: `scripts/release.test.sh` passes in a tree without `.git`, so the gate runs on
the build node again, and the stopgap line in `AGENTS.md` is removed.

## Acceptance

- `scripts/release.test.sh` exits 0 in a copy of the tree without `.git`, and exits 0 in a
  checkout as before; a test case covers the first.
- `slot task check` after `eval "$(slot nodes route)"` exits 0.
- The `slot --local` line in `AGENTS.md` § Gate is gone.
- `task check` passes.
