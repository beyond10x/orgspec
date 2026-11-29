---
format: aep.planning-md/3
id: story:checker-input-limits
kind: story
status: draft
title: Checker input limits and reader parity
summary: i64 seat sums overflow, non-gated rules enter the bounds check, the docs reader refuses forms the checker accepts, and check-public misses five cases.
tags:
- review-2026-11-29
revision: 1
---
## Outcome

The checker neither panics nor wraps on large numbers, refuses a type only for its gated rules,
and its documentation reader accepts what the checker accepts.

Found on 2026-11-29:

- Seat sums use plain i64 addition (`crates/orgspec/src/check.rs:177`,
  `crates/orgspec/src/rules.rs:243`); two positions with `seats: 9223372036854775807` make the
  debug binary exit 101, and a release build wraps.
- `typeset.rs:654` (`check_bounds`) counts `gate: false` rules, so a type with a gated
  `max: 1` and a counted `min: 3` on the same parts is refused `bounds_unsatisfiable`.
- `crates/orgspec-docs/src/model.rs` reads `Link.scope`/`mode` as strings, `Part.kind` as a
  string, a design's `type` as required and `extends` as a list; the checker accepts
  `{ value, vary }`, a design without `type` and a scalar `extends`. `task docs:generate`
  exits 2 on such a file (inferred from the code).
- `scripts/check-public.sh`: a non-UTF-8 line is skipped by `scan`; a CRLF deny list matches
  nothing; a second IPv4 after an allowed one on a line is missed, no IPv6; the origin check
  reads `*.yaml` only; a `deny-name` finding prints the file name holding the term.

## Acceptance

- Each item has a failing test or fixture first and passes after: an overflow design is
  refused with a named violation; a gate/non-gate pair is accepted; the docs generator reads
  each form the checker accepts; each check-public case is refused.
- `task check` passes.
