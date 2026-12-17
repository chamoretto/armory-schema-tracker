# Marathon Schema Tracker

An Armory-styled desktop tracker for **Marathon** schemas, built with Rust, [GPUI](https://github.com/zed-industries/gpui) and [GPUI Kit](https://github.com/longbridge/gpui-kit). It turns Bem's community checklist into a native app that follows the in-game Armory layout, section grouping, typography, palette and item art.

![The Armory — Consumables](docs/screenshots/consumables.webp)

## What it tracks

- **511 items** from Bem's Schema Checklist V1.3 (2026-12-16), de-duplicated into 5 Armory tabs.
- **479 trackable schemas** and **32 default-available items**, confirmed against in-game Armory screenshots.
- **Salvage** and **C.A.R.R.I.** mirror the Armory sidebar and show explanatory empty states — neither is unlocked through schemas.

### In-game section order and sorting

Every section is sorted **worst → best (common → rare)** unless noted otherwise. Ties are alphabetical.

| Tab | Sections, in order | Notes |
| --- | --- | --- |
| **Weapons** | `STANDARD WEAPONS` → `WEAPONS` → `WEAPON CHIP MODS` → `WEAPON OPTIC MODS` → `WEAPON MAGAZINE MODS` → `WEAPON MUZZLE MODS` → `WEAPON FOREGRIP MODS` → `SPECIALIZED WEAPON MODS` | `STANDARD WEAPONS` holds the 7 default weapons plus the 3 default chips in Armory order. Schema weapons sort by schema tier (Standard → Enhanced → Deluxe → Superior); mods sort by rarity. `SPECIALIZED WEAPON MODS` collects LMG/HMG shields, foldable stocks, precision barrels and generators. |
| **Shields/Backpacks** | `BACKPACKS` → `SHIELDS` | Common → rare. |
| **Consumables** | `STANDARD CONSUMABLES` → `STANDARD EQUIPMENT` → `CONSUMABLES` → `GRENADES` → `GADGETS` → `KEYS` | `CONSUMABLES` sorts **rare → common** as in the Armory; everything else sorts common → rare. |
| **Implants** | `STANDARD IMPLANTS` → `HEAD IMPLANTS` → `TORSO IMPLANTS` → `LEG IMPLANTS` | Standard implants are Energy Reservoir, Petty Theft and Adrenal Converter; slot lists sort common → rare. |
| **Cores** | `STANDARD CORES` → `DESTROYER CORES` → `RECON CORES` → `VANDAL CORES` → `TRIAGE CORES` → `ASSASSIN CORES` → `THIEF CORES` → `SENTINEL CORES` → `BISHOP CORES` | `STANDARD CORES` holds the 9 default cores followed by the non-default universal Standard cores. Each shell section sorts common → rare. |
| **Salvage / C.A.R.R.I.** | Empty states | No schemas. |

`GRENADES` contains the non-default throwables: Flechette, Frag, Hack, Heat, Throwing Knife, Vector, Chem and EMP. `GADGETS` contains ammo crates, medical crates, Bubble Shield, Frost Mine, Proximity Sensor and Trap Pack. Smoke Grenade, Ammo Crate and Claymore Mine are default stock and live under `STANDARD EQUIPMENT`.

Sheet mod groups are merged into the in-game slot sections:

- **OPTIC**: CQC, AR, Precision, Sniper, LMG optics
- **MAGAZINE**: CQC, AR, Precision, LMG belt-fed, Shotgun, Volt Array, Volt Cell, Generator magazines
- **MUZZLE**: CQC barrel, Shotgun underbarrel, Volt Dampener, Ion Dampener
- **FOREGRIP**: AR and Shotgun grips
- **SPECIALIZED**: Precision barrels, CQC stocks, LMG shields, Generators

### Card states

| State | Look | Click |
| --- | --- | --- |
| **Default available** | Darkest card, dimmed art, diagonal hatch, `DEFAULT AVAILABLE` prompt | Selects and opens details; never toggles |
| **Schema missing** | Grayed-out art (brighter than default, no hatch), red **X** badge | Marks the schema unlocked |
| **Schema unlocked** | Full-colour art, lime **✓** badge, just the item and the check | Marks the schema missing again |
| **Selected** | Lime outline (beige for defaults) | Opens the **Featured** panel |

The 32 defaults are 7 weapons, 3 chips, 8XS Base Pack, Protector V1, 5 standard consumables (Patch Kit, Shield Charge, OS Debug, Mechanic's Kit, Mercy Kit), 3 standard equipment items (Smoke Grenade, Ammo Crate, Claymore Mine), 3 standard implants and 9 standard cores. `Advanced Patch Kit` and `Advanced OS Debug` are trackable, not default. The list is asserted by `model::tests::screenshots_defaults_are_marked`.

### Search

The search box sits in the Armory header and searches **every category at once**, regardless of the selected tab. Matching is case- and accent-insensitive (`pinata` finds **Piñata**), multi-word AND, and covers item names, sections, types, rarities and slots.

- `explosive` → 2 matches across Implants and Cores
- `barrel` → 22 matches across Weapons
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

| Weapons list | Weapon mods | Cross-category search |
| --- | --- | --- |
| ![Weapons](docs/screenshots/weapons-list.webp) | ![Mods](docs/screenshots/weapon-mods.webp) | ![Search](docs/screenshots/search-cross-category.webp) |

| Unlocked schema detail | Default item detail | Schema tiers |
| --- | --- | --- |
| ![Unlocked](docs/screenshots/featured-unlocked.webp) | ![Default](docs/screenshots/featured-default.webp) | ![Tiers](docs/screenshots/featured-schema-tiers.webp) |

More captures: [Weapons top](docs/screenshots/armory-weapons.webp) · [Cores](docs/screenshots/cores.webp) · [Implants](docs/screenshots/implants.webp) · [Shields/Backpacks](docs/screenshots/shields-backpacks.webp) · [Salvage empty state](docs/screenshots/salvage-empty.webp).

## Run

Requires a recent stable Rust toolchain (tested with Rust 1.100 on Windows 11).

```sh
cargo run
```

Dependencies are compiled with `opt-level = 2` even in the dev profile, so the app is smooth while staying quick to rebuild. For a standalone executable, use `cargo build --release`.

A fresh launch starts at `0 / 479` unlocked. Progress is saved locally after every toggle:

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

Six model tests cover:

- dataset shape: 511 items, 32 defaults, 479 trackable, unique IDs, every item has an image
- the 32 screenshot-derived defaults are marked correctly and the two advanced consumables are not
- Armory section names and order for Weapons, Consumables, Implants and Cores
- common → rare ordering in every sorted section, plus rare → common for `CONSUMABLES`
- cross-category, multi-word and accent-insensitive search
- progress stats ignore defaults while still toggling tracked schemas
- state save/load round-trip and corrupt-state recovery

The built app was exercised through a Win32 harness and inspected via `PrintWindow` captures:

- clicking non-default cards toggles state, updates progress, highlights selection and writes `state.json`
- clicking default cards selects them without changing progress
- category buttons switch tabs and clear search/selection
- `F` focuses search without typing `f` into the field; `Esc` clears the query
- wheel scrolling works; scrolling is keyed per category/search generation
- details, tier chips, cross-category search, empty states and the idle legend fit at the default 1440×900 window (1180×700 minimum)
- screenshots in `docs/screenshots/` were taken from the running app with a seeded progress file (`250 / 479`) so all three card states are visible; a fresh state file starts at zero

## Project layout

```
src/main.rs          GPUI/GPUI Kit views, styling, input, persistence wiring
src/model.rs         data model, search, stats, state I/O, unit tests
data/items.json      item catalogue in Armory section/sort order (511 entries)
data/source/         original BemSchemas.ods spreadsheet
data/README.md       data provenance + naming/default/sorting rules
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
- Equipment grouping into Grenades/Gadgets follows the community equipment indexes (MarathonMeta / TauCeti.GG), since rhea.sarl lists Equipment as one type.
- Default availability and section order were confirmed from in-game Armory screenshots provided during development; sorting rules were confirmed by the user (common → rare by default, `CONSUMABLES` rare → common, standard sections in Armory order).
- All Marathon assets and content are © Bungie, Inc. This is an unofficial fan tool, not affiliated with Bungie. Fonts are included for visual parity with the game/Rhea; check their licences before redistributing the repo publicly.
- Tracking is **per base item**, matching the spreadsheet — not per rarity tier. Higher-tier schemas are listed in the detail panel for context.
- Data is a static snapshot; there is no live game sync. Items not yet indexed by rhea.sarl stay manually trackable.
