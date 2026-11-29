#!/bin/sh
# Run the conformance suite of the building blocks (blocks/) on ESS's interpreter, with every
# authored scenario that blocks/ess-inputs.yaml lists, inside the gate's budget.
#
# Synthesis is the expensive part and running the suite the cheap one (the slow lane prints both
# times). So the suite is synthesized once per state of its sources, in the slow lane
# (`task slow:blocks`, `--slow`) and never in the gate, and kept in a cache on disk, keyed by
# the digest of those sources:
#
#   <cache>/<digest>.json
#
# The record. blocks-suite.digest is committed and names the digest of the sources and the
# SHA-256 of the suite synthesized from them:
#
#   sources <digest>
#   suite <sha256 of <cache>/<digest>.json>
#
# The slow lane writes it when the sources changed and compares a fresh synthesis with it when
# they did not. The gate synthesizes nothing: it refuses when the record names other sources,
# when the cache holds no suite of the record's sources, and when the cached suite is not the
# one the record names; each refusal names `task slow:blocks`. On build-1d, 2026-11-29, a
# synthesis took 66-111 s (1131 to 1143 scenarios) and the gate around it 117-172 s; the budget is
# 120 s. BLOCKS_CONFORM_RECORD names another record (for a test of this script).
#
# <cache> is BLOCKS_CONFORM_CACHE, else $XDG_CACHE_HOME/orgspec/blocks-conform-suites (default
# ~/.cache/orgspec/blocks-conform-suites): one cache per user and machine, so every worktree and
# every run on a build node reads it. A suite is about 32 MB; the cache keeps the 4 used last. CI
# sets BLOCKS_CONFORM_CACHE inside the tree and keeps it with actions/cache under the digest.
# Files of one run (report, accounting, the list) stay in target/blocks-conform/.
#
# The digest is the SHA-256 over the synthesis line below, the `ess --version` line,
# blocks/ess-inputs.yaml and every file it lists under `specification:` and `scenarios:`, each
# with its path. The suite is not committed.
#
# `--scenarios blocks` reads the `scenarios:` list of blocks/ess-inputs.yaml, so authored
# scenarios in any directory below blocks/ are compiled into the suite.
#
# Known failures. blocks/known-failing.txt lists, by exact id, the synthesized scenarios that
# fail on the interpreter because the scenario is wrong, each group under a `# root:` line that
# is its reason. The list is not part of the digest. For each run it is bound to the suite, the
# specification and the `ess` executable as an `ess-known-failures/1` declaration
# (target/blocks-conform/known-failures.json) and passed with `--known-failing`; `ess` writes
# which failures it names and which it does not (target/blocks-conform/accounting.json) and
# keeps its own verdict and exit status. A listed scenario is never counted as passed.
# BLOCKS_CONFORM_KNOWN names another list (for a test of this script).
#
# The verdict is read from the report and the accounting, not from the exit status of `ess`.
# All four hold, or the script fails:
#   - the run covered the suite: as many scenarios reported as the suite holds, and more than 0;
#   - no scenario ended error, unsupported or skipped;
#   - every failed scenario is on the list;
#   - every other scenario passed.
#
#   check-blocks-conform.sh           run the cached suite the record names; synthesize nothing
#   check-blocks-conform.sh --slow    synthesize afresh, compare it with the record when the record
#                                     names these sources and bytes with the cached suite of the
#                                     same digest when there is one, keep it, write the record when
#                                     the sources changed, then run it
#   check-blocks-conform.sh --record <suite>
#                                     write the record of the current sources and <suite>
#   check-blocks-conform.sh --digest  print the digest
#   check-blocks-conform.sh --cache-dir  print the cache directory
#   check-blocks-conform.sh --prune   drop all but the 4 suites of the cache used last
#   check-blocks-conform.sh --authored <suite> <inputs>
#                                     fail unless the suite holds every scenario <inputs> lists
#
# Exit status:
#   0  every scenario passed or is a listed known failure
#   1  a scenario that is not listed failed, or one ended error, unsupported or skipped, or the
#      run did not cover the suite, or synthesis dropped an authored scenario; or --slow found a
#      cached suite or a record that differs from a fresh synthesis; or the gate found a record
#      of other sources, no cached suite of the record's sources, or a cached suite that is not
#      the recorded one
#   2  synthesis failed; the list is malformed; or `ess` refused the list: a listed scenario
#      passed (take it off the list) or is not in the suite
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$root"

