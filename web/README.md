# Web build

The same Rust/GPUI app compiles to WebAssembly with the official GPUI web
platform (`gpui_platform_web`). The UI, fonts, catalogue, images, salvage icons
and hatch patterns are embedded in the wasm binary; progress is saved to the
browser's `localStorage`.

## Prerequisites

- Rust target: `rustup target add wasm32-unknown-unknown`
- `wasm-bindgen` CLI matching the `wasm-bindgen` crate version in `Cargo.lock`
  (currently 0.2.130), e.g. `cargo binstall wasm-bindgen-cli@0.2.130`
- Node.js/Python only to serve the static files

## Build

```powershell
./web/build.ps1
```

or on bash:

```bash
./web/build.sh
```

This produces `web/wasm/marathon_schema_tracker.js` and
`web/wasm/marathon_schema_tracker_bg.wasm` (generated output is gitignored).

## Run

```bash
python -m http.server 8080 --directory web
```

Open http://localhost:8080. Use a browser with WebGL2 (or WebGPU); the app
falls back to WebGL2 automatically when WebGPU is unavailable.
