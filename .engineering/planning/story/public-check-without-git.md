---
format: aep.planning-md/3
id: story:public-check-without-git
kind: story
status: implemented
title: check-public reads no ignored build output on a build node
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T20:39:59Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T20:39:59Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T20:49:32Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

On a slot build node the tree is a copy, not a git checkout, so `scripts/check-public.sh` scans
every file in it. After a routed `task docs` that copy holds `website/node_modules`, `.docusaurus`
and `website/build`, and the gate failed with 4765 findings (2026-11-29, batch 7). Wanted: the
check reads the same files on a build node as in a git checkout: what git tracks, never ignored
build output.

## Acceptance

- `scripts/check-public.sh` without a git work tree skips every path `.gitignore` ignores
  (`website/node_modules`, `website/build`, `website/.docusaurus`, `target/` and the rest).
- Its test has a case for a tree without `.git` holding an ignored directory with a finding.
- `task check` passes.
