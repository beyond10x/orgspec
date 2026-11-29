# orgspec: rules for agent sessions

orgspec specifies an organization from first principles: building blocks in ESS, organization
types that narrow them, example designs, and a checker. Read `design/building-blocks.md` and
`design/organization-types.md` before changing anything.

This repository is public. That decides most of the rules below.

## Nothing here describes a real organization

- Every file under `types/` and `organizations/` carries `origin: invented`.
- An example is written from a kind of organization (a bakery, a clinic, a studio). It is never
  derived from a real one, and never a real one with the names replaced: the number of seats,
  the spans and who decides what identify an organization as well as its name does.
- A session that works here does not read a private repository unless its operator names it.
- A session that has read a private source writes public text from first principles: what any
  organization of that kind has. It copies no name, no number and no structure.
- Such a session sets `ORGSPEC_DENYLIST` to the deny list of that organization and runs
  `scripts/check-public.sh` before it reports. The deny list is a file outside this repository.
  It is never committed here and no digest of it is published.
- A gap found in private work is reported here in neutral words: the block, the missing field,
  rule form or kind, and the smallest addition.
- No command of this repository copies, anonymizes or exports a private document into it.
- Every sub-agent brief names these rules.

## The blocks (`blocks/`)

- One ESS system, `org`. One domain per block, one file per domain, one directory per layer.
- Dependencies point down only. `scripts/check-layers.sh` holds it; its negative fixtures must
  fail. When a lower block would name a higher one, turn the edge around: the higher block holds
  the identifier of the lower one.
- Identifiers of every entity live in `blocks/0-foundation/shared.yaml`. An identifier counts as
  a dependency on the domain whose entity it identifies.
- No `owner` field on any entity. Who answers for a thing is a row of `org.responsibility`.
- A seat is not a person. Reporting lines, decision rights and responsibilities name a
  `PositionId`. Only `membership`, `assignment`, `competence` and `grant` (a membership only,
  never a party) name a party or a membership.
- The field name `kind` is reserved for `Optional<org.shared.KindName>`, the kind an organization
  type gives. A block stores it and never branches on it. A block's own enumeration has another
  field name (`nature`, `basis`, `class`, `tie`, `form`, `category`, `activity`, `duty`,
  `measures`). `party.kind` is the one exception. The `tag: kind` of a union is a wire tag and
  is not covered.
- Default deny: a missing right, link or rule refuses with a named error.
- Where ESS cannot express a rule, the file says so in a comment that starts `# UNMAPPED:`,
  with the error code of ESS and what was taken instead. `design/building-blocks.md` § "What ESS
  lacks here" lists them by cause.
- A KPI is read over a position, a role or a unit, never over a party.

## Types and designs

- A type narrows: an organization of a type breaks no rule of a type it extends, once its
  defaults and the dimensions of its kinds are written out; only its vocabulary (kinds,
  attributes, link names) is unknown there. `tests/cases/narrowing.rs` of the checker holds it.
  There is no override syntax, and none is added.
- A rule a type needs and the rule forms cannot say is a reason to add a rule form, in public,
  in neutral words.
- Every rule of the checker and of a public type has a broken design under
  `organizations/broken/<rule_id>.yaml` that is refused for that rule alone.

## Gate

- `task check` is the gate. Parts: `check:public`, `check:blocks`, `check:scripts`,
  `check:rust`, `test`, `check:types`. `check:blocks` runs beside the others (`check:code`);
  each output line starts with the name of its task.
- The gate ends within 120 s and no test runs over 60 s. An expensive product is made once per
  digest of its sources, never once per test or per worktree, and never in the gate.
- The conformance suite of `blocks/` is synthesized only in the slow lane, `task slow:blocks`,
  run after `blocks/` or the `ess` version changed. It keeps the suite in
  `$XDG_CACHE_HOME/orgspec/blocks-conform-suites` (one cache for every worktree on a machine)
  and writes `blocks-suite.digest`: the digest of the sources and the SHA-256 of the suite.
  Commit that file with the change. When it already names the same sources, the slow lane
  compares a fresh synthesis with it instead.
- `check:blocks` runs the cached suite `blocks-suite.digest` names. It refuses, naming the slow
  lane, when the record names other sources, when no suite of them is cached, or when the cached
  suite is not the recorded one. In CI the job `blocks-suite` runs the slow lane only when
  `actions/cache` holds no suite of the digest, and the job `gate` restores it.
