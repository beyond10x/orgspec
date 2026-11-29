---
format: aep.planning-md/3
id: story:example-pages-read-holders
kind: story
status: implemented
title: The example pages read held_by and seats as orgspec simulate does
summary: 'Follow-up of G42: the wasm exports and route data carry the holder kind and seats.'
tags:
- G42
relations:
- decomposes: epic:gaps-first-private-description
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T20:07:16Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T20:07:16Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T20:30:44Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Since G42, `orgspec simulate` reads `held_by` and `seats` of the decider with a behaviour profile
per holder kind. The example pages run the same model through the wasm exports with one seat
that is always present and never wrong, so a page and the command give different readings for the
same design. Wanted: the pages read `held_by` and `seats` as the command does.

## Acceptance

- The wasm exports take the holder kind and the seats; the generated route data carries them.
- A page and `orgspec simulate` give the same readings for one design, load and seed.
- `task check` and `task docs` pass.
