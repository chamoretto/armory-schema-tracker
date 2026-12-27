# AGENTS.md - Working on The Armory (Armory Schema Tracker)

This repository is a Rust desktop + web application built with **GPUI** and
**GPUI Kit**. It renders an Armory-styled database of Marathon items and tracks
extracted schemas.

Read this file before making changes. Keep every path relative to the repository
root. Do **not** put personal details, usernames, absolute local paths, machine
names, or secrets in repository files or commits.

## General rules

- Use technical English. Do not use emoji.
- Use comments only for complex or non-obvious code. Prefer clear code over commentary.
- Do not use en/em dashes in code comments or docs; use `-`.
- Keep scratch scripts, screenshots and temporary state files out of tracked
  files and the repository root; `.ai/` is ignored and can be used for temporary
  scratch files.
- Read economically: locate definitions with `rg`/grep and read only the lines
  you need; read whole files only when you must understand them as a whole.
- Make the smallest complete change that fully solves the task, including
  callers, tests, fixtures, data and docs it affects.
- Do not introduce `panic!`/new unchecked `unwrap()` in fallible library code.
  Keep trust-boundary validation and error handling.
- Group Rust imports in this order, with a blank line between groups:

  ```rust
  use std::...;

  use external_crate::...;

  use super::...;
  use crate::...;
  ```

  Keep `super` before `crate`. Run `cargo fmt --all` after editing; rustfmt sorts
  imports within each group and preserves the blank-line groups.

### Dependency rules

- Pin dependencies with exact versions (`=x.y.z`) when adding or updating them.
- Use standard library or existing crates before adding a new dependency.
- Check both desktop and `wasm32-unknown-unknown` targets when touching shared
  code or dependencies. Prefer crates that work on both without nightly Rust.

### Git

- Isolate risky or exploratory work in a branch or worktree; keep the main line
  stable.
- Use Conventional Commits (`feat:`, `fix:`, `docs:`, `style:`, `refactor:`,
  `perf:`, `chore:`) for new commits.
- Never commit generated output (`target/`, `web/wasm/`, `web/sw.js`), scratch
  files, temporary state files, personal names, secrets, machine names or
  absolute local paths. Use relative paths in repository files.

---

## Quick start

```sh
cargo run                 # desktop dev build
cargo test --all-targets  # model/data/i18n + update mock tests
cargo build --release     # desktop release binary
```

### Interactive CLI flags

The desktop binary accepts these flags (useful for opening a specific screen):

```sh
cargo run -- --category implants --select implant-head-pinata
cargo run -- --category consumables
cargo run -- --search optic
```

- `--category`: `weapons`, `shields_backpacks`, `consumables`, `implants`,
  `cores`, `salvage`, or `carri`.
- `--select`: item id (opens the Featured/detail panel for that item).
- `--search`: initial cross-category search query.
- `--no-update`: skip the desktop background release check.
- `--repo-url <owner/repo | URL>`: point the desktop updater at a fork, moved
  repository or mock API.
- `update [--check] [--force] [--repo-url <URL>]`: desktop self-update CLI.
  Exit codes: `0` up to date / installed, `1` update available with `--check`,
  `2` trouble. Cargo-managed installs are refused unless `--force`.
- `ARMORY_TRACKER_NO_UPDATE=1` (or `true`/`yes`/`on`) disables the startup
  check for that run. The settings gear "Do not check updates" checkbox
  persists `no_update` in `TrackerState` and hides the update button. Checking
  runs once after startup (and on manual retry or re-enabling updates), not on
  a timer.

### State / assets overrides

- `ARMORY_TRACKER_STATE=/path/to/state.json` isolates progress + tracked
  items (use a temp/scratch file when testing UI so real state is untouched).
- `ARMORY_TRACKER_ASSETS=/path/to/assets` overrides the desktop asset folder.
- Desktop state otherwise lives at:
  - Windows: `%APPDATA%\armory-schema-tracker\state.json`
  - macOS/Linux: `$HOME/.local/share/armory-schema-tracker/state.json`
