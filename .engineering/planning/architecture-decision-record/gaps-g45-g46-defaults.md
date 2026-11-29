---
format: aep.planning-md/3
id: architecture-decision-record:gaps-g45-g46-defaults
kind: architecture-decision-record
status: proposed
title: Defaults taken for G45 and G46
revision: 1
---
## Context

G45: `orgspec simulate` ran decisions only, so seats that do work and decide nothing changed no
reading. G46: `orgspec-docs` renders only this repository's layout, so a design kept elsewhere
could not be drawn. The planning consumer put both before group 4. Each needed choices the gap
report did not make. Every choice below is reversible and was taken as the default without an
operator answer.

## Decisions

- D1 (G45) New flags `--items-per-day` (default 24, 0 to 100; 0 runs no work and prints the old
  output byte for byte) and `--step-minutes` (default 30, 1 to 480). Days and seed are shared
  with the decision load.
- D2 (G45) The work model reuses the holder profiles of G42 and G18; the two new defaults sit
  beside `REQUESTS_PER_DAY` in `crates/orgspec/src/simulate.rs`.
- D3 (G45) `do`, `decide` and `review` steps are handled alike; a `wait` step holds the item for
  the step minutes and takes no seat. A decide step does not wait for a forum or an answer delay.
- D4 (G45) A process belongs to the unit of its `accountable` position.
- D5 (G45) A step whose role no position plays keeps its items in the backlog; the design is not
  refused.
- D6 (G45) Escalation follows a position's first `escalates` link with an `after`; a link that
  ends at a unit or a relationship counts the item as escalated and leaves it where it is.
- D7 (G45) A position that does steps with an unknown `held_by` or seats outside 1 to 100 is
  refused by name, after the decision checks.
- D8 (G45) The decision model and the work model do not share seat time.
- D9 (G45) Arrivals depend on the seed and the process name only, so every design with a process
  of that name sees the same items.
- D10 (G46) `--transition` moves are applied to the first design given; moves that do not fit
  exit 2.
- D11 (G46) `--today` fixes the day for exceptions (default: the system clock, as `check`), so
  the same inputs give the same bytes.
- D12 (G46) Any `://` in text is written as `&#58;//`, and every page forbids all fetches in its
  content security policy.
- D13 (G46) With `--assignments` a page shows how many holders a position has, never who.
- D14 (G46) `--simulate` uses the default load and exits 2 for a design without a decision
  route, as `simulate` does.
- D15 (G46) Each step page lays out its own design plus the parts that step removed.
- D16 (G46) Fields that name another part are drawn as dotted lines; a position's `in` as a band
  beside its unit.
- D17 (G46) Pages are `index.html`, `design-<n>-<stem>.html`, `simulate.html`, `step-<k>.html`,
  each with its style inline.
- D18 (G46) Paths given on the command line are replaced by file names in the checker's messages
  and the blocked and kept lines; text written in a design is left as it is.
- D19 (G46) Before writing, `render` removes only its own page names that the new site lacks,
  and only plain files directly in `--out`.

## Consequences

Not modelled: `agent_share`, a review that sends an item back, the forum wait of a decide step.
The example pages show no work readings (story:example-pages-read-holders). A change of any of
these is a new decision and a new commit; none removes data.
