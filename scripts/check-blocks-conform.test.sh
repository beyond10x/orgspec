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

key=$(sh "$script" --digest)
mkdir -p "$work/cache"
printf '{}\n' > "$work/suite.json"
BLOCKS_CONFORM_RECORD=$work/record sh "$script" --record "$work/suite.json" \
  || fail "--record refused a suite"
[ "$(cat "$work/record")" = "$(printf 'sources %s\nsuite %s' "$key" "$(sha256sum < "$work/suite.json" | cut -d' ' -f1)")" ] \
  || fail "the record does not name the digest of the sources and of the suite: $(cat "$work/record")"

cp "$work/suite.json" "$work/cache/$key.json"
printf 'sources %s\nsuite %s\n' "$(printf other | sha256sum | cut -d' ' -f1)" "$(sha256sum < "$work/suite.json" | cut -d' ' -f1)" > "$work/stale"
if BLOCKS_CONFORM_RECORD=$work/stale BLOCKS_CONFORM_CACHE=$work/cache timeout 30 sh "$script" 2> "$work/stale.err"; then
  fail "a record of other sources passes"
fi
grep -q 'run `task slow:blocks`' "$work/stale.err" \
  || fail "a record of other sources is not refused with the slow lane named: $(cat "$work/stale.err")"

printf '[]\n' > "$work/cache/$key.json"
if BLOCKS_CONFORM_RECORD=$work/record BLOCKS_CONFORM_CACHE=$work/cache timeout 30 sh "$script" 2> "$work/other.err"; then
  fail "a cached suite that is not the recorded one passes"
fi
grep -q 'is not the suite' "$work/other.err" \
  || fail "a cached suite that is not the recorded one is not refused as such: $(cat "$work/other.err")"

rm -f "$work/cache/$key.json"
if BLOCKS_CONFORM_RECORD=$work/record BLOCKS_CONFORM_CACHE=$work/cache timeout 30 sh "$script" 2> "$work/miss.err"; then
  fail "a cache miss passes"
fi
grep -q 'is not in the cache' "$work/miss.err" \
  || fail "a cache miss is not refused with the slow lane named: $(cat "$work/miss.err")"
[ -z "$(ls -A "$work/cache")" ] || fail "a cache miss wrote into the cache: $(ls -A "$work/cache")"

echo "check-blocks-conform.test: cache location, pruning, the authored count and the suite record passed"
