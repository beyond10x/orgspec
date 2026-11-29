#!/bin/sh
# Print the ten slowest tests from the output of `cargo nextest run` (status lines such as
# "PASS [   0.123s] (4/176) orgspec::main cases::name"). It reads the output, not nextest's
# junit.xml: on a build node that file stays on the node.
# Usage: slowest-tests.sh <file holding the output of cargo nextest run>
# Exits 1, naming the file, when the file is missing or holds no test timing.

set -u
LC_ALL=C
export LC_ALL

log=${1:?usage: slowest-tests.sh <file holding the output of cargo nextest run>}
if [ ! -f "$log" ]; then
  echo "slowest-tests: $log is missing" >&2
  exit 1
fi

list=$(sed -n -E 's/^[[:space:]]*[A-Z-]+ \[ *([0-9]+\.[0-9]+)s\] (\( *[0-9]+\/[0-9]+\) )?(.*[^[:space:]])[[:space:]]*$/\1 \3/p' "$log" \
  | sort -u | sort -rn | head -10)
if [ -z "$list" ]; then
  echo "slowest-tests: no test timings in $log" >&2
  exit 1
fi
echo "test: the ten slowest tests (seconds)"
printf '%s\n' "$list"