- Web state is stored in browser `localStorage` under
  `armory-schema-tracker-state`.

### Scrolling and keyboard

- Mouse wheel scrolls the item grid, sidebar, and Featured panel.
- `Ctrl+F` or `/` focuses search; `Esc` clears search, then closes selection.
- Pressing plain `F` does **not** hijack focus.
- Clicking a card body only selects it. Schema changes happen only through the
  card checkbox badges, per-tier Featured buttons, and Track toggle.
- Clicking a non-default badge must restore root focus so shortcuts keep
  working (`window.focus(&this.focus_handle, cx)`).

---

## Architecture

```
src/main.rs          Desktop entrypoint: CLI parsing, window bootstrap, fonts
src/lib.rs           Shared library root (desktop + wasm)
src/ui.rs            Palette, font names/loading, theme, rarity + badge helpers
src/i18n.rs          Fluent loader, locale enum, data label/item translation helpers, bilingual search haystacks
locales/en/app.ftl   English UI copy
locales/ru/app.ftl   Russian UI copy
locales/ru/data.ftl  Russian item/section/rarity/spawn/salvage overlays
src/app/mod.rs       AppView struct, state mutations, persistence, Render impl
src/app/layout.rs    Top bar, header/search box, footer
src/app/sidebar.rs   Category nav, Tracked for Search list, Track button
src/app/content.rs   Section grouping, scrollable card grid, empty state
src/app/cards.rs     Item card: art, gradient, checkboxes, eye badge, label
src/app/featured.rs  Featured panel shell + idle/legend view
src/app/detail.rs    Item detail: preview, status, action buttons, prices, spawns
src/app/update_ui.rs Desktop topbar update button state and async checks (desktop only)
src/app/state_io.rs  Desktop/web state import/export (file dialogs, Blob/FileReader)
src/update.rs        Desktop release check, self-update, update CLI (desktop only)
scripts/mock-update-api.py  Local mock GitHub releases API for manual update testing
tests/update_mock.rs End-to-end desktop update CLI tests against a mock API
src/model/mod.rs     Shared catalogue constants + module re-exports
src/model/item.rs    Item/DataFile, ijson loader, categories, search/fold
src/model/unlock.rs  Per-tier unlock keys, toggle logic, stats
src/model/prices.rs  Credits/salvage price rules, formatting, salvage names
src/model/spawns.rs  Spawn types + spawns.json parser
src/model/stats.rs   Mod/chip/implant stats + effects + stats.json parser + rows
src/model/state.rs   TrackerState load/save, import/export validation (desktop/web)
src/model/alloc_counter.rs  Counting allocator for the ignored memory test
src/model/tests.rs   Data/model regression tests
src/assets.rs        Web AssetSource (embedded images + kit icons)
src/web.rs           wasm-bindgen `run()` entrypoint
build.rs             Generates embedded asset table for wasm builds
web/                 Static web shell, PWA assets/templates, build scripts, README
data/                items.json, spawns.json, stats.json, provenance README, source .ods
assets/              item/weapon images, salvage price icons, fonts, patterns
docs/screenshots/    UI captures
```

The crate is both a library (`armory_schema_tracker`) and a desktop binary.
`Cargo.toml` builds the library as an `rlib`; the web build compiles it as a
`cdylib` for wasm-bindgen.

---

## Data model and rules

### Catalogue counts and invariants

Current dataset invariants (asserted in `src/model/tests.rs`):

- **566 items** (506 schema items + 60 unique weapons), **29 defaults**,
  **477 trackable items**, **740 schema tiers** (stats count schema tiers, not
  base items; unique weapons have no schemas and are not trackable).
- Every item has a unique `id` and an image path.
- `data/items.json` is stored in display/section/sort order. The UI groups
  contiguous rows by `category` + `section`.
- `data/items.json`, `data/spawns.json` and `data/stats.json` are embedded at
  compile time (`include_str!`). Editing them requires rebuilding.

