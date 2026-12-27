# Armory Schema Tracker

An unofficial Armory schema tracker for **Marathon**, built with Rust,
[GPUI](https://github.com/zed-industries/gpui) and
[GPUI Kit](https://github.com/longbridge/gpui-kit). It turns Bem's community
checklist into a desktop app (and a WebAssembly build) that follows the
in-game Armory layout, section grouping, typography and item art.

Online static website is available at https://chamoretto.github.io/armory-schema-tracker/

![The Armory - Consumables](docs/screenshots/consumables.webp)

## Features

- **566 items**, including 506 schema items from Bem's Schema Checklist V1.3
  (2026-12-16) and 60 unique weapons from rhea.sarl, grouped into the Armory
  tabs. Content section headers fold and unfold; `UNIQUE WEAPONS` starts
  folded.
- **477 trackable items (740 schema tiers)** and **29 items available by
  default**. Multi-tier items track every tier independently.
- **Unique weapons** have no schemas or tracking controls. Their detail view
  shows the base weapon, description, locked installed mods, stat differences
  from the base weapon and spawns.
- **Tracked for Search** - keep a persistent target list in the sidebar; tracked
  cards show an eye badge and clicking a row jumps to the item.
- **Tier prices** - every schema tier row shows its Armory price on the right:
  credits with a coin icon, or a quantity and salvage icon with a hover tooltip
  showing the full salvage name. Unknown prices show `-`.
- **Item stats** - mods and chips show rhea-style up/down arrows for relative
  stat changes, while solid effects show their percent or duration text;
  implants show their numeric stat values.
- **Possible spawns** - community-reported containers, maps, events and notes
  shown on each item detail when data is available.
- **Refresh timer** - the header shows a live countdown to the daily Armory
  refresh at 20:00 UTC+3 (17:00 UTC), using the desktop system clock or the
  browser clock on web.
- **Search across all categories** - case- and accent-insensitive, grouped by
  category and section. Press `Ctrl+F` or `/` to focus, `Esc` to clear.
- **Desktop and web** - the same UI runs natively or in the browser via
  WebAssembly; web progress is saved in `localStorage`. The web build is an
  installable PWA with a versioned service worker that precaches the app shell
  for offline launches after the first visit.
- **Source and updates** - a GitHub button in the topbar opens the repository.
  The desktop app also checks GitHub releases once after startup and offers a
  one-click in-place update to the newest stable Windows build. A settings gear
  before the GitHub button has a persisted "Do not check updates" option on
  desktop.
- **State import/export** - the settings gear works on desktop and web and can
  export portable progress/tracked/language JSON and import a saved state or
  old `state.json`. Imports require an `unlocked` array, are capped at 2 MB,
  unknown items/tiers are dropped, tracked ids are deduplicated, legacy plain
  multi-tier ids expand to tiers, and invalid files leave current state
  untouched. The desktop update preference stays local.
- **Salvage** and **C.A.R.R.I.** mirror the Armory sidebar and show explanatory
  empty states.

## Screenshots

| Weapons list | Weapon mods | Cross-category search |
| --- | --- | --- |
| ![Weapons](docs/screenshots/weapons-list.webp) | ![Mods](docs/screenshots/weapon-mods.webp) | ![Search](docs/screenshots/search-cross-category.webp) |

| Unlocked schema detail | Default item detail | Schema tiers and prices |
| --- | --- | --- |
| ![Unlocked](docs/screenshots/featured-unlocked.webp) | ![Default](docs/screenshots/featured-default.webp) | ![Tiers](docs/screenshots/featured-schema-tiers.webp) |

More captures:
[Weapons top](docs/screenshots/armory-weapons.webp) -
[Cores](docs/screenshots/cores.webp) -
[Implants](docs/screenshots/implants.webp) -
[Shields/Backpacks](docs/screenshots/shields-backpacks.webp) -
[Darksight Lens / mod detail](docs/screenshots/featured-mod-rarities.webp) -
[Salvage empty state](docs/screenshots/salvage-empty.webp).

## Run

Requires a recent stable Rust toolchain.

```sh
cargo run
```

For a standalone desktop executable:

```sh
cargo build --release
```

Prebuilt releases provide the Windows desktop executable and the static web
bundle only. The desktop app can technically be built from source on Linux or
macOS, but those platforms are not supported and no prebuilt binaries are
provided for them.

A fresh launch starts at `0 / 740` unlocked. Progress and tracked items are
saved after every change:

- Windows: `%APPDATA%\armory-schema-tracker\state.json`
- macOS/Linux: `$HOME/.local/share/armory-schema-tracker/state.json`

Override the state file with `ARMORY_TRACKER_STATE=/path/to/state.json`, or
the desktop asset folder with `ARMORY_TRACKER_ASSETS=/path/to/assets`.

### Optional flags

Useful for jumping straight to a view or for screenshot automation:

```sh
cargo run -- --category weapons
cargo run -- --category implants --select implant-head-pinata
cargo run -- --search "explosive"
```

`--category` accepts `weapons`, `shields_backpacks`, `consumables`, `implants`,
`cores`, `salvage` or `carri`.

Desktop update options:

```sh
cargo run -- --no-update                  # skip the background release check
cargo run -- --repo-url owner/repo        # check a fork or moved repository
cargo run -- update --check               # CLI check: exit 0 up to date, 1 update, 2 trouble
cargo run -- update                       # install the newest stable Windows exe in place
cargo run -- update --repo-url http://127.0.0.1:8877/testowner/testrepo
```

Set `ARMORY_TRACKER_NO_UPDATE=1` to disable the startup check for that run, or
use the settings gear before the GitHub button to persist "Do not check
updates" in `state.json`; the check runs once at startup (and again when you
click retry or re-enable updates), not on a timer. The desktop updater installs
the raw Windows `.exe` release asset (`self_update`), ignores prereleases, and
refuses to replace cargo-installed binaries unless `--force` is passed. The
update button sits next to the GitHub button in the topbar and shows checking,
up-to-date, available, cargo-managed, updating, restart and retry states.

### Web build

The same library compiles to WebAssembly with the official GPUI web platform.
The wasm entrypoint is `src/web.rs`; images, fonts, patterns and icons are
embedded into the wasm binary by `build.rs` + `src/assets.rs`.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
# install Binaryen (`wasm-opt`), or set WASM_OPT to the binary; CI uses 134
./web/build.ps1                 # Windows; or bash ./web/build.sh
python -m http.server 8080 --bind 127.0.0.1 --directory web
```

Open `http://127.0.0.1:8080/` in a browser with WebGL2 (WebGPU is used when
available, WebGL2 is the automatic fallback). Generated `web/wasm/` output is
ignored by git; see [web/README.md](web/README.md) for details.

