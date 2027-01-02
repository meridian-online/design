#!/usr/bin/env bash
# Build the gallery for the browser: the real components the published component
# pages draw as Brightfield's. Writes `gallery_web.js` and `gallery_web_bg.wasm`
# into the directory given, `target/pages/live` by default, where
# `scripts/build-pages.py` looks for them.
#
# Needs the `wasm32-unknown-unknown` target and the `wasm-bindgen` tool, at the
# version in Cargo.lock: the two halves refuse each other at any other.
#
#   rustup target add wasm32-unknown-unknown
#   cargo install wasm-bindgen-cli --version <the version this prints> --locked
set -euo pipefail
cd "$(dirname "$0")/.."

out="${1:-target/pages/live}"
wanted="$(awk '$0 == "name = \"wasm-bindgen\"" { getline; gsub(/"/, "", $3); print $3; exit }' Cargo.lock)"
tool="${WASM_BINDGEN:-wasm-bindgen}"
found="$("$tool" --version 2>/dev/null | awk '{ print $2 }' || true)"
if [ "$found" != "$wanted" ]; then
  echo "build-live: wasm-bindgen $wanted is needed, and ${found:-none} was found" >&2
  exit 1
fi

cargo build --package gallery-web --target wasm32-unknown-unknown --profile web
mkdir -p "$out"
"$tool" --target web --no-typescript --out-dir "$out" \
  target/wasm32-unknown-unknown/web/gallery_web.wasm
echo "build-live: $(du -k "$out/gallery_web_bg.wasm" | cut -f1) KB in $out"
