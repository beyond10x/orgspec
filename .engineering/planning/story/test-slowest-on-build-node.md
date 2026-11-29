---
format: aep.planning-md/3
id: story:test-slowest-on-build-node
kind: story
status: implemented
title: The test step prints its slowest tests on a build node
summary: junit.xml is not copied back from the slot build node, so the ten-slowest list is empty.
tags:
- test-budget
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T20:07:16Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-29T20:07:16Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-29T20:30:44Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The `test` task of `Taskfile.yml` prints the ten slowest tests from nextest's
`nextest/default/junit.xml`. When cargo runs on a slot build node the file is not where the task
reads it, so the step prints `sed: can't read …/junit.xml` and an empty list (observed
2026-11-29 in local runs of `task check`; the step still exits 0). The rule of the folder is that
the test step prints its ten slowest tests.

Found 2026-11-29 (story:release-test-without-git):

- Inside a slot job, `CARGO_TARGET_DIR` is `~/.local/state/slot/cache/target/<key>`. The task now
  reads `${CARGO_TARGET_DIR:-target}/nextest/default/junit.xml`, and the file is still missing.
- After `cargo nextest run` inside `slot sh -c`, that directory holds `CACHEDIR.TAG`, `debug` and
  `tmp`, and no `nextest/`.
- `[store] dir = "target/nextest"` in `.config/nextest.toml` did not bring the file into the
  checkout either; the return sync copies 0 files back.
- `slot --fetch target/…` copies a path back after a job exits 0, but only for the outer slot
  command, not for a cargo call inside the task.

## Acceptance

- `task test` prints the ten slowest tests when the build runs on a build node and when it runs
  locally, or fails with a message naming the missing file.
- `task check` passes.