The web bundle is static and works on GitHub Pages under a repository subpath.
The included `pages` workflow builds `web/wasm/` and `web/sw.js`, stages the
PWA manifest/icons, and deploys the site on every push to `main` once Pages is
enabled with the GitHub Actions source in the repository settings. Service
workers require HTTPS or localhost. The first visit loads the app normally and
then precaches the shell in the background; later visits work offline, and a
new deploy gets a new cache version derived from the built shell files. The
PWA layout still targets desktop widths (1180 px minimum), so narrow mobile
installations may clip.

## Development and verification

Contributors should read [CONTRIBUTING.md](CONTRIBUTING.md) for the PR checks,
rules and issue forms. LLM agents should also read [AGENTS.md](AGENTS.md) for
the module layout, data rules and workflow checklist.

```sh
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
```

The tests validate dataset shape and ordering, schema tracking, prices,
spawn data, search, state round-trips, spawn references, gradient math and
desktop update behavior against a local mock GitHub releases API (including
prerelease filtering, raw exe selection over the zip decoy, cargo-managed
refusal, token isolation and in-place replacement of a temp copy). For manual
testing run `python scripts/mock-update-api.py --port 8877` and point the app
or `update` CLI at `http://127.0.0.1:8877/testowner/testrepo` with
`--repo-url`. The `memory_report` test is ignored by default because it
measures the process-wide allocator; run it single-threaded with:

```sh
cargo test memory_report -- --ignored --test-threads=1 --nocapture
```

## Ordering note

