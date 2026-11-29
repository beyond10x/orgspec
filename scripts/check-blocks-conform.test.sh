#!/bin/sh
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
script=$root/scripts/check-blocks-conform.sh

fail() {
  echo "check-blocks-conform.test: $1" >&2
  exit 1
}

[ "$(env -u BLOCKS_CONFORM_CACHE -u XDG_CACHE_HOME HOME=/u sh "$script" --cache-dir)" = /u/.cache/orgspec/blocks-conform-suites ] \
  || fail "without XDG_CACHE_HOME the cache is not under the home's .cache"
[ "$(env -u BLOCKS_CONFORM_CACHE XDG_CACHE_HOME=/x CARGO_TARGET_DIR=/t sh "$script" --cache-dir)" = /x/orgspec/blocks-conform-suites ] \
  || fail "the cache does not follow XDG_CACHE_HOME, or follows CARGO_TARGET_DIR, which is one per worktree"
[ "$(BLOCKS_CONFORM_CACHE=/elsewhere XDG_CACHE_HOME=/x sh "$script" --cache-dir)" = /elsewhere ] \
  || fail "BLOCKS_CONFORM_CACHE does not name the cache"

mkdir -p "$root/target"
work=$(mktemp -d "$root/target/check-blocks-conform-test.XXXXXX")
trap 'rm -rf -- "$work"' EXIT

i=0
while [ "$i" -lt 6 ]; do
  printf '{}\n' > "$work/stale-$i.json"
  printf 'log\n' > "$work/stale-$i.json.log"
  touch -d "@$((1000000000 + i))" "$work/stale-$i.json"
  i=$((i + 1))
done
BLOCKS_CONFORM_CACHE=$work sh "$script" --prune
kept=$(find "$work" -maxdepth 1 -name '*.json' | wc -l)
[ "$kept" = 4 ] || fail "prune kept $kept suites, not 4"
[ ! -e "$work/stale-0.json" ] && [ ! -e "$work/stale-1.json.log" ] && [ -e "$work/stale-5.json" ] \
  || fail "prune did not drop the two least recently used suites with their logs"

printf 'specification:\n  - a.yaml\nscenarios:\n  - scenarios/one.yaml\n  - scenarios/two.yaml\njobs: 1\n' > "$work/inputs.yaml"
printf '{"scenarios":{"org.a/authored/one":{},"org.a/authored/two":{},"org.a/synth/x":{}}}\n' > "$work/whole.json"
printf '{"scenarios":{"org.a/authored/one":{},"org.a/synth/x":{}}}\n' > "$work/short.json"
sh "$script" --authored "$work/whole.json" "$work/inputs.yaml" \
  || fail "a suite with every listed scenario is refused"
if sh "$script" --authored "$work/short.json" "$work/inputs.yaml" 2> "$work/short.err"; then
  fail "a suite that lacks a listed scenario passes"
fi
grep -q 'lists 2 scenario(s) and the suite holds 1 authored' "$work/short.err" \
  || fail "the refusal does not name both counts: $(cat "$work/short.err")"

echo "check-blocks-conform.test: cache location, pruning and the authored count passed"
