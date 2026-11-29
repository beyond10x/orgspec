#!/bin/sh
# Tests of the change classification shared by the code and site gates.

set -u

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
sut=$here/planning-only.sh
fail=0
cases=0

# expect <exit> <path>... : feed the paths and compare the exit code
expect() {
  want=$1; shift
  cases=$((cases + 1))
  printf '%s\n' "$@" | "$sut" >/dev/null
  got=$?
  if [ "$got" != "$want" ]; then
    echo "planning-only.test: FAIL: exit $got, wanted $want, for: $*" >&2
    fail=1
  fi
}

expect 0 README.md
expect 0 design/draft.md CHANGELOG.md
expect 0 .engineering/planning/story/one.md .engineering/project.yaml
expect 0 AGENTS.md
expect 1 blocks/4-authority/decision.yaml
expect 1 README.md crates/orgspec/src/check.rs
expect 1 design/building-blocks.md types/regulated.yaml
expect 1 organizations/bakery-cooperative.yaml
expect 1 kpis/catalogue.yaml
expect 1 .github/workflows/gate.yml
expect 1 Taskfile.yml
expect 1 blocks-suite.digest
expect 1 scripts/planning-only.sh
expect 1 docs/getting-started.md
expect 1 design/building-blocks.md design/organization-types.md
expect 1 kpis/README.md
expect 1 ""

class() {
  want=$1; shift
  cases=$((cases + 1))
  got=$(printf '%s\n' "$@" | "$sut" --class)
  if [ "$got" != "$want" ]; then
    echo "planning-only.test: FAIL: class $got, wanted $want, for: $*" >&2
    fail=1
  fi
}

class planning README.md design/types.md .engineering/story.yaml research/notes.txt
class docs-site docs/getting-started.md README.md
class docs-site website/docusaurus.config.ts
class docs-site docs/blocks/decision.md website/src/generated/sidebar.json
class docs-site design/building-blocks.md
class docs-site design/organization-types.md
class docs-site kpis/README.md
class code docs/getting-started.md crates/orgspec-docs/src/main.rs
class code crates/orgspec/README.md
class code blocks/system.yaml
class code .github/workflows/pages.yml
class code ''

cases=$((cases + 1))
"$sut" extra </dev/null >/dev/null 2>&1
got=$?
[ "$got" = 2 ] || { echo "planning-only.test: FAIL: an argument gave exit $got, wanted 2" >&2; fail=1; }

[ "$fail" = 0 ] && echo "planning-only.test: $cases cases pass"
exit "$fail"
