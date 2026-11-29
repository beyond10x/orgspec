#!/bin/sh
# Tests of scripts/check-public.sh: a clean tree passes, each check refuses its case, and the
# output names no term of the deny list unless --show is given.

set -eu

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
sut=$here/check-public.sh
work=$(mktemp -d "${TMPDIR:-/tmp}/check-public-test.XXXXXX")
trap 'rm -rf "$work"' EXIT INT TERM

fail() { echo "check-public.test: FAIL: $1" >&2; exit 1; }

# tree <name> : a clean tree
tree() {
  d=$work/$1
  mkdir -p "$d/types" "$d/organizations" "$d/design"
  printf 'format: orgspec-type/1\ntype: sample\norigin: invented\n' > "$d/types/sample.yaml"
  printf 'format: orgspec-organization/1\norganization: bakery\norigin: invented\n' > "$d/organizations/bakery.yaml"
  printf 'Write to someone@example.org. The loopback is 127.0.0.1.\n' > "$d/design/notes.md"
  echo "$d"
}

# expect <exit> <label> <dir> [args...] : run and compare the exit code; output in $work/out
expect() {
  want=$1; label=$2; dir=$3; shift 3
  got=0
  "$sut" --path "$dir" "$@" > "$work/out" 2>&1 || got=$?
  [ "$got" -eq "$want" ] || { cat "$work/out" >&2; fail "$label: exit $got, wanted $want"; }
}

unset ORGSPEC_DENYLIST

d=$(tree clean)
expect 0 "clean tree" "$d"
grep -q 'no deny list' "$work/out" || fail "clean tree: last line does not say that no deny list is set"

d=$(tree origin)
printf 'format: orgspec-type/1\ntype: other\n' > "$d/types/other.yaml"
expect 1 "missing origin" "$d"
grep -q '^origin types/other.yaml:1$' "$work/out" || fail "missing origin: finding not printed"

d=$(tree home)
printf 'see %s/someone/notes\n' /home > "$d/design/path.md"
expect 1 "home path" "$d"
grep -q '^home design/path.md:1$' "$work/out" || fail "home path: finding not printed"

d=$(tree mail)
printf 'ask someone@%s\n' bakery.test > "$d/design/mail.md"
expect 1 "mail address" "$d"
grep -q '^mail design/mail.md:1$' "$work/out" || fail "mail address: finding not printed"

d=$(tree address)
printf 'host 10.%s.3.4\n' 2 > "$d/design/host.md"
expect 1 "address" "$d"
grep -q '^address design/host.md:1$' "$work/out" || fail "address: finding not printed"

# deny list: a substring term, an exact-word term
list=$work/deny.txt
printf '# comment\n\nMillstone\n=mark\n' > "$list"

d=$(tree deny-sub)
printf 'our supplier is the millstone company\n' > "$d/design/a.md"
ORGSPEC_DENYLIST=$list expect 1 "deny substring" "$d"
grep -q '^deny design/a.md:1$' "$work/out" || fail "deny substring: finding not printed"
if grep -q -i 'millstone' "$work/out"; then fail "deny substring: the output names the term"; fi
ORGSPEC_DENYLIST=$list expect 1 "deny substring --show" "$d" --show
grep -q -i 'millstone' "$work/out" || fail "deny substring: --show does not print the line"

d=$(tree deny-word)
printf 'a marker and a remark\n' > "$d/design/b.md"
ORGSPEC_DENYLIST=$list expect 0 "deny exact word, only inside other words" "$d"
printf 'ask Mark\n' > "$d/design/c.md"
ORGSPEC_DENYLIST=$list expect 1 "deny exact word" "$d"
grep -q '^deny design/c.md:1$' "$work/out" || fail "deny exact word: finding not printed"

d=$(tree deny-name)
printf 'nothing\n' > "$d/design/millstone-plan.md"
ORGSPEC_DENYLIST=$list expect 1 "deny file name" "$d"
grep -q '^deny-name design/millstone-plan.md:0$' "$work/out" || fail "deny file name: finding not printed"

d=$(tree deny-missing)
ORGSPEC_DENYLIST=$work/none.txt expect 2 "deny list missing" "$d"

# a git checkout lists its files through git; a name git would quote is still checked
d=$(tree git-names)
git -C "$d" init -q
printf 'see %s/someone/notes\n' /home > "$d/design/caf$(printf '\303\251').md"
printf 'format: orgspec-type/1\ntype: other\n' > "$d/types/$(printf '\303\274').yaml"
printf 'nothing\n' > "$d/design/tab$(printf '\t')name.md"
expect 1 "names git quotes" "$d"
grep -q "^home design/caf$(printf '\303\251').md:1\$" "$work/out" || fail "names git quotes: home finding not printed"
grep -q "^origin types/$(printf '\303\274').yaml:1\$" "$work/out" || fail "names git quotes: origin finding not printed"
[ "$(wc -l < "$work/out")" -eq 3 ] || { cat "$work/out" >&2; fail "names git quotes: wanted 2 findings and the summary"; }

d=$(tree git-newline)
git -C "$d" init -q
printf 'nothing\n' > "$d/design/two
lines.md"
expect 1 "name with a newline" "$d"
grep -q '^name design/two?lines.md:0$' "$work/out" || fail "name with a newline: finding not printed"

# a tree without .git (a copy on a build node) skips what .gitignore ignores, like a checkout
d=$(tree no-git-ignored)
cp "$here/../.gitignore" "$d/.gitignore"
for dir in target website/build website/node_modules/pkg website/.docusaurus \
    website/static/simulation website/test-results .ess-output crates/x/.ess-output; do
  mkdir -p "$d/$dir"
  printf 'see %s/someone/notes\n' /home > "$d/$dir/build.md"
done
printf 'see %s/someone/notes\n' /home > "$d/design/kept.md"
expect 1 "tree without .git, ignored output" "$d"
grep -q '^home design/kept.md:1$' "$work/out" || fail "tree without .git: finding in a kept file not printed"
[ "$(wc -l < "$work/out")" -eq 2 ] || { cat "$work/out" >&2; fail "tree without .git: an ignored file was checked"; }
grep -q ' in 5 file(s)' "$work/out" || { cat "$work/out" >&2; fail "tree without .git: wanted 5 files checked"; }

echo "check-public.test: 14 cases passed"
