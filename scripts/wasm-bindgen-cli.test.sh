#!/bin/sh
# Tests of scripts/wasm-bindgen-cli.sh: the version check against the crate pin and the
# install of the CLI. The install cases read a fake release archive through file://, so no
# case makes a network request.

set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
sut=$root/scripts/wasm-bindgen-cli.sh

fail() {
  echo "wasm-bindgen-cli.test: $1" >&2
  exit 1
}

mkdir -p "$root/target"
work=$(mktemp -d "$root/target/wasm-bindgen-cli-test.XXXXXX")
trap 'rm -rf -- "$work"' EXIT

sh "$sut" check || fail "the pin of the repository differs from crates/orgspec-sim/Cargo.toml"

version=$(sed -n 's/^version \(.*\)$/\1/p' "$root/scripts/wasm-bindgen-cli.pin")
[ -n "$version" ] || fail "scripts/wasm-bindgen-cli.pin names no version"

sed 's/^wasm-bindgen = "=[^"]*"/wasm-bindgen = "=0.0.1"/' "$root/crates/orgspec-sim/Cargo.toml" \
  > "$work/mismatched.toml"
grep -q '^wasm-bindgen = "=0.0.1"$' "$work/mismatched.toml" || fail "could not write the mismatched manifest"
if sh "$sut" check --manifest "$work/mismatched.toml" 2> "$work/err"; then
  fail "a manifest that pins another wasm-bindgen passes the check"
fi
grep -q '0.0.1' "$work/err" || fail "the refusal does not name the pin of the manifest"

grep -v '^wasm-bindgen = ' "$root/crates/orgspec-sim/Cargo.toml" > "$work/unpinned.toml"
if sh "$sut" check --manifest "$work/unpinned.toml" 2>/dev/null; then
  fail "a manifest without a wasm-bindgen pin passes the check"
fi

printf 'wasm-bindgen = "0.2.129"\n' > "$work/loose.toml"
if sh "$sut" check --manifest "$work/loose.toml" 2>/dev/null; then
  fail "a manifest that does not pin wasm-bindgen exactly passes the check"
fi

grep -v '^version ' "$root/scripts/wasm-bindgen-cli.pin" > "$work/noversion.pin"
if sh "$sut" check --pin "$work/noversion.pin" 2>/dev/null; then
  fail "a pin file without a version passes the check"
fi

# A fake release: <base>/<version>/wasm-bindgen-<version>-<triple>.tar.gz holding a
# wasm-bindgen that prints the version it was made for.
release() {
  rv=$1 printed=$2 triple=$3
  bundle="wasm-bindgen-$rv-$triple"
  mkdir -p "$work/src/$bundle" "$work/releases/$rv"
  printf '#!/bin/sh\necho "wasm-bindgen %s"\n' "$printed" > "$work/src/$bundle/wasm-bindgen"
  chmod +x "$work/src/$bundle/wasm-bindgen"
  tar -czf "$work/releases/$rv/$bundle.tar.gz" -C "$work/src" "$bundle"
  sha256sum "$work/releases/$rv/$bundle.tar.gz" | cut -d' ' -f1
}

triple=x86_64-unknown-linux-musl
good=$(release 9.9.1 9.9.1 "$triple")
printf 'version 9.9.1\nsha256 %s %s\n' "$triple" "$good" > "$work/good.pin"

mkdir -p "$work/path"
printf '#!/bin/sh\necho "wasm-bindgen 0.0.0"\n' > "$work/path/wasm-bindgen"
chmod +x "$work/path/wasm-bindgen"

install() {
  printf 'wasm-bindgen = "=%s"\n' "$(sed -n 's/^version //p' "$1")" > "$work/crate.toml"
  PATH="$work/path:$PATH" sh "$sut" install --pin "$1" --manifest "$work/crate.toml" \
    --dir "$work/tools" --url "file://$work/releases" --triple "$triple"
}

if PATH="$work/path:$PATH" sh "$sut" install --pin "$work/good.pin" --dir "$work/tools" \
  --url "file://$work/releases" --triple "$triple" 2>/dev/null > /dev/null; then
  fail "the install runs although the pin file and the manifest name different versions"
fi

bin=$(install "$work/good.pin") || fail "the install of a verified archive fails"
case "$bin" in
  "$work/tools/"*) ;;
  *) fail "the CLI is not installed under the tool directory: $bin" ;;
esac
[ -x "$bin" ] || fail "the installed CLI is not executable: $bin"
[ "$("$bin" --version)" = "wasm-bindgen 9.9.1" ] || fail "the installed CLI is not the pinned version"

rm -rf "$work/releases/9.9.1"
again=$(install "$work/good.pin") || fail "a second install downloads again instead of using the installed CLI"
[ "$again" = "$bin" ] || fail "a second install names another path: $again"

release 9.9.2 9.9.2 "$triple" > /dev/null
release 9.9.5 9.9.5 "$triple" > /dev/null
printf 'version 9.9.2\nsha256 %s %064d\n' "$triple" 0 > "$work/wrong-digest.pin"
if install "$work/wrong-digest.pin" 2> "$work/err" > /dev/null; then
  fail "an archive whose SHA-256 differs from the pin is installed"
fi
grep -qi 'sha-256\|sha256' "$work/err" || fail "the refusal of a wrong digest does not say so"
[ -z "$(find "$work/tools" -path '*9.9.2*' -name wasm-bindgen)" ] \
  || fail "a refused archive left a wasm-bindgen in the tool directory"

lying=$(release 9.9.3 9.9.4 "$triple")
printf 'version 9.9.3\nsha256 %s %s\n' "$triple" "$lying" > "$work/lying.pin"
if install "$work/lying.pin" 2>/dev/null > /dev/null; then
  fail "a CLI that reports another version than the pin is installed"
fi

printf 'version 9.9.5\nsha256 aarch64-unknown-linux-musl %s\n' "$good" > "$work/other-triple.pin"
if install "$work/other-triple.pin" 2> "$work/err" > /dev/null; then
  fail "a pin without a digest for the triple installs anyway"
fi
grep -q "$triple" "$work/err" || fail "the refusal of a missing triple does not name it"

echo "wasm-bindgen-cli.test: passed"