spec=blocks
work=target/blocks-conform
cache=${BLOCKS_CONFORM_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/orgspec/blocks-conform-suites}
keep=4
jobs=${BLOCKS_CONFORM_JOBS:-4}
known=${BLOCKS_CONFORM_KNOWN:-$spec/known-failing.txt}
record=${BLOCKS_CONFORM_RECORD:-blocks-suite.digest}
synth="ess verify conform synthesize --path $spec --scenarios $spec --compact --strict-requires"

mode=${1:-run}
case $mode in
  run | --slow | --record | --digest | --cache-dir | --prune | --authored) ;;
  *) echo "check-blocks-conform: unknown argument $mode" >&2; exit 2 ;;
esac

# authored <suite> <inputs>: synthesis drops an authored scenario it refuses (one that names a
# command, view, field or state the blocks do not declare) and still exits 0, so such a scenario
# would never run. Fails unless the suite holds as many authored scenarios as <inputs> lists.
authored() {
  in_suite_authored=$(jq -r '[.scenarios | keys[] | select(test("/authored/"))] | length' "$1")
  listed_authored=$(awk '/^scenarios:/ { on = 1; next } /^[a-z_]+:/ { on = 0 } on && /^  - / { n++ } END { print n + 0 }' "$2")
  if [ "$in_suite_authored" -ne "$listed_authored" ]; then
    echo "check-blocks-conform: $2 lists $listed_authored scenario(s) and the suite holds $in_suite_authored authored; synthesis refused the others (see $1.log)" >&2
    return 1
  fi
}

if [ "$mode" = --authored ]; then
  authored "$2" "$3"
  exit $?
fi

