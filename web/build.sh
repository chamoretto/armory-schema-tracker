#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo rustc --lib --target wasm32-unknown-unknown --profile wasm-release --locked -- -C link-arg=-zstack-size=8388608
wasm-bindgen target/wasm32-unknown-unknown/wasm-release/armory_schema_tracker.wasm \
  --out-dir web/wasm --target web --no-typescript \
  --remove-name-section --remove-producers-section
wasm_opt="${WASM_OPT:-wasm-opt}"
if ! [ -x "$wasm_opt" ] && ! command -v "$wasm_opt" >/dev/null 2>&1; then
  echo "wasm-opt not found; install Binaryen or set WASM_OPT to the wasm-opt binary" >&2
  exit 1
fi
wasm="web/wasm/armory_schema_tracker_bg.wasm"
"$wasm_opt" -Oz \
  --enable-mutable-globals \
  --enable-nontrapping-float-to-int \
  --enable-bulk-memory \
  --enable-sign-ext \
  --enable-reference-types \
  --enable-multivalue \
  --enable-bulk-memory-opt \
  --enable-call-indirect-overlong \
  --strip-debug \
  --strip-producers \
  "$wasm" -o "$wasm.opt"
mv "$wasm.opt" "$wasm"
echo "Built web/wasm. Serve with: python -m http.server 8080 --bind 127.0.0.1 --directory web"