If you add/remove items, update all of these together:

1. `data/items.json` (order matters for sections/sorting).
2. Counts/rules in `src/model/tests.rs`.
3. `data/spawns.json` if ids are removed/renamed.
4. Counts/rules in `README.md`, `data/README.md`, and any UI copy.
5. Run `cargo test` (spawn validation catches unknown ids).

### Categories and sections

Sections and their order are exact game order (see
`armory_sections_and_sorting_follow_game_order`):

- **Weapons:** `UNIQUE WEAPONS` -> `STANDARD WEAPONS` -> `WEAPONS` -> `WEAPON CHIP MODS` ->
  `WEAPON OPTIC MODS` -> `WEAPON MAGAZINE MODS` -> `WEAPON MUZZLE MODS` ->
  `WEAPON FOREGRIP MODS` -> `SPECIALIZED WEAPON MODS`.
- **Shields/Backpacks:** `BACKPACKS` -> `SHIELDS`.
- **Consumables:** `STANDARD CONSUMABLES` -> `STANDARD EQUIPMENT` ->
  `CONSUMABLES` -> `GRENADES` -> `GADGETS` -> `KEYS`.
- **Implants:** `STANDARD IMPLANTS` -> `HEAD IMPLANTS` -> `TORSO IMPLANTS` ->
  `LEG IMPLANTS`.
- **Cores:** `STANDARD CORES` -> `DESTROYER/RECON/VANDAL/TRIAGE/ASSASSIN/THIEF/`
  `SENTINEL/BISHOP CORES`.

Sorting rules:

- Fixed-order sections: `UNIQUE WEAPONS`, `STANDARD WEAPONS`,
  `STANDARD CONSUMABLES`, `STANDARD EQUIPMENT`, `STANDARD IMPLANTS`,
  `STANDARD CORES`, plus `CONSUMABLES` (explicit list below). `UNIQUE WEAPONS`
  keeps rhea grouping order and starts folded via `collapsed_sections`.
- `CONSUMABLES` exact order: Panacea Kit, Self-Revive, Cardio Kick, Energy Amp,
  Advanced Patch Kit, Advanced Shield Charge, Advanced OS Debug,
  Advanced Mechanic's Kit, Signal Jammer, Anti-Virus Pack.
- Everything else sorts common -> rare then accent-folded name.
- `WEAPONS` puts large weapon tiles first, compact weapons on a fresh row.
- All **implants are markable** (no `default: true` implants).
  `STANDARD IMPLANTS` is three UI-only `ROTATION ITEM` placeholders; common
  implants live in their Head/Torso/Leg sections and show a greyed
  `DEFAULT (IN ARMOURY ROTATION)` notice above their tier controls.
- Current standard/default items are mostly weapons, chips, backpacks,
  consumables, equipment, and cores. `default: true` items are hatched,
  non-trackable, and excluded from progress stats.

### Multi-tier schema tracking

- An item with more than one `schema_tiers` entry is multi-tier. Each tier is
  persisted independently in `unlocked` with key `"{item_id}::{tier}"`.
- Single-tier/non-multi items keep the plain `item_id` key.
- **Legacy compatibility:** a plain id for a multi-tier item means all tiers
  unlocked; toggling one tier expands to explicit keys first.
- `unlock_tiers()` / `display_tiers()` in `src/ui.rs` decide which tiers get
  checkboxes/badges. Multi-tier cards get one equal-width badge under each top
  rarity stripe; the Featured panel gets one button per tier.
- `stats_for()` in `src/model/unlock.rs` counts schema tiers. Keep
  `dataset_has_expected_shape` and the README counts in sync.

### Prices

`src/model/prices.rs::tier_price(item, tier)` is the source of truth:

- Credits format via `format_credits` (`500`, `1.2k`, `4k`, `8.2k`).
- Salvage prices use `Price::Salvage { qty, icon }` with icons in
  `assets/salvage/<icon>.webp`; `salvage_name(icon)` provides the full tooltip
  name.
