---
format: aep.planning-md/3
id: story:test-slowest-on-build-node
kind: story
status: draft
title: The test step prints its slowest tests on a build node
summary: junit.xml is not copied back from the slot build node, so the ten-slowest list is empty.
tags:
- test-budget
revision: 1
---
## Outcome

The `test` task of `Taskfile.yml` prints the ten slowest tests from
`target/nextest/default/junit.xml`. When cargo runs on a slot build node the file is not copied
back, so the step prints `sed: can't read target/nextest/default/junit.xml` and an empty list
(observed 2026-11-29 in two local runs of `task check`; the step still exits 0). The rule of the
folder is that the test step prints its ten slowest tests.

## Acceptance

- `task test` prints the ten slowest tests when the build runs on a build node and when it runs
  locally, or fails with a message naming the missing file.
- `task check` passes.
