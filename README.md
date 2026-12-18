# Marathon Schema Tracker

An Armory-styled schema tracker for **Marathon**, built with Rust,
[GPUI](https://github.com/zed-industries/gpui) and
[GPUI Kit](https://github.com/longbridge/gpui-kit). It turns Bem's community
checklist into a desktop app (and a WebAssembly build) that follows the
in-game Armory layout, section grouping, typography and item art.

![The Armory - Consumables](docs/screenshots/consumables.webp)

## Features

- **506 items** from Bem's Schema Checklist V1.3 (2026-12-16), grouped into
  the Armory tabs.
- **477 trackable items (740 schema tiers)** and **29 items available by
  default**. Multi-tier items track every tier independently.
- **Tracked for Search** - keep a persistent target list in the sidebar; tracked
  cards show an eye badge and clicking a row jumps to the item.
- **Tier prices** - every schema tier row shows its Armory price on the right:
  credits with a coin icon, or a quantity and salvage icon with a hover tooltip
  showing the full salvage name. Unknown prices show `-`.
- **Possible spawns** - community-reported containers, maps, events and notes
  shown on each item detail when data is available.
- **Search across all categories** - case- and accent-insensitive, grouped by
  category and section. Press `Ctrl+F` or `/` to focus, `Esc` to clear.
- **Desktop and web** - the same UI runs natively or in the browser via
  WebAssembly; web progress is saved in `localStorage`.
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

A fresh launch starts at `0 / 740` unlocked. Progress and tracked items are
saved after every change:

- Windows: `%APPDATA%\marathon-schema-tracker\state.json`
- macOS/Linux: `$HOME/.local/share/marathon-schema-tracker/state.json`

Override the state file with `MARATHON_TRACKER_STATE=/path/to/state.json`, or
the desktop asset folder with `MARATHON_TRACKER_ASSETS=/path/to/assets`.

### Optional flags

Useful for jumping straight to a view or for screenshot automation:

```sh
cargo run -- --category weapons
cargo run -- --category implants --select implant-head-pinata
cargo run -- --search "explosive"
```

`--category` accepts `weapons`, `shields_backpacks`, `consumables`, `implants`,
`cores`, `salvage` or `carri`.

### Web build

The same library compiles to WebAssembly with the official GPUI web platform.
The wasm entrypoint is `src/web.rs`; images, fonts, patterns and icons are
embedded into the wasm binary by `build.rs` + `src/assets.rs`.

```sh
rustup target add wasm32-unknown-unknown
cargo binstall wasm-bindgen-cli@0.2.130
./web/build.ps1                 # or ./web/build.sh
python -m http.server 8080 --bind 127.0.0.1 --directory web
```

Open `http://127.0.0.1:8080/` in a browser with WebGL2 (WebGPU is used when
available, WebGL2 is the automatic fallback). Generated `web/wasm/` output is
ignored by git; see [web/README.md](web/README.md) for details.

## Development and verification

Contributors and LLM agents should read [AGENTS.md](AGENTS.md) for the module
layout, data rules and workflow checklist.

```sh
cargo test
```

`cargo test` validates dataset shape and ordering, schema tracking, prices,
spawn data, search, state round-trips and spawn references. The ignored
`memory_report` test can be run with:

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
- **Salvage price icons:** rhea.sarl salvage index.
- **Equipment grouping and spawn reports:** community equipment indexes and
  player reports (see `data/README.md` and `data/spawns.json`).
- **Spoiler/accuracy note:** data is a static community snapshot with no live
  game sync; items not indexed by rhea.sarl stay manually trackable, and some
  prices or spawn reports are incomplete or unknown.

**Ownership and legal notice:** Marathon is a trademark of Bungie, Inc. All
Marathon-related data, item names, images, icons, fonts, artwork and other game
content belong to their respective owners - including Bungie, Inc. and the
community sources credited above. This is an unofficial, non-commercial,
fan-made tool and is not affiliated with, sponsored by, or endorsed by Bungie,
Inc. or any other rights holder. Bundled fonts and third-party data remain
subject to their original licenses and terms.

**Fair use note:** In jurisdictions that recognize fair use (for example,
under 17 U.S.C. section 107 in the United States), non-commercial and
transformative fan projects such as wikis, checklists and companion tools often
rely on fair use when they reference or reproduce limited in-game data, names,
icons or imagery for reference, organization or commentary. Whether a
particular use is fair use is a fact-specific defence that depends on the
purpose and character of the use, the nature of the copyrighted work, the
amount used and its effect on the market; it is not an automatic permission or
guarantee, and trademark, contract/EULA or other laws may still apply. This
project is non-commercial and is not intended to replace the game or its
official services. Nothing here is legal advice.

If you are a rights holder and believe that the project violates fair use
principles, something should be corrected or removed, please open an issue.