- Mods and chips share the mod slot price rules.
- Implant prices depend on the slot section (Head/Torso/Leg) and rarity; all
  Standard/common implants cost 2 Unstable Gel and show a `STANDARD` price row.
- Unknown prices return `None` and render as `-` (e.g. Superior shields,
  Prestige backpacks, some consumable tiers).
- Prices render in the `SCHEMA TIERS` vertical rows in `src/app/detail.rs`
  (tier name left, qty + 40x40 icon tile right, hover tooltip with full name).
- Any price change: update `tier_price` and
  `tier_prices_match_armory_economy`; any new salvage icon: add the image and
  the `salvage_name` arm.

### Spawns

- `data/spawns.json` is keyed by item id with arrays of
  `{ map, event?, tier?, note? }`.
- Currently populated for weapons, mods, chips, backpacks, consumables,
  implants, cores, equipment, keys, and shield notes; items without reports
  show `NO SPAWN DATA YET`.
- `spawn_data_is_valid_and_uses_known_items` validates known ids, non-empty
  maps, and key rule assertions. Update both data and assertions when rules
  change.
- Use `Any Map` / `Various Containers` only when the source report is
  map-agnostic; keep concrete map/event chips otherwise.

### Images and assets

- Asset dimensions drive RAM: GPUI decodes each loaded image to full RGBA and
  keeps it cached for the session. Item cards render all items at once.
  Keep item art alpha-cropped, never upscaled, longest side <= 192 px; weapons
  <= 512 px wide; salvage icons cropped and <= 96 px; healing consumables keep
  their padded 160 px canvas.
- Card/preview images use `.size_full().aspect_ratio(box_w / box_h).object_fit(Contain)`
  inside a fixed box. GPUI otherwise sizes the image from its natural aspect
  ratio and lets tall art overflow. Always set an explicit box aspect ratio.
- Desktop loads images from `assets/` on disk. Web embeds everything through
  `build.rs` -> `OUT_DIR/embedded_assets.rs` and `src/assets.rs::AppAssets`.
  When referencing art in UI code, use `self.asset_image(relative)` /
  `self.pattern_image(name)` rather than `PathBuf` directly so desktop and web
  both work.
- Adding image/pattern/salvage/arrow/icon files needs no manual list edit:
  `build.rs` scans `assets/items`, `assets/weapons`, `assets/salvage`,
  `assets/patterns`, `assets/arrows`, `assets/icons`. Then rebuild wasm so the
  embedded table refreshes. Inline status icons (`status_toxin.png`,
  `status_overheat.png`, `status_frost.png`) and unique-mod card images come
  from rhea.sarl.
- App icon: Phosphor Icons `blueprint` (fill) under
  `assets/icons/phosphor-blueprint-fill.svg`; settings gear: Phosphor Icons
  `gear-six` (fill) under `assets/icons/phosphor-gear-six-fill.svg` via
  `ICON_SETTINGS`; both share the MIT license in
  `assets/icons/LICENSE-phosphor.txt`. `assets/icons/app-icon.svg` and
  `app-icon.ico` (multi-size) are the branded dark-tile version; `build.rs`
  compiles the `.ico` into Windows executables with `rc.exe` (resource ID 1,
  which GPUI loads as the window/taskbar icon). Web favicon files live in
  `web/favicon.svg`, `web/favicon.ico` and `web/favicon.png`; the topbar uses
  the fill SVG via `ICON_APP` in `src/ui.rs`. PWA icons `web/icon-192.png`,
  `web/icon-512.png`, `web/icon-maskable-512.png` and
  `web/apple-touch-icon.png` are derived from `assets/icons/app-icon.svg`. The
  GitHub topbar link uses the GitHub Octicons `mark-github-16.svg` under
  `assets/icons/github-mark.svg` (via `ICON_GITHUB`), MIT license in
  `assets/icons/LICENSE-octicons.txt`; keep the license file shipped in
  release/web bundles when adding icon licenses (the workflows copy
  `assets/icons/LICENSE-*.txt`). Do not use an official Marathon or Bungie
  logo.
