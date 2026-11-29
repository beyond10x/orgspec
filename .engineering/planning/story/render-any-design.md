---
format: aep.planning-md/3
id: story:render-any-design
kind: story
status: implemented
title: orgspec render draws any design into a static site (G46)
relations:
- depends_on: story:simulation-work-load
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T17:38:03Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T17:38:03Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T18:21:46Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

G46. `orgspec-docs` renders only this repository's own layout (`--root` with `blocks/`, `types/`,
`organizations/`); a design kept in another repository cannot be rendered. Wanted: a command that
renders any design into a self-contained static site that a private repository can publish as it
is.

## Acceptance

- `orgspec render <design.yaml>... --type-path <dir>... [--assignments <file>]
  [--transition <change.json>] [--simulate] --out <dir>` writes a static site.
- Each design is drawn as a graph of parts and links; agent-held, mixed and service-held seats are
  coloured apart from human ones.
- Check findings and exceptions valid on the day are marked on the parts they name.
- With `--transition`: one page per step with the moves of that step highlighted, and a step
  slider.
- With `--simulate`: the decision and work readings of the designs side by side.
- The KPI catalogue of each design's type.
- The output makes no external fetch (no URL to another host in any file), runs offline, and holds
  only what the input files hold; the command publishes nothing.
- The same inputs give the same bytes.
- `task check` passes within its budget; no test over 60 s.
