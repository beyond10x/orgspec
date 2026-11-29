# Organization designs and checks

orgspec checks whether an organization design follows its structural rules and the rules of
its organization types. A design records units, roles, positions, and their relationships
in a YAML file.

[Getting started](getting-started.md): install the release binary and check a first design.

## What you can check

- **Accountability.** Each subject that requires accountability has one accountable position.
- **Authority.** Decision classes have a decider. Delegation stays within the delegating
  position's decision right.
- **Reporting and oversight.** Reporting lines have no cycles. The accountability chain for
  a position held by an agent reaches a position held by a human.
- **Organization types.** The checker applies defaults and rules from the types that the
  design names, including the types they extend.

The checker reports rule IDs and the parts or links involved. Use the text output to review
a design and `--json` to read the results from another program.

## Explore

- [Building blocks](../design/building-blocks.md) explains what the design can describe.
- [Organization types](../design/organization-types.md) covers composition and private types.
- [KPI catalogue](kpis-catalogue.md) lists the measures and what they read.