- Fonts are bundled via `include_bytes!` in `src/ui.rs` and must cover Latin
  and Cyrillic (all four original Latin-only faces were replaced). The current
  provisional OFL set is `Playfair Display` (display), `Unbounded` (label),
  `JetBrains Mono` (body) and `Play` (numbers), with license texts in
  `assets/fonts/OFL-*.txt`; static single-weight faces are used, so avoid
  `FontWeight::BOLD` on `FONT_LABEL` (synthetic bold gives uneven strokes).

---

## UI conventions

- Palette and helper functions live in `src/ui.rs` (`C_*` constants,
  `rarity_color`, `status_badge`, `progress_bar`, `kbd`, `section_title`).
- Card states:
  - **Default:** dark neutral, diagonal hatch, `AVAILABLE BY DEFAULT` prompt,
    never toggles.
  - **Missing:** dimmed badge (`X` with light icon + subtle gray frame), art
    still readable; unlocked check badge uses bright rarity color with dark
    icon.
  - Multi-tier items get one badge per tier; do not show a single combined
    badge.
- Rarity gradients follow rhea.sarl's CSS and use `css_linear_gradient` in
  `src/ui.rs` to compensate for GPUI's shortened/skewed gradient line (stops can
  map outside 0..1 so the CSS fade lands correctly):
  - Cards: 150-degree Oklab gradient, CSS stops rarity at 20% alpha (15% for
    missing cards) at 0% to rhea surface `#1c1b20` at 75%. CSS interpolates
    premultiplied alpha while GPUI interpolates straight alpha, so the
    translucent start is precomposed over `C_BG` (opaque) to keep the
    mid-gradient tint subtle like rhea.
  - Detail preview: 125-degree Oklab gradient with CSS stops rarity/15 at 0%,
    rarity/5 at 30%, transparent at 100% over rhea surface-dark `#08080a`,
    emulated by layering two 2-stop gradients (a 5% tail and a head over 0-30%).
  Keep edits in `cards.rs` and `detail.rs` together if tuning.
- Tracked items (`Tracked for Search`) show a lime eye badge at bottom-left of
  their card; the name label shifts to bottom-right. Keep the label from
  overlapping the eye.
- Header: the large title is followed by a live refresh countdown chip
  (`src/app/refresh.rs`, `ICON_CLOCK`) targeting 20:00 UTC+3 (17:00 UTC) via the
  system/browser wall clock, then the item-count meta pill.
- Topbar left: brand, then the settings gear (`ICON_SETTINGS`) on desktop and
  web, then the GitHub button (`cx.open_url(REPO_URL)`, tooltip localized,
  `ICON_GITHUB`), then on desktop the update button when updates are enabled.
  The settings checkbox uses `Role::CheckBox` with `aria_toggled`, like the
  sidebar toggles. The popover has "Import state" and "Export state" on both
  platforms (`src/app/state_io.rs`): desktop uses
  `prompt_for_paths`/`prompt_for_new_path` plus `std::fs`; web uses a hidden
  `<input type=file>` + `FileReader` and a Blob/anchor download. Import/export
  keeps the popover open and shows a status line
  (imported/exported/failed). On desktop the popover also has "Do not
  check updates" persisting `no_update`; web omits it. Update logic is gated
  with `#[cfg(not(target_family = "wasm"))]`; `--no-update`/env forces updates
  off for the session (the setting shows checked and is not clickable).