- Two branches that both changed `blocks/` conflict in `blocks-suite.digest` when merged: run
  `task slow:blocks` on the merge and commit the record it writes.
- Why, measured on build-1d on 2026-11-29 with an empty suite cache, back to back: the gate took
  117-172 s, of it the synthesis 72-111 s (1131 to 1143 scenarios), the suite run 24-39 s and
  every other part 13-20 s together. `BLOCKS_CONFORM_JOBS` 4, 8, 12 and 16 synthesized in 68-79,
  66-81, 80-90 and 85 s: no gain on a loaded node, and `slot` grants `task check` one slot
  whatever the count. `check:blocks` beside the Rust steps alone left 131-133 s. With the slow
  lane the gate refuses a miss in 11-12 s and passes in 28-29 s with the suite cached; the slow
  lane takes 106 s (synthesis 82 s) as a job of its own.
- The tests make no network request and no model call.
- No Python in anything that stays here. Scripts are POSIX sh; tools are Rust.
- Manifests and configuration files carry no comments.

## Delivery

- The remote is `github.com/beyond10x/orgspec`. Only the organization's bot writes a ref, and
  every commit has the bot as author and committer. Commit with
  `b10x-gates bot -- commit -F <file>`, merge with `b10x-gates bot -- merge`, push with
  `b10x-gates bot -- push`, open a pull request with
  `b10x-gates gh --repository beyond10x/orgspec --policy <gates-policy>/policy.json -- pr create`.
  `b10x-gates gh` refuses to run without `--policy` (2026-11-29); `<gates-policy>` is the private
  policy repository the operator names.
- `.github/workflows/shared-gates.yml` runs the organization's source gates, pinned by commit.
- The public site uses the same Docusaurus setup as agenticspec. The shared
  `@beyond10x/docs-system` package owns the product page and documentation theme.
  Keep the user guides and generated reference in the documentation sidebar.
- `task docs:generate` updates the reference pages and sidebar data from the public YAML.
  `task check:docs` verifies the generated files. `task docs` builds the Pages site into
  `website/build/`. The Pages publisher deploys that build artifact.
- The example pages run the decision-queue model from `crates/orgspec-sim/` in the
  browser. Building the site needs the pinned Rust toolchain with the
  `wasm32-unknown-unknown` target. `scripts/build-docs-simulation.sh` calls the
  `wasm-bindgen` CLI by path: `scripts/wasm-bindgen-cli.sh install` downloads it into
  `${CARGO_TARGET_DIR:-target}/tools/` when missing there and checks it against
  `scripts/wasm-bindgen-cli.pin`, the one place that names its version and the SHA-256 of each
  release archive. That version equals the `wasm-bindgen` pin of `crates/orgspec-sim/Cargo.toml`
  (`task check:docs` fails otherwise); change both together and add the digest of each archive
  from the real download. A `wasm-bindgen` on PATH is not used.
- `.github/workflows/release.yml` builds the prebuilt checker for each supported target and
  checks the archives. For an approved release, tag the checked commit on `main` with the
  workspace version. Download `orgspec-<version>-release` from the successful tag run, verify
  the archives with `sh scripts/release-package.sh verify <version> <directory>`, and publish
  the six archives and `SHA256SUMS` through `b10x-gates gh -- release create`.
- `.github/workflows/gate.yml` runs `task check` with the toolchain `rust-toolchain.toml` names,
  `ess` 0.99.2 and cargo-nextest 0.9.143. It has no deny list, so `check:public` runs its other
  four checks there.
- A pull request that changes only planning or prose files passes `gate.yml` without
  `task check`. The path list is `scripts/planning-only.sh`; `scripts/planning-only.test.sh`
  holds both sides of it.
- `main` requires the checks `common / Security and privacy` and `gate`.

## Layout

- `blocks/`: the ESS system; `blocks/scenarios/`: hand-written scenarios.
- `blocks-suite.digest`: the record of the synthesized conformance suite of `blocks/` (slow lane).
- `types/`: public organization types (`orgspec-type/1`).
- `organizations/`: invented example designs (`orgspec-organization/1`);
  `organizations/broken/`: one refused design per rule.
- `kpis/`: the KPI catalogue (`orgspec-kpis/1`).
- `crates/orgspec/`: the checker.
- `scripts/`: the checks of the gate and their fixtures.
- `.github/workflows/`: the CI gate and the caller of the shared source gates.
- `design/`: the two design documents.
- `.engineering/planning/`: the AEP planning store; write it only through `aep plan artifact`.
