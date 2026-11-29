#!/bin/sh
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$root"
target_dir=${CARGO_TARGET_DIR:-target}
wasm_bindgen=$(sh scripts/wasm-bindgen-cli.sh install)
cargo build --locked --release --target wasm32-unknown-unknown -p orgspec-sim --target-dir "$target_dir"
"$wasm_bindgen" "$target_dir/wasm32-unknown-unknown/release/orgspec_sim.wasm" \
  --target web --no-typescript --out-dir website/static/simulation
