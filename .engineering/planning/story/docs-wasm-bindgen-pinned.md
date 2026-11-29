---
format: aep.planning-md/3
id: story:docs-wasm-bindgen-pinned
kind: story
status: implemented
title: task docs installs and uses the pinned wasm-bindgen CLI
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T20:39:59Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T20:39:59Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T20:49:32Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

`scripts/build-docs-simulation.sh` (run by `npm run build` and `npm start` in `website/`) calls
whatever `wasm-bindgen` is on PATH. The `wasm-bindgen` crate is pinned to `=0.2.129`, and the CLI
must be the same version. Build node build-1d has 0.2.130, so `task docs` routed there stops on the
version mismatch (2026-11-29, batch 7); CI installs 0.2.129 in its own workflow step. Wanted: the
script installs the pinned CLI into a repository-local tool directory and uses it, so `task docs`
runs the same on every node, on this host and in CI.

## Acceptance

- One place in the repository names the CLI version and the SHA-256 of each release archive it
  uses; the version equals the `wasm-bindgen` pin in `crates/orgspec-sim/Cargo.toml`, and a check
  in `task check` fails when they differ.
- The script installs the CLI, verified by its SHA-256, into a git-ignored directory under the
  repository (or under `CARGO_TARGET_DIR`) when it is missing there, and calls it by path; a
  `wasm-bindgen` on PATH of another version does not matter.
- `.github/workflows/pages.yml` uses the same script and the same pin, with no second copy of the
  version or digest.
- `task docs` passes routed to build-1d and on this host.
- `task check` passes.
