---
format: aep.planning-md/3
id: story:site-changes-gated
kind: story
status: draft
title: Documentation site changes pass a required check
summary: gate.yml skips task check for the docs-site change class, so website and generated docs changes merge without check:docs or the site build.
tags:
- review-2026-11-29
revision: 1
---
## Outcome

A pull request that changes the documentation site cannot merge without the site's checks.

`.github/workflows/gate.yml:38` skips `task check` when the change class is not `code`, which
includes `docs-site`. A change to `website/**` or to generated `docs/**` and
`website/src/generated/*.json` passes the required check `gate` without `check:docs`, the site
build or the e2e tests; those run only in `pages.yml`. AGENTS.md says `main` requires
`common / Security and privacy` and `gate`, and that only planning or prose files skip the
gate. Inferred from the workflow files on 2026-11-29; the branch protection was not queried.

## Acceptance

- The branch protection of `main` is read and recorded in the story's evidence.
- A pull request changing only `website/src/components/**` runs `check:docs` and the site
  build in a required check, or AGENTS.md states the exception and the reason.
- `scripts/planning-only.test.sh` or a new test holds the classification of a website path.