Section grouping and sorting are **inferred by the developer** from in-game
Armory captures, the community checklist and player reports. The app tries to
stay on par with the game, but the game's sorting rules are odd in places and
item ordering may be off.

## Data, credits and licensing

- **Sheet data:** Bem's Schema Checklist V1.3 (`@universalhug` on Discord),
  retrieved from the shared Proton Drive file in the
  [r/MarathonGame post](https://www.reddit.com/r/MarathonGame/comments/1ymjy0x/community_spreadsheet_to_track_unlocked_schemas/).
  The original `.ods` is preserved in `data/source/`.
- **Item art, rarities, descriptions and schema tiers:** [rhea.sarl](https://rhea.sarl).
  Weapon renders were composed from rhea's default-skin layers; Stack Overflow
  uses the chip icon from marathon-guide.com, and Drum Mag (Vector Rounds) /
  Maintenance Office reuse the closest matching rhea art.
- **Salvage price icons and stat arrows:** rhea.sarl salvage index and item cards.
- **Item stats and effects:** rhea.sarl item cards, including mod ratings and
  chip/mod effect values.
- **App icon and settings gear:** Phosphor Icons `blueprint` and `gear-six`
  (MIT License, see `assets/icons/LICENSE-phosphor.txt`); the PWA home-screen
  icons are derived from `blueprint`. The GitHub link uses the GitHub mark from
  GitHub Octicons (MIT License, see `assets/icons/LICENSE-octicons.txt`).
- **Equipment grouping and spawn reports:** community equipment indexes and
  player reports (see `data/README.md` and `data/spawns.json`).
- **Spoiler/accuracy note:** data is a static community snapshot with no live
  game sync; items not indexed by rhea.sarl stay manually trackable, and some
  prices or spawn reports are incomplete or unknown.

**Ownership and legal notice:** © Bungie, Inc. All rights reserved. Marathon, the Marathon logo, Bungie and the Bungie logo are among the trademarks of Bungie, Inc. This is an unofficial, non-commercial community tool and is not affiliated with or endorsed by Bungie.

Marathon-related data, item names, images, icons, fonts, artwork and other game content belong to their respective owners - including Bungie, Inc. and the community sources credited above. Bundled fonts and third-party data remain subject to their original licenses and terms; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and the license files shipped with release and web bundles. The app icon uses the Phosphor Icons `blueprint` icon (MIT License, see `assets/icons/LICENSE-phosphor.txt`); the settings gear uses Phosphor Icons `gear-six` under the same license. Neither is an official Marathon logo.

**Bungie fan-content policy:** Bungie's official
[Intellectual Property and Trademarks](https://help.bungie.net/hc/en-us/articles/360049201911-Intellectual-Property-and-Trademarks)
page ("Guidelines On Fan-Created Media And Art") says Bungie strongly supports
non-commercial community content that uses video, images, footage, music,
sounds, dialogue or other assets from its games, subject to its guidelines. It
states that the guidelines can change without notice, nothing in them is
permission to use Bungie IP, fan work is posted at your own risk and may be
removed at any time, and commercial use requires Bungie's prior permission or a
license. Bungie's
[Terms of Use](https://www.bungie.net/en-us/view/bungie/terms) ("Game Content
Usage Rules") add that use must be non-commercial; you must not sell the content
or earn revenue from it (including ads or subscriptions), use it in paid or
ad-supported apps, use the name of a Bungie game in the title of your content,
grant exclusive distribution rights, or infringe others' rights; Bungie may
change the policy or order you to stop at any time. The Terms also ask shared
content to include the notice quoted above.

The Help page describes soliciting donations as commercial, while the Terms
allow a donations-request page; to stay conservative this project has no ads,
sales, subscriptions, paid tiers or donation solicitation. We claim no ownership
of Bungie's content and rely on Bungie's non-commercial fan-content guidelines
and, where applicable, fair use (for example, the four factors in 17 U.S.C.
section 107 in the United States). Fair use is a fact-specific defence and not
an automatic permission or guarantee; trademark, EULA/contract and other laws
may still apply. Nothing in this README is legal advice.

If you are a rights holder and believe that the project violates fair use
principles or Bungie's content usage rules, something should be corrected or
removed, please open an issue.
