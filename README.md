# Marathon Schema Tracker

An Armory-styled desktop tracker for **Marathon** schemas, built with Rust, [GPUI](https://github.com/zed-industries/gpui) and [GPUI Kit](https://github.com/longbridge/gpui-kit). It turns Bem's community checklist into a native app that looks and behaves like the in-game Armory — same typography, palette, item art and three-column layout.

![The Armory — Weapons tab](docs/screenshots/armory-weapons.webp)

## What it tracks

- **511 items** from Bem's Schema Checklist V1.3 (2026-12-16), de-duplicated into 5 Armory tabs:
  - **Weapons** — weapons, weapon chips, 21 weapon-mod groups
  - **Shields/Backpacks** — backpacks and shields
  - **Consumables** — consumables, equipment and room keys
  - **Implants** — head, torso and leg implants
  - **Cores** — Assassin, Bishop, Destroyer, Recon, Sentinel, Thief, Triage, Vandal, Universal
- **477 trackable schemas** and **34 default-available items**, confirmed against in-game Armory screenshots.
- **Salvage** and **C.A.R.R.I.** mirror the Armory sidebar and show explanatory empty states — neither is unlocked through schemas.

### Card states

| State | Look | Click |
| --- | --- | --- |
| **Default available** | Darkest card, dimmed art, diagonal hatch, `DEFAULT AVAILABLE` prompt | Selects and opens details; never toggles |
| **Schema missing** | Grayed-out art (brighter than default, no hatch), red **X** badge | Marks the schema unlocked |
| **Schema unlocked** | Full-colour art, lime **✓** badge, just the item and the check | Marks the schema missing again |
| **Selected** | Lime outline (beige for defaults) | Opens the **Featured** panel |

Defaults (34): 7 weapons, 3 chips, 8XS Base Pack, Protector V1, 7 consumables, 3 equipment items, 3 implants and 9 cores. The full list lives in `data/items.json` and is asserted by `model::tests::screenshots_defaults_are_marked`.

### Search

The search box sits in the Armory header and searches **every category at once**, regardless of the selected tab. Matching is case- and accent-insensitive (`pinata` finds **Piñata**), multi-word AND, and covers item names, sections, types, rarities and slots.

- `explosive` → 2 matches across Implants and Cores
- `barrel` → 22 matches across the barrel-mod sections in Weapons
- `enhanced` → 176 matches across all 5 categories

Press `F`, `/` or `Ctrl+F` to focus search, `Esc` to clear it, or use the inline clear button. Results are grouped as `CATEGORY / SECTION` so cross-category hits are obvious.

### Featured panel

Clicking any card opens its detail view on the right:

- Large preview with rarity-tinted gradient (or diagonal hatch for default stock)
- Rarity, type and section
- Status callout: `SCHEMA UNLOCKED`, `SCHEMA MISSING`, or `DEFAULT AVAILABLE`
- Action button for non-default items (`MARK AS UNLOCKED` / `MARK AS MISSING`)
- Description and schema tiers (`ENHANCED`, `DELUXE`, `SUPERIOR`, `PRESTIGE`)
- Items without a rhea.sarl schema entry (for example **V75 SCAR**, **Stack Overflow**, **Maintenance Office**) remain trackable manually and say so explicitly

| Cross-category search | Unlocked schema detail |
| --- | --- |
| ![Search](docs/screenshots/search-cross-category.webp) | ![Unlocked](docs/screenshots/featured-unlocked.webp) |

| Default item detail | Schema tiers |
| --- | --- |
| ![Default](docs/screenshots/featured-default.webp) | ![Tiers](docs/screenshots/featured-schema-tiers.webp) |

More captures: [Consumables](docs/screenshots/consumables.webp) · [Implants](docs/screenshots/implants.webp) · [Cores](docs/screenshots/cores.webp) · [Shields/Backpacks](docs/screenshots/shields-backpacks.webp) · [Salvage empty state](docs/screenshots/salvage-empty.webp).

## Run

Requires a recent stable Rust toolchain (tested with Rust 1.100 on Windows 11).

```sh
cargo run
```

Dependencies are compiled with `opt-level = 2` even in the dev profile, so the app is smooth while staying quick to rebuild. For a standalone executable, use `cargo build --release`.

A fresh launch starts at `0 / 477` unlocked. Progress is saved locally after every toggle:

- Windows: `%APPDATA%\marathon-schema-tracker\state.json`
- macOS/Linux: `$HOME/.local/share/marathon-schema-tracker/state.json`

Override the location with `MARATHON_TRACKER_STATE=/path/to/state.json`. Images, fonts and hatch patterns are loaded from `assets/`; the app looks for them next to the working directory, next to the executable, or at `CARGO_MANIFEST_DIR`, and `MARATHON_TRACKER_ASSETS` overrides the folder.

### Optional flags

Useful for jumping straight to a view or for screenshot automation:

```sh
cargo run -- --category weapons
cargo run -- --category implants --select implant-leg-explosive-and-melee-resistance
cargo run -- --search "explosive"
```

`--category` accepts `weapons`, `shields_backpacks`, `consumables`, `implants`, `cores`, `salvage` or `carri`.

## Verification

```sh
cargo test
```

Five model tests cover:

- dataset shape: 511 items, 34 defaults, 477 trackable, unique IDs, every item has an image
- the 34 screenshot-derived defaults are marked correctly
- cross-category, multi-word and accent-insensitive search
- progress stats ignore defaults while still toggling tracked schemas
- state save/load round-trip and corrupt-state recovery

The built app was also exercised through a Win32 harness and inspected via `PrintWindow` captures:

- clicking non-default cards toggles state, updates progress, highlights selection and writes `state.json`
- clicking default cards selects them without changing progress
- category buttons switch tabs and clear search/selection
- `F` focuses search without typing `f` into the field; `Esc` clears the query
- wheel scrolling works; scrolling resets per category/search generation
- details, tier chips, cross-category search, empty states and the idle legend all fit at the default 1440×900 window (1180×700 minimum)
- screenshots in `docs/screenshots/` were taken from the running app with a seeded progress file (`248 / 477`) so all three card states are visible; a fresh state file starts at zero

## Project layout

```
src/main.rs          GPUI/GPUI Kit views, styling, input, persistence wiring
src/model.rs         data model, search, stats, state I/O, unit tests
data/items.json      generated item catalogue (511 entries)
data/source/         original BemSchemas.ods spreadsheet
data/README.md       data provenance + naming/default rules
assets/items/        item art from rhea.sarl (310 files)
assets/weapons/      weapon renders composed from rhea.sarl layers
assets/fonts/        Belgiano Serif, Bounded, Iosevka Extended (Latin subset), UAV OSD Sans Mono
assets/icons/        Armory line icons + emblem
assets/patterns/     diagonal hatch tiles for default items
docs/screenshots/    captures of the running app
```

GPUI Kit supplies the app/window bootstrap, theme, `Input`, `Icon` and scrollbars; the custom Armory surfaces are built from GPUI primitives. Fonts and item art are bundled locally so the app runs without network access.

## Data, credits and caveats

- Sheet data: **Bem's Schema Checklist V1.3** (`@universalhug` on Discord), retrieved from the shared Proton Drive file in the [r/MarathonGame post](https://www.reddit.com/r/MarathonGame/comments/1ymjy0x/community_spreadsheet_to_track_unlocked_schemas/). The original `.ods` is preserved in `data/source/`.
- Item art, rarities, descriptions and schema tiers: [rhea.sarl](https://rhea.sarl) (items and schemas indexes, retrieved 2026-12-17). Weapon renders were composed from rhea's default-skin layers; Stack Overflow uses the chip icon from marathon-guide.com and Drum Mag (Vector Rounds) / Maintenance Office reuse the closest matching rhea art.
- Default availability: confirmed from in-game Armory screenshots provided during development.
- All Marathon assets and content are © Bungie, Inc. This is an unofficial fan tool, not affiliated with Bungie. Fonts are included for visual parity with the game/Rhea; check their licences before redistributing the repo publicly.
- Tracking is **per base item**, matching the spreadsheet — not per rarity tier. Higher-tier schemas are listed in the detail panel for context.
- Data is a static snapshot; there is no live game sync. Items not yet indexed by rhea.sarl stay manually trackable.
