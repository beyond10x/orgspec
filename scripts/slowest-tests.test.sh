#!/bin/sh
# Tests of the ten-slowest list the test step prints from the output of cargo-nextest.

set -u

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
sut=$here/slowest-tests.sh
root=$(CDPATH= cd -- "$here/.." && pwd)
mkdir -p "$root/target"
work=$(mktemp -d "$root/target/slowest-tests-test.XXXXXX")
trap 'rm -rf -- "$work"' EXIT
fail=0
cases=0

check() {
  c_name=$1 c_want=$2 c_got=$3
  cases=$((cases + 1))
  if [ "$c_got" != "$c_want" ]; then
    printf 'slowest-tests.test: FAIL: %s\n--- wanted\n%s\n--- got\n%s\n' "$c_name" "$c_want" "$c_got" >&2
    fail=1
  fi
}

{
  printf '%s\n' \
    '    Finished `test` profile [unoptimized] target(s) in 0.02s' \
    '────────────' \
    ' Nextest run ID 750f7392 with nextest profile: default' \
    '    Starting 13 tests across 2 binaries' \
    '        PASS [   0.007s] (1/13) orgspec-sim tests::a' \
    '        PASS [   0.011s] (2/13) orgspec-sim tests::b' \
    '        PASS [   0.002s] (3/13) orgspec-sim tests::c' \
    '        PASS [   1.250s] (4/13) orgspec::main cases::d' \
    '        PASS [   0.217s] (5/13) orgspec::main cases::narrowing::e' \
    '        SLOW [> 60.000s] (6/13) orgspec::main cases::f' \
    '     TIMEOUT [  60.003s] (6/13) orgspec::main cases::f' \
    '        PASS [   0.050s] (  7/13) orgspec::main cases::g' \
    '        FAIL [   0.004s] (8/13) orgspec::main cases::h' \
    '        PASS [  12.500s] (9/13) orgspec::main cases::i' \
    '        PASS [   0.030s] (10/13) orgspec::main cases::j' \
    '        PASS [   0.020s] (11/13) orgspec::main cases::k' \
    '        PASS [   0.001s] (12/13) orgspec::main cases::l' \
    '        PASS [   0.163s] orgspec::main cases::m' \
    '────────────' \
    '     Summary [  60.400s] 13 tests run: 11 passed, 1 failed, 1 timed out, 0 skipped' \
    '     TIMEOUT [  60.003s] (6/13) orgspec::main cases::f' \
    '        FAIL [   0.004s] (8/13) orgspec::main cases::h'
} > "$work/run.txt"

got=$("$sut" "$work/run.txt" 2>&1)
code=$?
check "exit of a run with timings" 0 "$code"
check "the ten slowest of a run" "test: the ten slowest tests (seconds)
60.003 orgspec::main cases::f
12.500 orgspec::main cases::i
1.250 orgspec::main cases::d
0.217 orgspec::main cases::narrowing::e
0.163 orgspec::main cases::m
0.050 orgspec::main cases::g
0.030 orgspec::main cases::j
0.020 orgspec::main cases::k
0.011 orgspec-sim tests::b
0.007 orgspec-sim tests::a" "$got"

printf '%s\n' '    Finished `test` profile [unoptimized] target(s) in 0.02s' > "$work/none.txt"
got=$("$sut" "$work/none.txt" 2>&1)
code=$?
check "exit of a run without timings" 1 "$code"
check "message of a run without timings" "slowest-tests: no test timings in $work/none.txt" "$got"

got=$("$sut" "$work/missing.txt" 2>&1)
code=$?
check "exit of a missing file" 1 "$code"
check "message of a missing file" "slowest-tests: $work/missing.txt is missing" "$got"

if [ "$fail" -ne 0 ]; then
  exit 1
fi
echo "slowest-tests.test: $cases cases passed"