- State export/import format lives in `src/model/state.rs`: exports
  `unlocked`/`tracked`/`language` only (`no_update` stays local), accepts old
  `state.json` files, requires an `unlocked` array (so partial JSON such as
  `{"language":"ru"}` is rejected), caps import files at 2 MB
  (`STATE_IMPORT_MAX_BYTES`/`state_import_size_error`), filters
  unknown/default/tier-invalid unlock keys, expands legacy plain multi-tier ids
  to explicit tier keys, deduplicates and filters tracked ids, and rejects
  `{}`/non-state JSON before touching live state. Import applies progress,
  tracked and language, persists, resets content scroll and updates the search
  placeholder/title via `set_language`. Desktop export writes atomically via
  `write_file_atomic`; web file input removes itself on both change and cancel.
  The settings status notice clears when the popover closes.
- Sidebar `HIDE MISSING` toggle filters the item grid to default items and items
  with at least one unlocked schema tier (`visible_with_hide_missing` in
  `src/ui.rs`, `AppView::hide_missing`, not persisted). Group headers keep
  full-section stats; empty filtered views show dedicated empty states.
- The item grid is row-virtualized in `src/app/content.rs`: only rows within
  the viewport plus `VIRTUAL_OVERSCAN` are built; offscreen rows are height
  placeholders. Card sizes, gaps, group header height, group bottom margin and
  `CONTENT_CHROME_W` (sidebar 252, featured 316, root padding/gaps, scroll body
  padding) drive row geometry and must stay in sync with the layout. Cards that
  change size, or new grid sections with different tiles, need a `Tile::size`
  case and matching planning.
- Featured detail:
  - Preview (152px tall) + status callout + action controls.
  - Multi-tier items show one rarity-colored button per tier.
  - `STANDARD IMPLANTS` and common implants show the greyed
    `DEFAULT (IN ARMOURY ROTATION)` notice.
  - `SCHEMA TIERS` rows are vertical with prices; unknown price is `-`.
  - `STATS` shows numeric values for implants, rhea up/down arrows for mod/chip
    ratings and bare relative effects, and text for percent/unit effects
    (`data/stats.json`). Mod descriptions render per-line rhea arrows from
    `description_arrows`; special mod traits (`trait_name` /
    `trait_description`, e.g. Thermal Sight, Darksight Scope) appear between
    description and stats.
  - `POSSIBLE SPAWNS` rows show lime map chip, orange event chip, rarity tier
    chip, and optional note.
- Search is accent/case-insensitive (`fold()`), cross-category, grouped as
  `CATEGORY / SECTION`; results ignore empty query.
- Use `Tooltip::new(...)` from `gpui_kit::component::tooltip` for hover hints
  (salvage/credits price icons use full salvage names; localize through `Locale`).
- Translations are Fluent (`fluent-templates` static loader). UI copy lives in
  `locales/{en,ru}/app.ftl`; Russian data overlays live in
  `locales/ru/data.ftl` keyed by stable slugs/ids. Render through
  `Locale::t` / `t_args` / data helpers; never localize IDs used for logic,
  pricing, grouping or tests. The topbar EN/RU toggle persists `language` in
  `TrackerState` (desktop `state.json` + web `localStorage`) and re-renders via
  `cx.notify()`.
- Search must stay language-independent: each item's haystack includes English
  and Russian names/labels/types/sections/rarities, and `fold()` lowercases
  Unicode (including Cyrillic and `ё` -> `е`) so queries work regardless of
  active UI language or case.
- Keep code in the split modules: new screen areas belong in `src/app/`,
  domain logic in `src/model/`, shared visual helpers in `src/ui.rs`. Avoid
  adding UI logic back into `main.rs`.

---

## Testing and verification

