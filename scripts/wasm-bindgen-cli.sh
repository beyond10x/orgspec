#!/bin/sh
# The wasm-bindgen CLI the site build uses. scripts/wasm-bindgen-cli.pin names its version and the
# SHA-256 of each release archive; the version must equal the wasm-bindgen pin of
# crates/orgspec-sim/Cargo.toml.
#
#   wasm-bindgen-cli.sh check   [--pin FILE] [--manifest FILE]
#       Fail when the pin file's version differs from the manifest's exact wasm-bindgen pin.
#   wasm-bindgen-cli.sh install [--pin FILE] [--dir DIR] [--url BASE] [--triple TRIPLE]
#       Print the path of the pinned CLI under DIR (default ${CARGO_TARGET_DIR:-target}/tools),
#       first downloading the release archive of TRIPLE (default: this machine's) from BASE,
#       checking its SHA-256 and its reported version, when it is not installed there yet.

set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
me=wasm-bindgen-cli

die() {
  echo "$me: $*" >&2
  exit 1
}

[ $# -ge 1 ] || die "usage: $0 check|install [options]"
cmd=$1
shift

pin=$root/scripts/wasm-bindgen-cli.pin
manifest=$root/crates/orgspec-sim/Cargo.toml
dir=${CARGO_TARGET_DIR:-$root/target}/tools
url=https://github.com/wasm-bindgen/wasm-bindgen/releases/download
triple=

while [ $# -gt 0 ]; do
  [ $# -ge 2 ] || die "$1 needs a value"
  case $1 in
    --pin) pin=$2 ;;
    --manifest) manifest=$2 ;;
    --dir) dir=$2 ;;
    --url) url=$2 ;;
    --triple) triple=$2 ;;
    *) die "unknown option $1" ;;
  esac
  shift 2
done

version=$(sed -n 's/^version \([0-9][0-9.]*\)$/\1/p' "$pin")
[ -n "$version" ] && [ "$(printf '%s\n' "$version" | wc -l)" -eq 1 ] \
  || die "$pin names no single version line"

check() {
  crate=$(sed -n 's/^wasm-bindgen = "=\([^"]*\)"$/\1/p' "$manifest")
  [ -n "$crate" ] || die "$manifest has no exact wasm-bindgen pin (wasm-bindgen = \"=<version>\")"
  [ "$crate" = "$version" ] \
    || die "$manifest pins wasm-bindgen $crate, $pin names the CLI $version; change both together"
}

host_triple() {
  [ "$(uname -s)" = Linux ] || die "no release archive is pinned for $(uname -s); see $pin"
  case $(uname -m) in
    x86_64 | amd64) echo x86_64-unknown-linux-musl ;;
    aarch64 | arm64) echo aarch64-unknown-linux-musl ;;
    *) die "no release archive is pinned for $(uname -m); see $pin" ;;
  esac
}

install_cli() {
  check
  [ -n "$triple" ] || triple=$(host_triple)
  bin=$dir/wasm-bindgen-$version-$triple/wasm-bindgen
  if [ -x "$bin" ]; then
    echo "$bin"
    return
  fi
  digest=$(awk -v t="$triple" '$1 == "sha256" && $2 == t { print $3 }' "$pin")
  [ -n "$digest" ] || die "$pin has no SHA-256 for $triple"
  bundle=wasm-bindgen-$version-$triple
  mkdir -p "$dir/$bundle"
  work=$(mktemp -d "$dir/.$bundle.XXXXXX")
  trap 'rm -rf -- "$work"' EXIT
  echo "$me: downloading $bundle.tar.gz" >&2
  curl -fsSL --retry 3 -o "$work/$bundle.tar.gz" "$url/$version/$bundle.tar.gz" \
    || die "download of $url/$version/$bundle.tar.gz failed"
  got=$(sha256sum "$work/$bundle.tar.gz" | cut -d' ' -f1)
  [ "$got" = "$digest" ] || die "SHA-256 of $bundle.tar.gz is $got, $pin names $digest"
  tar -xzf "$work/$bundle.tar.gz" -C "$work" "$bundle/wasm-bindgen"
  reported=$("$work/$bundle/wasm-bindgen" --version)
  [ "$reported" = "wasm-bindgen $version" ] \
    || die "$bundle.tar.gz holds a CLI that reports '$reported', not wasm-bindgen $version"
  mv -f "$work/$bundle/wasm-bindgen" "$bin"
  echo "$bin"
}

case $cmd in
  check) check ;;
  install) install_cli ;;
  *) die "unknown command $cmd; use check or install" ;;
esac
