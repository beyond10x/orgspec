#!/bin/sh
# The documentation site UX loop (ux/README.md).
#
#   scripts/ux.sh check                              gates + ratchet; the step fails over 120 s (site build excluded)
#   scripts/ux.sh round <n>                          gates in round mode, then ux/rounds/R-nn/
#   scripts/ux.sh ratchet [--update] [--decision <id>]
#                                                    the ratchet over the results of the last run
#   scripts/ux.sh inputs                             the sources the build check watches, one per line
#
# check and round build the site first (task docs) when website/build is missing or older than its sources.
# Locally run it in the build pool: `slot --here --tokens 6 task ux`.
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
web="$root/website"
budget=120
# The site build's sources: website/build is stale when a file under one of them is newer (build_if_stale).
inputs="docs design types kpis organizations crates/orgspec-sim website/src website/static website/docusaurus.config.ts
  website/sidebars.ts website/legacy-links.cjs website/package-lock.json website/product.json"

ux_ts() {
  node --experimental-strip-types --disable-warning=ExperimentalWarning --disable-warning=MODULE_TYPELESS_PACKAGE_JSON "$web/ux/tools/ux.ts" "$@"
}

build_if_stale() {
  if [ ! -d "$web/node_modules/@playwright/test" ]; then
    echo "ux: installing the site's dependencies (npm ci)"
    npm --prefix "$web" ci
  fi
  stale=
  if [ ! -f "$web/build/index.html" ]; then
    stale="website/build is missing"
  else
    # $inputs unquoted: the list splits on white space (no entry holds a space).
    newer=$(cd "$root" && find $inputs -newer website/build/index.html -type f -print 2>/dev/null | head -n 1)
    [ -z "$newer" ] || stale="$newer is newer than website/build"
  fi
  if [ -n "$stale" ]; then
    echo "ux: building the site ($stale)"
    (cd "$root" && task docs)
  fi
}

run_gates() {
  rm -rf "$web/ux/.out"
  st=0
  (cd "$web" && npx --no-install playwright test -c ux/playwright.config.ts) || st=$?
  ux_ts slowest
  return $st
}

cmd=${1:-}
[ $# -eq 0 ] || shift
case "$cmd" in
  check)
    build_if_stale
    start=$(date +%s)
    st=0
    run_gates || st=$?
    if [ $st -eq 0 ]; then ux_ts gate || st=$?; fi
    elapsed=$(( $(date +%s) - start ))
    echo "ux: step took ${elapsed} s (budget ${budget} s)"
    if [ "$elapsed" -gt "$budget" ]; then
      echo "ux: the step ran over its budget of ${budget} s" >&2
      [ $st -ne 0 ] || st=1
    fi
    exit $st
    ;;
  round)
    n=${1:?"usage: scripts/ux.sh round <n>"}
    build_if_stale
    st=0
    UX_MODE=round run_gates || st=$?
    if [ $st -ne 0 ]; then
      echo "ux: the gates failed in round mode; the round is written from what ran" >&2
    fi
    UX_MODE=round ux_ts round "$n"
    exit $st
    ;;
  ratchet)
    ux_ts ratchet "$@"
    ;;
  inputs)
    for i in $inputs; do echo "$i"; done
    ;;
  *)
    echo "usage: scripts/ux.sh check | round <n> | ratchet [--update] [--decision <id>] | inputs" >&2
    exit 2
    ;;
esac