# prune: keep the $keep suites of the cache used last, by modification time; drop the rest.
prune() {
  [ -d "$cache" ] || return 0
  ls -t "$cache"/*.json 2>/dev/null | tail -n +$((keep + 1)) | while IFS= read -r old; do
    rm -f -- "$old" "$old.log"
  done
}

case $mode in
  --cache-dir) echo "$cache"; exit 0 ;;
  --prune) prune; exit 0 ;;
esac

# The files the suite is made of, relative to blocks/: ess-inputs.yaml and its two lists.
sources() {
  echo ess-inputs.yaml
  awk '/^(specification|scenarios):/ { on = 1; next } /^[a-z_]+:/ { on = 0 } on && /^  - / { sub(/^  - /, ""); print }' \
    "$spec/ess-inputs.yaml"
}

digest() {
  {
    printf '%s\n' "$synth"
    ess --version
    sources | while IFS= read -r file; do
      printf '%s %s\n' "$(sha256sum < "$spec/$file" | cut -d' ' -f1)" "$file"
    done
  } | sha256sum | cut -d' ' -f1
}

missing=$(sources | while IFS= read -r file; do [ -f "$spec/$file" ] || echo "$spec/$file"; done)
if [ -n "$missing" ]; then
  echo "check-blocks-conform: listed in $spec/ess-inputs.yaml and missing: $missing" >&2
  exit 2
fi
key=$(digest)
if [ "$mode" = --digest ]; then
  echo "$key"
  exit 0
fi
suite=$cache/$key.json

sha() {
  sha256sum < "$1" | cut -d' ' -f1
}

# recorded <field>: the value of <field> (sources or suite) in the record; empty without one.
recorded() {
  [ -f "$record" ] || return 0
  awk -v field="$1" '$1 == field { print $2 }' "$record"
}

# write_record <suite>: the record of the current sources and <suite>, written in one move.
write_record() {
  printf 'sources %s\nsuite %s\n' "$key" "$(sha "$1")" > "$record.$$"
  mv -f "$record.$$" "$record"
}

if [ "$mode" = --record ]; then
  [ -f "${2:-}" ] || { echo "check-blocks-conform: --record needs a suite file" >&2; exit 2; }
  write_record "$2"
  exit 0
fi

# The gate synthesizes nothing. It runs the cached suite the record names, or refuses.
if [ "$mode" = run ]; then
  have=$(recorded sources)
  if [ "$have" != "$key" ]; then
    echo "check-blocks-conform: $record names the sources ${have:-(none)} and blocks/ are $key; the gate does not synthesize: run \`task slow:blocks\`, then commit $record" >&2
    exit 1
  fi
  if [ ! -f "$suite" ]; then
    echo "check-blocks-conform: the suite of $key is not in the cache $cache; the gate does not synthesize: run \`task slow:blocks\`" >&2
    exit 1
  fi
  if [ "$(sha "$suite")" != "$(recorded suite)" ]; then
    echo "check-blocks-conform: the cached suite $suite is not the suite $record names: run \`task slow:blocks\`" >&2
    exit 1
  fi
fi

mkdir -p "$work" "$cache"
report=$work/report.json
listed=$work/known-failing.tsv
declaration=$work/known-failures.json
accounting=$work/accounting.json

# store <file>: move a synthesized suite and its log into the cache under its digest. The copy
# lands under a name of its own first, so a run beside this one never reads half a suite.
store() {
  cp "$1" "$cache/.$key.$$.json"
  cp "$1.log" "$cache/.$key.$$.json.log"
  mv -f "$cache/.$key.$$.json.log" "$suite.log"
  mv -f "$cache/.$key.$$.json" "$suite"
  rm -f "$1" "$1.log"
}

# synthesize <file>: write a fresh suite into <file>, its log beside it.
synthesize() {
  start=$(date +%s)
  if ! $synth --jobs "$jobs" --out "$1" > "$1.log" 2>&1; then
    tail -n 20 "$1.log" >&2
    echo "check-blocks-conform: synthesis failed: $synth" >&2
    exit 2
  fi
  echo "check-blocks-conform: synthesized in $(( $(date +%s) - start )) s: $(tail -n 1 "$1.log")"
}

if [ "$mode" = --slow ]; then
  synthesize "$work/fresh.json"
  if [ "$(recorded sources)" = "$key" ]; then
    if [ "$(sha "$work/fresh.json")" = "$(recorded suite)" ]; then
      echo "check-blocks-conform: a fresh synthesis is the suite $record names"
    else
      echo "check-blocks-conform: a fresh synthesis differs from the suite $record names for the same sources" >&2
      exit 1
    fi
  fi
  if [ -f "$suite" ]; then
    if cmp -s "$work/fresh.json" "$suite"; then
      echo "check-blocks-conform: the cached suite $suite is byte for byte a fresh synthesis"
    else
      echo "check-blocks-conform: the cached suite $suite differs from a fresh synthesis of the same sources" >&2
      exit 1
    fi
  fi
  store "$work/fresh.json"
  if [ "$(recorded sources)" != "$key" ]; then
    write_record "$suite"
    echo "check-blocks-conform: wrote $record for the sources $key: commit it"
  fi
else
  touch "$suite"
  echo "check-blocks-conform: suite $key from the cache $cache, the one $record names"
fi

prune

# The list as `<id><TAB><reason>` lines in id order. An id needs a `# root:` line above it.
: > "$listed.raw"
if [ -f "$known" ]; then
  if ! awk -v file="$known" '
    /^# root: / { reason = substr($0, 9); next }
    /^#/ || /^[[:space:]]*$/ { next }
    reason == "" { printf "check-blocks-conform: %s:%d: an id above the first `# root:` line\n", file, NR | "cat 1>&2"; bad = 1; next }
    /[[:space:]]/ { printf "check-blocks-conform: %s:%d: an id holds no blank\n", file, NR | "cat 1>&2"; bad = 1; next }
    { printf "%s\t%s\n", $0, reason }
    END { exit bad }
  ' "$known" > "$listed.raw"; then
    exit 2
  fi
fi
LC_ALL=C sort "$listed.raw" > "$listed"
rm -f "$listed.raw"
twice=$(cut -f1 "$listed" | uniq -d)
if [ -n "$twice" ]; then
  echo "check-blocks-conform: listed twice in $known: $twice" >&2
  exit 2
fi

# One read of the suite: the specification digest it was synthesized from, and its size.
set -- $(jq -r '"\(.provenance.spec_digest) \(.scenarios | length)"' "$suite")
spec_digest=$1
in_suite=$2
authored "$suite" "$spec/ess-inputs.yaml" || exit 1

rm -f "$declaration" "$accounting"
status=0
if [ -s "$listed" ]; then
  jq -Rn \
    --arg implementation "interpreted $(ess --version | cut -d' ' -f2)" \
    --arg build "sha256:$(sha256sum < "$(command -v ess)" | cut -d' ' -f1)" \
    --arg spec_digest "$spec_digest" \
    --arg suite_digest "sha256:$(sha256sum < "$suite" | cut -d' ' -f1)" \
    --arg tracking "$known" '
      {
        failures: [inputs | split("\t") | {reason: .[1], scenario: .[0], tracking: $tracking}],
        format: "ess-known-failures/1",
        implementation: $implementation,
        implementation_build: $build,
        spec_digest: $spec_digest,
        suite_digest: $suite_digest
      }' < "$listed" > "$declaration"
  ess verify conform run --target interpreted --path "$spec" --suite "$suite" --strict-requires \
    --report-format 2 --report-out "$report" \
    --known-failing "$declaration" --accounting-out "$accounting" > "$work/run.txt" 2>&1 || status=$?
else
  ess verify conform run --target interpreted --path "$spec" --suite "$suite" --strict-requires \
    --report-format 2 --report-out "$report" > "$work/run.txt" 2>&1 || status=$?
fi

# 0 and 1 are a run with a report. Anything else wrote none: `ess` refused the list or the suite.
case $status in
  0 | 1) ;;
  *)
    grep -v '^Requires an empty logical' "$work/run.txt" | tail -n 5 >&2
    echo "check-blocks-conform: exit $status: no run; when a scenario of $known passed, take it off the list; output $work/run.txt" >&2
    exit 2
    ;;
esac

set -- $(jq -r '.counts | "\(.total) \(.passed) \(.failed) \(.error) \(.unsupported) \(.skipped)"' "$report")
total=$1
passed=$2
failed=$3
error=$4
unsupported=$5
skipped=$6
if [ -f "$accounting" ]; then
  known_failed=$(jq '.known_failed | length' "$accounting")
  jq -r '.unexpected_failed[] | "  failed \(if type == "object" then .scenario else . end)"' "$accounting"
else
  known_failed=0
  jq -r '.outcomes.failed[] | "  failed \(.)"' "$report"
fi
unlisted=$(( failed - known_failed ))
jq -r '(.outcomes.error[] | "  error \(.)"), (.outcomes.unsupported[] | "  unsupported \(.)"), (.outcomes.skipped[] | "  skipped \(.)")' "$report"

verdict=0
if [ "$total" -eq 0 ] || [ "$total" -ne "$in_suite" ]; then
  echo "check-blocks-conform: the run reported $total scenario(s) and the suite holds $in_suite" >&2
  verdict=1
fi
if [ $(( error + unsupported + skipped )) -ne 0 ]; then
  echo "check-blocks-conform: $error error, $unsupported unsupported, $skipped skipped: none of them is a pass" >&2
  verdict=1
fi
if [ "$unlisted" -ne 0 ]; then
  echo "check-blocks-conform: $unlisted failed scenario(s) not listed in $known" >&2
  verdict=1
fi
if [ $(( passed + known_failed )) -ne "$total" ]; then
  echo "check-blocks-conform: $passed passed and $known_failed known failing do not make $total" >&2
  verdict=1
fi
[ "$verdict" = 0 ] || echo "check-blocks-conform: exit $verdict; report $report, output $work/run.txt" >&2
echo "check-blocks-conform: $total scenarios: $passed passed, $known_failed known failing ($known), $unlisted failed and not listed, $error error, $unsupported unsupported"
exit "$verdict"
