#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo rustc --lib --target wasm32-unknown-unknown --release -- -C link-arg=-zstack-size=8388608
wasm-bindgen target/wasm32-unknown-unknown/release/marathon_schema_tracker.wasm \
  --out-dir web/wasm --target web --no-typescript
echo "Built web/wasm. Serve with: python -m http.server 8080 --directory web"
