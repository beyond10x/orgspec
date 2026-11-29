---
format: aep.planning-md/3
id: story:checker-depth-linear
kind: story
status: draft
title: Reporting depth in linear time
summary: graph::longest walks every simple path; a public design with two reports_to per position makes orgspec check exponential.
tags:
- review-2026-11-29
revision: 1
---
## Outcome

`orgspec check` takes time linear in the links of a design to find its reporting depth, whatever
the shape of its reporting lines.

Today `graph::longest` (`crates/orgspec/src/graph.rs:58`) walks every simple path and
`measures` (`crates/orgspec/src/check.rs:186`) calls it from every node. A position may carry
more than one `reports_to`, so a design whose positions each report to two others grows the
work by about 4x per two layers: with two positions per layer, 20 layers took 1.4 s and
22 layers 6.5 s (review of 2026-11-29). The input is a public design file.

## Acceptance

- A test checks a design of 2 positions per layer and 40 layers, each position reporting to
  both positions of the layer above, and the check ends within 1 s in the test profile.
- `reporting_depth_max` and the `depth_at_most_*` rules report the same values as before for
  every example design and every rule fixture.
- A reporting cycle is still refused as `reporting_cycle` and the depth computation ends on it.