- `cargo test --all-targets` runs the model/data tests in `src/model/tests.rs`,
  unit tests in `src/update.rs`, and desktop update integration tests in
  `tests/update_mock.rs` (model tests live in `src/model/tests.rs` because
  `main.rs`/GPUI glob imports shadow Rust's `#[test]`).
- `tests/update_mock.rs` starts an in-process mock GitHub releases API and
  exercises `update --check`/install on temp copies of the binary: prerelease
  filtering, semver ordering, raw exe selection over a zip decoy, asset-less
  releases, tag fallback, custom `--repo-url` token isolation, cargo-managed
  refusal, and error exit codes. `scripts/mock-update-api.py` is the manual
  equivalent (`python scripts/mock-update-api.py --port 8877`).
- Release workflow: `.github/workflows/release.yml` publishes the desktop ZIP,
  a raw `armory-schema-tracker-<tag>-x86_64-pc-windows-msvc.exe` for
  `self_update` (selected by `update_asset_name_matches`; never the zip), and
  the web zip. Keep the raw exe asset name matching
  `armory-schema-tracker-<tag>-<target-triple>.exe`; `target_triple()` only
  supports Windows x86_64 prebuilt desktop updates.
- `cargo test memory_report -- --ignored --test-threads=1 --nocapture`
  measures the catalogue allocator report (single-threaded because of the
  counting global allocator).
- There are no automated UI tests. For visual/behavior changes, launch the
  desktop app with an isolated `ARMORY_TRACKER_STATE` file and CLI flags,
  exercise the relevant category/item/search, and verify:
  - card badges/tracked eye/price rows/spawns/featured buttons;
  - topbar GitHub button tooltip and update button states (use
    `--repo-url` with the mock API and `--no-update` to skip checks);
  - focus still works after clicks (`Ctrl+F`/`/`, `Esc`);
  - state round-trips after reload.
- Keep helper scripts, screenshots, and temporary states out of tracked files
  and out of the repository root; use an ignored scratch/temp location.
- Before committing run:
  - `cargo fmt --all --check`
  - `cargo clippy --all-targets --all-features -- -D warnings`
  - `cargo test --all-targets`
  - `cargo check --lib --target wasm32-unknown-unknown` if web/shared code changed
  - `cargo build --release` for desktop-visible changes
  - `./web/build.ps1` or `./web/build.sh` when web output is needed.
  - `CONTRIBUTING.md` has the contributor-facing version of this checklist.

### Web build details

- Requires `rustup target add wasm32-unknown-unknown`, a `wasm-bindgen` CLI
  matching the crate version in `Cargo.lock` (currently `0.2.130`), and
  Binaryen `wasm-opt` (CI downloads `version_134.a`; put `wasm-opt` on `PATH`
  or set `WASM_OPT` to the binary path). The web build uses the
  `wasm-release` Cargo profile (`opt-level = "z"`, `lto = true`,
  `codegen-units = 1`, `panic = "abort"`), `wasm-bindgen --remove-name-section
  --remove-producers-section`, and `wasm-opt -Oz --strip-debug
  --strip-producers`. Keep the wasm-opt feature flags in `web/build.*` aligned
  with the Rust wasm target features; do not use Cargo `strip = true` (it drops
  the `target_features` section that wasm-bindgen needs). `Cargo.toml` keeps
  the lib as `rlib` only; `web/build.*` passes `--crate-type cdylib` to
  `cargo rustc` for wasm, because building cdylib on desktop collides with the
  binary `.pdb` name on Windows.
- `gpui-kit` is configured with `default-features = false` and
  `["gpui-pre", "component", "assets"]` so the web build uses the single-
  threaded web platform and avoids the nightly-only `wasm_thread` dependency.
  If you enable `web-threads`, you need nightly Rust and COOP/COEP headers.
- `src/web.rs` exports `run()` with `wasm_bindgen` and launches the shared
  `AppView`. Web assets are embedded through `src/assets.rs` + `build.rs`;
  `web/index.html` + `web/main.js` are the static shell.
- Build: `./web/build.ps1` (or `./web/build.sh`), then serve `web/` with any
  static HTTP server (e.g. `python -m http.server 8080 --bind 127.0.0.1 --directory web`)
  and open `http://127.0.0.1:8080/`. Generated `web/wasm/` and `web/sw.js` are
  gitignored.
- PWA/offline: `web/manifest.webmanifest`, icons (`icon-192.png`,
  `icon-512.png`, `icon-maskable-512.png`, `apple-touch-icon.png`),
  `web/sw.template.js`, and registration in `web/main.js`. Build scripts stamp
  `web/sw.js` with a 16-hex hash of the whole shell; the shell file list must
  stay in sync across `sw.template.js`, `build.ps1` and `build.sh`. The service
  worker precaches the shell with `cache: "no-cache"`, serves cache-first,
  deletes old `armory-shell-*` caches on activate, and uses relative scope paths
  so GitHub Pages subpaths work. `main.js` reloads once on `controllerchange`
  only when an existing controller is replaced; first install does not reload.
  Service workers require HTTPS or localhost. Manual verification: load once,
  wait for the cache, stop the server, reload offline; then build again and
  confirm the cache version changes and the page auto-reloads to the new shell.
  The layout still has a 1180 px minimum width, so PWA installs on narrow
  phones clip.
- Web renderer prefers WebGPU and falls back to WebGL2. The optimized wasm is
  about 15.7 MB raw, about 7.0 MB gzip and about 5.3 MB Brotli; do not commit
  `web/wasm/`.
- `.github/workflows/ci.yml` gates desktop on Windows and the wasm build on
  Linux; `pages.yml` deploys the staged web bundle to GitHub Pages on `main`
  and `release.yml` publishes the Windows desktop zip, the raw Windows exe for
  self-update and the web zip on `v*` tags. All three pin `wasm-bindgen-cli`
  0.2.130 and Binaryen `version_134.a`; update them together with `Cargo.lock`
  when bumping `wasm-bindgen` or `wasm-opt`. Pages needs no COOP/COEP headers
  because the web build is single-threaded and uses relative paths.
- `self_update` and `semver` are desktop-only dependencies under
  `[target.'cfg(not(target_family = "wasm"))'.dependencies]`, pinned to exact
  versions. `self_update` uses `default-features = false` with
  `["github", "ureq", "rustls"]` to keep the build light and avoid system TLS.
  Do not make `src/update.rs` or `src/app/update_ui.rs` compile on wasm.
  `REPO_URL` in `src/lib.rs` is shared with the web GitHub button.
- Web state import/export uses pinned `js-sys = "=0.3.107"` and `web-sys`
  features `Blob`, `BlobPropertyBag`, `Event`, `File`, `FileList`,
  `FileReader`, `HtmlAnchorElement`, `HtmlElement`, `HtmlInputElement`, `Node`
  and `Url` (plus the existing console/Document/Element/Storage/Window). Keep
  features minimal and exact-pinned; check the wasm target after changing them.

---

## Agent workflow checklist

1. Read the relevant modules before editing; keep changes minimal and aligned
   with the existing split architecture.
2. If data changes: update `data/*.json`, ordering, tests, spawns, and README
   counts/rules. Run `cargo test`.
3. If UI changes: update the right `src/app/*` module and shared `src/ui.rs`
   helpers; use relative asset helpers so web keeps working; verify visually.
4. If adding a dependency or feature: check both desktop and
   `wasm32-unknown-unknown` targets; avoid nightly-only crates unless
   unavoidable.
5. Never commit:
   - absolute local paths, personal names, machine-specific details, secrets;
   - generated `target/`, `web/wasm/`, `web/sw.js`, scratch scripts, temp state
     files;
   - large unused assets.
6. Commit messages should describe the behavior change (not internal prompt
   chatter). Leave the working tree clean after committing.

## Known limitations / current design notes

- Layout is fixed desktop-style: three columns with a 1180 px minimum width;
  web viewports narrower than that can clip.
- Default item set reflects in-game screenshots plus current corrections;
  standard implants rotate, so they are marked as UI placeholders, not items.
- `data/spawns.json` is a static community snapshot; categories without
  reports stay empty and render `NO SPAWN DATA YET`.
- Tracking is per schema tier (legacy plain-id saves still load and unlock all
  tiers of multi-tier items).
- No automated browser tests; web verification is manual/headless smoke tests.
