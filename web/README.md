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
finishes the wasm with `wasm-opt -Oz --strip-debug --strip-producers`. The
library stays `rlib` in `Cargo.toml`; the web build passes
`--crate-type cdylib` to `cargo rustc`, which avoids a Windows `.pdb` filename
collision between the desktop binary and a desktop-built cdylib. It produces
`web/wasm/armory_schema_tracker.js` and
`web/wasm/armory_schema_tracker_bg.wasm` (generated output is gitignored).
The optimized wasm is about 15.7 MB raw, about 7.0 MB gzip and about 5.3 MB
Brotli; static hosts (including GitHub Pages) apply gzip on the wire.

The build also stamps `web/sw.js` from `web/sw.template.js` with a 16-hex
version hash of the complete offline shell (wasm, JS glue, HTML, manifest,
icons). `web/sw.js` is generated and gitignored; keep the shell list in
`sw.template.js`, `build.ps1` and `build.sh` in sync when adding files.

## Offline PWA

- `manifest.webmanifest` declares a standalone app, dark theme colors and
  192/512/maskable icons; `index.html` links the manifest, Apple touch icon and
  app meta tags.
- `main.js` registers `./sw.js` after the app has started (`updateViaCache:
  "none"`), so the first visit is not slowed by precaching.
- The service worker installs all shell files with `cache: "no-cache"` to
  revalidate through the HTTP cache, activates immediately, deletes older
  `armory-shell-*` caches, and serves navigations and precached assets
  cache-first for offline launches.
- Cache storage needs about 16-19 MB per installed version (15.7 MB wasm plus
  shell files); a deploy temporarily keeps the previous cache until activation
  removes it.
- A new deploy changes the stamped `sw.js`, so the browser installs the new
  worker, fetches the new shell, and reloads the page once when the new worker
  takes control (only when a previous worker was already controlling; the
  first install never reloads). Progress stays in `localStorage` across
  offline/online sessions.
- Service workers need HTTPS or `localhost`; `file://` and plain HTTP on a
  remote host will not register one.
- The settings gear is available on web and desktop. "Export state" downloads
  `armory-schema-tracker-state.json` via a Blob/anchor, and "Import state" uses
  a hidden file input + FileReader (with cancel cleanup and a 2 MB cap); both
  work offline and share the same portable format as desktop (`unlocked`,
  `tracked`, `language`).
- The layout still has a 1180 px minimum width, so narrow mobile/portrait PWA
  windows clip; desktop browser windows and desktop installed PWAs work.

Local offline check:

1. Build, then serve `python -m http.server 8080 --bind 127.0.0.1 --directory web`.
2. Open `http://127.0.0.1:8080/` once and wait until `navigator.serviceWorker.ready`
   (and the shell is cached in DevTools -> Application -> Cache Storage).
3. Stop the server, reload the page, and confirm the app still opens from cache.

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
  about 15.7 MB raw (about 7.0 MB gzip on the wire), within the Pages per-file
  limit.
- Progress is saved in `localStorage` per origin, so it is separate from the
  desktop state file.

The workflow `.github/workflows/pages.yml` builds `web/wasm/` and `web/sw.js`,
stages the static files (`index.html`, `main.js`, `manifest.webmanifest`,
`sw.js`, favicons, PWA icons, `wasm/`, `LICENSE`, `THIRD_PARTY_NOTICES.md` and
`licenses/`) and deploys them with `actions/deploy-pages` on every push to
`main`. Enable it once in the repository settings: Settings -> Pages -> Build
and deployment -> Source: GitHub Actions.
