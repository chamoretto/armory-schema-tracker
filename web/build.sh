#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo rustc --lib --target wasm32-unknown-unknown --profile wasm-release --locked --crate-type cdylib -- -C link-arg=-zstack-size=8388608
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
shell_files=(
  "web/wasm/armory_schema_tracker_bg.wasm"
  "web/wasm/armory_schema_tracker.js"
  "web/index.html"
  "web/main.js"
  "web/manifest.webmanifest"
  "web/favicon.svg"
  "web/favicon.ico"
  "web/favicon.png"
  "web/icon-192.png"
  "web/icon-512.png"
  "web/icon-maskable-512.png"
  "web/apple-touch-icon.png"
)
joined_hashes=""
for file in "${shell_files[@]}"; do
  if [ ! -f "$file" ]; then
    echo "missing web shell file: $file" >&2
    exit 1
  fi
  hash="$(sha256sum "$file" | cut -d' ' -f1 | tr 'a-f' 'A-F')"
  joined_hashes+="$hash"
done
version="$(printf '%s' "$joined_hashes" | sha256sum | cut -c1-16)"
sed "s/__BUILD_VERSION__/$version/g" web/sw.template.js > web/sw.js
echo "Built web/wasm and web/sw.js (version $version). Serve with: python -m http.server 8080 --bind 127.0.0.1 --directory web"
