# Web build

The same Rust/GPUI app compiles to WebAssembly with the official GPUI web
platform (`gpui_platform_web`). The UI, fonts, catalogue, images, salvage icons
and hatch patterns are embedded in the wasm binary; progress is saved to the
browser's `localStorage`.

## Prerequisites

- Rust target: `rustup target add wasm32-unknown-unknown`
- `wasm-bindgen` CLI matching the `wasm-bindgen` crate version in `Cargo.lock`
  (currently 0.2.130): `cargo install wasm-bindgen-cli --version 0.2.130 --locked`
  (or `cargo binstall wasm-bindgen-cli@0.2.130`)
- Binaryen `wasm-opt` (CI uses release `version_134.a`). Install it from
  https://github.com/WebAssembly/binaryen/releases, or set `WASM_OPT` to the
  `wasm-opt` binary path.
- Node.js/Python only to serve the static files

## Build

```powershell
./web/build.ps1
```

or on bash:

```bash
bash ./web/build.sh
```

This builds the wasm with the size-oriented `wasm-release` Cargo profile
(`opt-level = "z"`, fat LTO, one codegen unit, `panic = "abort"`), runs
`wasm-bindgen` with `--remove-name-section --remove-producers-section`, and
finishes the wasm with `wasm-opt -Oz --strip-debug --strip-producers`. It
produces `web/wasm/armory_schema_tracker.js` and
`web/wasm/armory_schema_tracker_bg.wasm` (generated output is gitignored).
The optimized wasm is about 16.6 MB raw, about 7.2 MB gzip and about 5.5 MB
Brotli; static hosts (including GitHub Pages) apply gzip on the wire.

## Run

```bash
python -m http.server 8080 --bind 127.0.0.1 --directory web
```

Open http://127.0.0.1:8080/. Use a browser with WebGL2 (or WebGPU); the app
falls back to WebGL2 automatically when WebGPU is unavailable.

## Hosting on GitHub Pages

`web/` is a plain static site, so it can be served from GitHub Pages under a
repository subpath such as `https://<owner>.github.io/<repo>/`:

- `index.html`, `main.js` and the favicon links use relative paths.
- `main.js` imports `./wasm/armory_schema_tracker.js`, and wasm-bindgen loads
  the `.wasm` file relative to that module.
- The wasm build is single-threaded, so no `SharedArrayBuffer` and no COOP/COEP
  response headers are required (GitHub Pages cannot set custom headers).
- GitHub Pages serves `.wasm` as `application/wasm`; the optimized binary is
  about 16.6 MB raw (about 7.2 MB gzip on the wire), within the Pages per-file
  limit.
- Progress is saved in `localStorage` per origin, so it is separate from the
  desktop state file.

The workflow `.github/workflows/pages.yml` builds `web/wasm/`, stages the
static files (`index.html`, `main.js`, favicons, `wasm/`, `LICENSE`,
`THIRD_PARTY_NOTICES.md` and `licenses/`) and deploys them with
`actions/deploy-pages` on every push to `main`. Enable it once in the repository
settings: Settings -> Pages -> Build and deployment -> Source: GitHub Actions.
