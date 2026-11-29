#!/bin/sh
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
package=$root/scripts/release-package.sh
workflow=$root/.github/workflows/release.yml
version=$(sh "$package" version)
targets=$(sh "$package" targets)

mkdir -p "$root/target"
work=$(mktemp -d "$root/target/release-test.XXXXXX")
trap 'rm -rf -- "$work"' EXIT
export SOURCE_DATE_EPOCH=946684800

fail() {
  echo "release.test: $1" >&2
  exit 1
}

expect_failure() {
  case_name=$1
  shift
  if "$@" > "$work/out" 2>&1; then
    fail "$case_name succeeded"
  fi
}

set -- $targets
[ "$#" = 6 ] || fail "expected six targets"
for target in x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu \
  x86_64-unknown-linux-musl aarch64-unknown-linux-musl \
  aarch64-apple-darwin x86_64-pc-windows-msvc; do
  printf '%s\n' "$targets" | grep -Fxq "$target" || fail "missing target $target"
done
matrix=$(awk '/^[[:space:]]+- target:/ { print $3 }' "$workflow")
[ "$(printf '%s\n' "$matrix" | sort)" = "$(printf '%s\n' "$targets" | sort)" ] \
  || fail "release workflow matrix differs from the release targets"
! grep -Eq 'contents: write|secrets\.|github\.token|GITHUB_TOKEN|gh release create' "$workflow" \
  || fail "release artifact workflow requests publication credentials"

binary=$work/orgspec
printf '#!/bin/sh\ncase "$1" in\n' > "$binary"
printf '  --version) echo "orgspec %s" ;;\n' "$version" >> "$binary"
printf '  type) [ -f "$3" ] ;;\n  check)\n' >> "$binary"
printf '    [ -f "$2" ] && exit 0\n    [ -f "$4" ] || exit 2\n    echo agent_without_accountable_human\n    exit 1 ;;\n  *) exit 2 ;;\nesac\n' >> "$binary"
chmod 755 "$binary"

expect_failure "invalid version" sh "$package" assets "v$version"
expect_failure "invalid target" sh "$package" archive "$version" unknown "$binary" "$work/dist"
expect_failure "wrong packaged version" sh "$package" smoke 99.99.99 x86_64-unknown-linux-gnu "$binary" "$work/smoke"
expect_failure "missing release archives" sh "$package" sums "$version" "$work"
ln -s "$binary" "$work/link"
expect_failure "symlink input" sh "$package" archive "$version" x86_64-unknown-linux-gnu "$work/link" "$work/dist"
sh "$package" smoke "$version" x86_64-unknown-linux-gnu "$binary" "$work/smoke"

for target in $targets; do
  sh "$package" archive "$version" "$target" "$binary" "$work/dist" > /dev/null
done
sh "$package" sums "$version" "$work/dist"
sh "$package" verify "$version" "$work/dist"
actual=$(find "$work/dist" -maxdepth 1 -type f -printf '%f\n' | LC_ALL=C sort)
expected=$(sh "$package" assets "$version" | LC_ALL=C sort)
[ "$actual" = "$expected" ] || fail "archive filenames differ from the asset list"

linux=orgspec-$version-x86_64-unknown-linux-musl
windows=orgspec-$version-x86_64-pc-windows-msvc
touch -d '@1600000000' "$binary"
sh "$package" archive "$version" x86_64-unknown-linux-musl "$binary" "$work/repacked" > /dev/null
sh "$package" archive "$version" x86_64-pc-windows-msvc "$binary" "$work/repacked" > /dev/null
cmp -s "$work/dist/$linux.tar.gz" "$work/repacked/$linux.tar.gz" || fail "tar.gz bytes varied"
cmp -s "$work/dist/$windows.zip" "$work/repacked/$windows.zip" || fail "zip bytes varied"

tar -xOzf "$work/dist/$linux.tar.gz" "$linux/types/agent-operated.yaml" > "$work/data"
cmp -s "$work/data" "$root/types/agent-operated.yaml" || fail "tar.gz did not preserve a public type"
unzip -p "$work/dist/$windows.zip" "$windows/organizations/broken/agent_without_accountable_human.yaml" > "$work/data"
cmp -s "$work/data" "$root/organizations/broken/agent_without_accountable_human.yaml" \
  || fail "zip did not preserve a public negative example"
unzip -p "$work/dist/$windows.zip" "$windows/orgspec.exe" > "$work/data"
cmp -s "$work/data" "$binary" || fail "zip did not preserve the binary"

printf 'tampered\n' >> "$work/dist/$linux.tar.gz"
expect_failure "checksum mismatch" sh "$package" verify "$version" "$work/dist"
cp "$work/repacked/$linux.tar.gz" "$work/dist/$linux.tar.gz"
mkdir "$work/extra"
printf 'extra\n' > "$work/extra/extra.txt"
(cd "$work/extra" && zip -q "$work/dist/$windows.zip" extra.txt)
sh "$package" sums "$version" "$work/dist"
expect_failure "unexpected archive member" sh "$package" verify "$version" "$work/dist"
cp "$work/repacked/$windows.zip" "$work/dist/$windows.zip"
mkdir "$work/changed"
tar -xzf "$work/repacked/$linux.tar.gz" -C "$work/changed"
changed=$work/changed/$linux/types/agent-operated.yaml
printf '\n# different bytes\n' >> "$changed"
tar -C "$work/changed" -czf "$work/dist/$linux.tar.gz" "$linux"
sh "$package" sums "$version" "$work/dist"
expect_failure "altered public document" sh "$package" verify "$version" "$work/dist"
rm "$changed"
ln -s regulated.yaml "$changed"
tar -C "$work/changed" -czf "$work/dist/$linux.tar.gz" "$linux"
sh "$package" sums "$version" "$work/dist"
expect_failure "symlink archive member" sh "$package" verify "$version" "$work/dist"
grep -Fq 'irregular archive members' "$work/out" || fail "symlink was not refused before extraction"

copy=$work/without-git
mkdir -p "$copy/scripts"
cp -R "$root/types" "$root/organizations" "$copy/"
cp "$root/LICENSE" "$root/README.md" "$root/Cargo.toml" "$root/CHANGELOG.md" "$copy/"
cp "$package" "$copy/scripts/"
[ ! -e "$copy/.git" ] || fail "the copy has a .git"
GIT_CEILING_DIRECTORIES=$work sh "$copy/scripts/release-package.sh" archive "$version" \
  x86_64-unknown-linux-musl "$binary" "$work/without-git-dist" > /dev/null \
  || fail "packaging failed in a tree without .git"
cmp -s "$work/repacked/$linux.tar.gz" "$work/without-git-dist/$linux.tar.gz" \
  || fail "a tree without .git packaged other documents"

sh "$root/scripts/release-paths.sh" "$binary"
printf '/%s/builder/source.rs\n' home > "$work/path"
expect_failure "runner home in binary" sh "$root/scripts/release-paths.sh" "$work/path"

echo "release.test: scripts, matrix, checksums, inventory and reproducibility passed"
