# Contributing

Default branch: `main`. Keep the history readable: Conventional Commits
(`feat:`, `fix:`, `docs:`, `test:`, `chore:`, ...), see the
[specification](https://www.conventionalcommits.org/en/v1.0.0/). A squash
merge uses the PR title as the commit subject, so write PR titles as
Conventional Commit subjects too.

Informational issues are welcome. Spawn locations ("this thing spawns there"),
price or tier corrections, ordering, description or art fixes and other
catalogue reports use the "Informational / Data Report" issue form. You do not
need to write code, and a source link is optional; in-game screenshots or
community references help verify the report. Issue forms apply the `bug`,
`enhancement` and `data` labels; create `data` in the repository settings if it
does not exist yet.

Read [AGENTS.md](AGENTS.md) before changing code or data: it documents the
module layout, catalogue rules and the workflow checklist.

## Checks before opening a PR

```sh
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
```

Web changes also need the wasm build:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked   # keep in sync with Cargo.lock
cargo check --lib --target wasm32-unknown-unknown --locked
# install Binaryen 134 (`wasm-opt`) or set WASM_OPT; CI downloads version_134.a
./web/build.ps1                            # Windows; or bash ./web/build.sh
```

`cargo binstall wasm-bindgen-cli@0.2.130` is an optional faster alternative
when `cargo-binstall` is installed. Then serve `web/` with
`python -m http.server 8080 --bind 127.0.0.1 --directory web` and smoke-test
the page in a browser (WebGL2 or WebGPU) when UI code changed.
Desktop-visible changes should also pass `cargo build --release`.

## Project rules that matter

- Keep the catalogue invariants in sync: 566 items (506 schema items + 60
  unique weapons), 29 defaults, 477 trackable items, 740 schema tiers. Adding
  or removing items means updating
  `data/items.json` (display/section/sort order), `src/model/tests.rs`,
  `data/spawns.json`, `README.md` and `data/README.md` together.
- Spawn reports belong in `data/spawns.json` keyed by item id; use `Any Map` /
  `Various Containers` only for map-agnostic reports. Informational issues are
  accepted even when they have no source; maintainers verify what they can.
- Keep art within the memory limits in AGENTS.md (alpha-cropped, never
  upscaled, longest side <= 192 px for items, <= 512 px for weapons, <= 96 px
  for salvage icons). GPUI keeps every decoded image for the session, so
  oversized art costs RAM and slows the grid.
- Reference art with `self.asset_image(...)` / `self.pattern_image(...)` so
  desktop disk loading and web embedded loading both work. Never commit
  `target/` or `web/wasm/`.
- No `panic!()` or new unchecked `unwrap()` in fallible library code; keep
  validation at trust boundaries and error handling that prevents state loss.
- New or updated dependencies use exact `=x.y.z` pins and must build for both
  desktop and `wasm32-unknown-unknown`. Do not enable nightly-only or
  multi-threaded wasm features.
- No section-bar comment banners in Rust sources; comments only where code is
  complex, and in one line where possible. Do not use en/em dashes in comments
  or docs; use `-`.
- Keep the legal and fair-use notes accurate: Bungie ownership notice in
  `README.md`, the app footer and `data/README.md`; third-party asset licenses
  in `THIRD_PARTY_NOTICES.md`; no official Marathon or Bungie logo; the app
  icon is Phosphor `blueprint` and the settings gear is Phosphor `gear-six`
  (MIT License, see `assets/icons/LICENSE-phosphor.txt`); the GitHub link uses
  the GitHub Octicons mark (MIT License, see
  `assets/icons/LICENSE-octicons.txt`); do not put a Bungie game name in the
  visible title. The project stays non-commercial: no ads, sales,
  subscriptions or donation solicitation.
- Do not commit personal details, usernames, secrets, machine names, temp
  state files, screenshots from a real saved state, or absolute local paths.
  Use relative paths and keep scratch files under the ignored `.ai/` folder.

## AI assistance

This project is developed with AI agents (see `AGENTS.md`). If you used an AI
assistant in your PR, say so in the description and be ready to explain the
code and verify it yourself. AI-assisted informational reports are fine too;
check that the data claim is plausible and say how it was verified when you
can.

## Changelog automation (git-cliff)

The `Unreleased` section of `CHANGELOG.md` is kept in step with history
automatically:

```sh
git config core.hooksPath .githooks
```

`.githooks/post-commit` runs `git-cliff` after every commit and folds the
refreshed file into that commit by amending. The hook skips rebase, cherry-pick
and merge sequences, never re-enters its own amend (guarded by
`ARMORY_CHANGELOG_HOOK`), and does nothing on machines without `git-cliff`
(`cargo install --locked git-cliff`, `winget`, or GitHub release binaries).
The changelog is commit-based: each entry is one commit subject line, and
released sections link the commit SHA; `Unreleased` entries stay plain because
their SHAs are not final yet.

A squash merge takes the PR title as the commit subject, so write PR titles as
Conventional Commits subjects (`fix(state): ...`, `feat(ui): ...`). `cliff.toml`
groups entries by type; a title that is not conventional lands in `Other`
instead of being dropped (`filter_unconventional = false`).

## Local CI gate

CI runs the same gates in `.github/workflows/ci.yml`:

- `desktop (windows)`: fmt, clippy, build and test with stable Rust.
- `web (wasm)`: builds `web/wasm/` with `wasm-bindgen` 0.2.130 on a Linux
  runner. Web is cross-platform; prebuilt desktop binaries are Windows-only.
  Linux and macOS desktop builds are not supported and no prebuilt binaries are
  provided for them, though the desktop app can technically be built from
  source.

Run the same commands locally before pushing; checking only one target is not
enough. There are no automated UI tests: for visual or behavioural changes
launch the desktop app with an isolated `ARMORY_TRACKER_STATE` file (or the web
build) and verify the affected category, item, search, badges, tier prices,
spawns, topbar GitHub/update buttons, settings import/export state and
`Ctrl+F` / `/` shortcuts. Web/PWA
changes: build the web bundle, load it once over `http://127.0.0.1` or HTTPS,
wait for the service worker cache, stop the server and confirm a reload still
opens offline; also check that a new build stamps a new `web/sw.js` version and
replaces the old `armory-shell-*` cache. Desktop update logic is covered by
`tests/update_mock.rs` against a local mock releases API; for manual checks run
`python scripts/mock-update-api.py --port 8877` and use `--repo-url
http://127.0.0.1:8877/testowner/testrepo` with `armory-schema-tracker update
[--check] --repo-url ...`. The ignored memory report test can be run
single-threaded:

```sh
cargo test memory_report -- --ignored --test-threads=1 --nocapture
```

Prefer feature branches with pull requests: `ci.yml` runs on `pull_request`, so
`main` stays releasable.

## Web deployment (GitHub Pages)

The web build is a static bundle (`web/`), so it can be hosted on GitHub Pages.
All asset paths are relative, the wasm is single-threaded (no COOP/COEP headers
needed) and the page works under a repository subpath such as
`https://<owner>.github.io/<repo>/`. Generated `web/wasm/` stays ignored; the
`pages` workflow builds it and deploys the staged site on every push to `main`.

One-time setup: repository Settings -> Pages -> Build and deployment -> Source:
GitHub Actions. No custom headers or backend are needed.

## Release routine (maintainers)

Run on `main` with a clean tree. The steps mirror
`.github/workflows/release.yml`; the workflow only runs on GitHub, so run the
CI gate before pushing.

1. Pick the version: in `0.y.z` the minor version goes up for features, the
   patch version for fixes. Bump `version` in `Cargo.toml` (or
   `cargo set-version 0.1.1`) and keep the matching `Cargo.lock` entry.

2. Run the CI gate after the bump:

   ```sh
   cargo fmt --all --check
   cargo clippy --all-targets --all-features -- -D warnings
   cargo test --all-targets
   ./web/build.ps1   # Windows; or bash ./web/build.sh
   ```

3. Regenerate the changelog from history, naming the tag that is about to be
   created:

   ```sh
   git-cliff --tag v0.1.1 -o CHANGELOG.md
   ```

   Check that `## [Unreleased]` comes first, sections use Keep a Changelog
   group names, and the header marker `<!-- git-cliff: end of header -->`
   appears once. Commit the release with `Cargo.toml`, `Cargo.lock` and
   `CHANGELOG.md`, tag it with an annotated tag, and push:

   ```sh
   git add Cargo.toml Cargo.lock CHANGELOG.md
   git commit -m "chore(release): prepare for v0.1.1"
   git tag -a v0.1.1 -m "v0.1.1"
   git push origin main --follow-tags
   ```

   The tag must match `Cargo.toml`'s version (the workflow checks `v<version>`).
   Pushing the tag starts the release workflow. It publishes:

   - `armory-schema-tracker-<tag>-x86_64-pc-windows-msvc.zip` (desktop exe,
     `assets/`, `README.md`, `LICENSE`, `THIRD_PARTY_NOTICES.md`);
   - `armory-schema-tracker-<tag>-x86_64-pc-windows-msvc.exe` (raw desktop exe
     used by the in-app self-updater; `self_update` selects this asset and never
     the zip);
   - `armory-schema-tracker-<tag>-web.zip` (`index.html`, `main.js`,
     `manifest.webmanifest`, generated `sw.js`, favicons, PWA icons, `wasm/`,
     `README.md`, `LICENSE`, `THIRD_PARTY_NOTICES.md`, `licenses/`);
   - `SHA256SUMS` covering the desktop zip, raw exe and web zip;
   - release notes generated from `cliff.toml`.

4. Verify what GitHub published: download the assets, run
   `sha256sum -c SHA256SUMS`, smoke-run the desktop exe and serve the web
   bundle once.

5. To republish notes or assets without moving the tag: Actions -> `release` ->
   Run workflow, and pass the tag. Never move a tag that was already pushed:
   consumers pin on it.
