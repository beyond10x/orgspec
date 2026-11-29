# orgspec

An organization, specified from first principles.

orgspec answers six questions about any organization: who belongs to it, how it is divided, who
may decide what, what it gives to whom, how work moves through it, and who answers for what. Each
answer is a building block with a contract in [ESS](https://github.com/beyond10x/ess). An
organization is a composition of blocks, written as one document and checked by one command.

It is the sibling of [agenticspec](https://github.com/beyond10x/agenticspec), which specifies
agentic software development.

[Documentation](https://beyond10x.github.io/orgspec/) ·
[Download orgspec](https://github.com/beyond10x/orgspec/releases/latest)

## Install and run

Download the binary archive for your platform and `SHA256SUMS` from the same
[release](https://github.com/beyond10x/orgspec/releases/latest). The archive contains the
checker, public types, and invented designs you can check immediately. The
[getting started guide](https://beyond10x.github.io/orgspec/docs/getting-started) lists the
Linux, macOS, and Windows archives.

This example downloads release 0.6.0 for Linux x86_64 with musl into a fresh directory:

~~~sh
cd "$(mktemp -d)"
bundle=orgspec-0.6.0-x86_64-unknown-linux-musl
archive="$bundle.tar.gz"
release=https://github.com/beyond10x/orgspec/releases/download/0.6.0

curl --fail-early -fLO "$release/$archive" -fLO "$release/SHA256SUMS" &&
awk -v archive="$archive" '$2 == archive' SHA256SUMS | sha256sum --check --strict - &&
  tar -xzf "$archive" &&
  cd "$bundle" &&
  ./orgspec --version
~~~

Run these examples from the unpacked directory:

~~~sh
./orgspec check organizations/studio.yaml
./orgspec type check types/agent-operated.yaml
./orgspec check organizations/broken/agent_without_accountable_human.yaml
~~~

The first two commands exit 0. The last exits 1 and names the rule
`agent_without_accountable_human` and the position whose accountability chain is incomplete.

## What is in the repository

- **Blocks** (`blocks/`): 34 ESS domains in 13 layers, from `party` and `organization` up to
  `responsibility`, `design` and `kpi`. Dependencies point down only.
  [Building blocks](https://beyond10x.github.io/orgspec/docs/design/building-blocks)
- **Organization types** (`types/`): what holds for every organization of one kind. A type adds
  words, kinds of units and roles, rules and defaults. Combining `[agent-operated, product-company]`
  applies the rules of both.
  [Organization types](https://beyond10x.github.io/orgspec/docs/design/organization-types)
- **Example designs** (`organizations/`): a studio, a cooperative bakery, a clinic, an
  open-source project, a product company, a shop run mostly by agents, a design agency and a
  town office. All invented.
  [Example designs](https://beyond10x.github.io/orgspec/docs/organizations)
- **A checker** (`crates/orgspec`): `orgspec check` and `orgspec type check`.
  `orgspec change` prints the moves between two revisions of a design in an order in which
  every intermediate design passes the check, or names the rule that blocks it. With
  `--accept accepted.json` (the output of `orgspec check --json` for the first design) the
  designs may keep the violations the first design already has, and a step that adds one
  beyond them is named.
  `orgspec simulate` runs the decision-queue model of the example pages on two or more designs
  under one load and prints one column per design, one row per KPI. `--decision <class>` picks
  the route, `--requests-per-day`, `--handling-minutes`, `--days` and `--seed` set the load,
  and one seed gives the same output: `orgspec simulate organizations/clinic.yaml
  organizations/studio.yaml --decision medication --decision priority`. The decider's `seats`
  decide in parallel, and its `held_by` brings a behaviour profile (handling time, wrong
  decisions, hours), so a seat moved from a human to an agent shows in throughput and latency.
  A second table runs work items through the processes of each design (`--items-per-day`,
  `--step-minutes`): each step at a position that plays its role, with that holder's profile,
  hand-offs and escalations, read as throughput, backlog, lead time and escalation rate per
  design, unit and role.
  `orgspec render <design.yaml>... --out <dir>` draws any design, kept in any repository, into
  a static site that loads nothing from elsewhere: its parts and links as a graph coloured by
  who holds each position, the findings of the check on the parts they name, the KPI catalogue
  of its types, and with `--transition` and `--simulate` the steps of a change and the
  simulation side by side.
  [Rendering a design](https://beyond10x.github.io/orgspec/docs/design/building-blocks#rendering-a-design)
  [The work model](https://beyond10x.github.io/orgspec/docs/design/building-blocks#the-work-model)
  [The decision-queue model](https://beyond10x.github.io/orgspec/docs/design/building-blocks#the-decision-queue-model)
- **A KPI catalogue** (`kpis/`): what to measure per block, over a position, role or unit.
  [KPI catalogue](https://beyond10x.github.io/orgspec/docs/kpis-catalogue)

## Three statements the blocks hold

1. **A position exists while it is vacant.** Rights, responsibilities and reporting lines attach
   to a position. Who holds the position is a separate fact, so a person can leave without a
   duty getting lost.
2. **Accountability is recorded in one place.** The `responsibility` block says which position
   is accountable for which thing, and there is one such position per thing.
3. **Every chain ends at a human.** An agent may hold a position. Its position answers to
   another one, and that chain reaches a position a human holds.

Use a public type, combine public types, or extend them with a type in your own repository.
Keep your type, your design, and who holds which position in your repository. The guide
shows how to pass type directories to the checker and run the release binary in CI.
[Getting started](https://beyond10x.github.io/orgspec/docs/getting-started)

The type design explains how to keep designs, assignments, and records in their intended
repositories. [What stays private](https://beyond10x.github.io/orgspec/docs/design/organization-types#what-stays-private)

## Status

A first draft. The blocks validate and run on the ESS interpreter. The conformance suite
records 32 known failures with their causes. The checker holds the structural rules and the
rules of the public types.
[Known failing scenarios](https://github.com/beyond10x/orgspec/blob/main/blocks/known-failing.txt)

The example pages let you run a decision-queue simulation in your browser.
Choose a decision class and workload. As each simulated day ends, the charts show
backlog, completed decisions and median decision latency. Pause to inspect a day
or finish the run to compare the whole period.
[Try the studio simulation](https://beyond10x.github.io/orgspec/docs/organizations/studio#decision-simulation)

The **Design experiment** on each example compares variants with the same requests and seed.
The studio declares three meeting intervals for priority decisions. Run the experiment
to see which interval gives the lowest median decision latency. Compare the daily curves
and the number of decisions still pending at the end of each run.
[Run the studio experiment](https://beyond10x.github.io/orgspec/docs/organizations/studio#design-experiment)

Planned work includes lowering a design to commands of the `design` block, simulating
organization-wide workflows, searching across multiple design changes, rendering a design, and lifting an
observed organization into a design.

## Contribute

Run `task check` from the source tree. After a change to `blocks/`, run `task slow:blocks`
first: it synthesizes the conformance suite, which the gate does not, and writes
`blocks-suite.digest` to commit with the change. The repository gate uses
[Task](https://taskfile.dev), the Rust toolchain in `rust-toolchain.toml`, cargo-nextest, `jq`,
`yq` (mikefarah v4), and the `ess` version in `blocks/ess-inputs.yaml`.
[Repository rules](https://github.com/beyond10x/orgspec/blob/main/AGENTS.md)

## License

Apache-2.0. See [LICENSE](LICENSE).
