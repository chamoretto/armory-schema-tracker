# Marathon Schema Tracker

An Armory-styled desktop tracker for **Marathon** schemas, built with Rust, [GPUI](https://github.com/zed-industries/gpui) and [GPUI Kit](https://github.com/longbridge/gpui-kit). It turns Bem's community checklist into a native app that follows the in-game Armory layout, section grouping, typography, palette and item art.

![The Armory — Consumables](docs/screenshots/consumables.webp)

## What it tracks

- **506 items** from Bem's Schema Checklist V1.3 (2026-12-16), de-duplicated into 5 Armory tabs.
- **477 trackable items (740 schema tiers)** and **29 default-available items**, confirmed against in-game Armory screenshots. Multi-tier items track each tier independently.
- **Tracked for Search** — a persistent target list on every page, with a `TRACK FOR SEARCH` toggle in the Featured panel. Saved alongside progress.
- **Tier prices** - every `SCHEMA TIERS` row lists the tier on the left and its Armory price on the right (credits with the coin icon, or quantity + salvage icon, with a hover tooltip showing the full salvage name): mods, implants, cores, backpacks, shields, consumables, gadgets, grenades and keys; unknown values (e.g. Superior shields) show `-`.
- **Tracked cards** - items in the Tracked for Search list show a lime eye badge at the bottom-left of their card, with the name label shifted to the bottom-right.
- **Possible spawns** — map / event / tier / note reports shown on each item detail; the system is wired to `data/spawns.json` and ready for spawn data.
- **Salvage** and **C.A.R.R.I.** mirror the Armory sidebar and show explanatory empty states — neither is unlocked through schemas.

### In-game section order and sorting

Every section is sorted **worst → best (common → rare)** unless noted otherwise. Ties are alphabetical.

| Tab | Sections, in order | Notes |
| --- | --- | --- |
| **Weapons** | `STANDARD WEAPONS` → `WEAPONS` → `WEAPON CHIP MODS` → `WEAPON OPTIC MODS` → `WEAPON MAGAZINE MODS` → `WEAPON MUZZLE MODS` → `WEAPON FOREGRIP MODS` → `SPECIALIZED WEAPON MODS` | `STANDARD WEAPONS` holds the 7 default weapons plus the 3 default chips in Armory order. In `WEAPONS`, big weapon tiles come first and compact weapons start on a fresh row below; rarity sorts common → rare inside each size group. Mods sort by rarity. `SPECIALIZED WEAPON MODS` collects LMG/HMG shields, foldable stocks, precision barrels and generators. |
| **Shields/Backpacks** | `BACKPACKS` → `SHIELDS` | Common → rare. |
| **Consumables** | `STANDARD CONSUMABLES` → `STANDARD EQUIPMENT` → `CONSUMABLES` → `GRENADES` → `GADGETS` → `KEYS` | `CONSUMABLES` follows fixed Armory order: Panacea Kit, Self-Revive, Cardio Kick, Energy Amp, Advanced Patch Kit, Advanced Shield Charge, Advanced OS Debug, Advanced Mechanic's Kit, Signal Jammer, Anti-Virus Pack |
| **Implants** | `STANDARD IMPLANTS` → `HEAD IMPLANTS` → `TORSO IMPLANTS` → `LEG IMPLANTS` | `STANDARD IMPLANTS` is three non-interactive `ROTATION ITEM` placeholders (the common pool rotates); every common implant lives in its Head/Torso/Leg section and stays markable |
| **Cores** | `STANDARD CORES` → `DESTROYER CORES` → `RECON CORES` → `VANDAL CORES` → `TRIAGE CORES` → `ASSASSIN CORES` → `THIEF CORES` → `SENTINEL CORES` → `BISHOP CORES` | `STANDARD CORES` holds the 9 default cores followed by the non-default universal Standard cores. Each shell section sorts common → rare. |
| **Salvage / C.A.R.R.I.** | Empty states | No schemas. |

`GRENADES` contains the non-default throwables: Flechette, Frag, Hack, Heat, Throwing Knife, Vector, Chem and EMP. `GADGETS` contains ammo crates, medical crates, Bubble Shield, Frost Mine, Proximity Sensor and Trap Pack. Smoke Grenade, Ammo Crate and Claymore Mine are default stock and live under `STANDARD EQUIPMENT`.

Sheet mod groups are merged into the in-game slot sections:

- **OPTIC**: CQC, AR, Precision, Sniper, LMG optics
- **MAGAZINE**: CQC, AR, Precision, LMG belt-fed, Shotgun, Volt Array, Volt Cell, Generator magazines
- **MUZZLE**: CQC barrel, Shotgun underbarrel, Volt Dampener, Ion Dampener
- **FOREGRIP**: AR and Shotgun grips
- **SPECIALIZED**: Precision barrels, CQC stocks, LMG shields, Generators

### Weapon mod rarities

Attachment mods (everything under the five general mod sections and `SPECIALIZED WEAPON MODS`) follow the in-game rarity rules:

- Normal (non-gold) mods roll **`Enhanced` + `Deluxe` + `Superior`** — 89 mods.
- **`Prestige`** mods are the unique gold ones and stay Prestige-only — 31 mods.
- **Darksight Lens** — `Deluxe` + `Superior` only.
- **Thermal sights** — `Duelist Lens`, `Shortwave Scout Optic`, `Thermal Optic` — `Superior` only.
- **Roman-numeral variants** — the suffix is the tier: `I` = Enhanced, `II` = Deluxe, `III` = Superior. This covers `Optic 1.4x I/II/III`, `Rangefinder Optic 1.3x I/II/III`, `Long Scope II/III`, and `Compartmental / Extra / Fastload / Slick Mag I/II/III`.
- Weapon chips keep their individual chip rarities.

Cards sort and tint by the lowest tier of the mod; multi-tier mods show all tiers in the detail panel and a segmented rarity strip along the top of the card.

### Rarity colours and card sizes

- Card backgrounds use the game/Rhea rarity palette as a subtle diagonal wash: **Standard** grey, **Enhanced** green, **Deluxe** blue, **Superior** purple, **Prestige** gold. Unlocked cards use a ~22% rarity tint fading into `#1a1d21`; missing cards use ~14% over the same slightly lifted base (art at 70% opacity) so disabled cells stay readable without neon saturation. Default items stay neutral dark with the diagonal hatch.
- Weapons take their colour from their schema tier (for example ARES RG is green Enhanced, BR33 is blue Deluxe, Impact H-AR is purple Superior).
- **Full weapon tiles** are 300×154 (Hardline PR, Overrun AR, Retaliator LMG, V75 SCAR, ARES RG, Conquest LMG, Demolition HMG, M77 Assault Rifle, Outland, Repeater HPR, Stryder M1T, Twin Tap HBR, V66 Lookout, V85 Circuit Breaker, BR33 Volley Rifle, Longshot, V00 ZEUS RG, Impact H-AR, Misriah 2442, V99 Channel Rifle).
- **Compact weapon tiles** are half-width, 145×154, matching the Armory: **CE Tactical Sidearm, V11 Punch, V22 Volt Thrower, V17 Flamethrower, Magnum MC, Copperhead RF, WSTR Combat Shotgun, Bully SMG, D54 Battle Pistol, Maverick, KKV-9SD, BRRT SMG**. They sort after the big weapons and begin on a new row. Names soft-wrap at spaces only (font and padding are tuned so even `FLAMETHROWER` stays whole).
- Normal items and chips use 118×114 tiles. Implant art is cropped to its content, shown ~10% larger than normal item icons and centred (94×68 in cards, 154×118 in Featured) so icons match the Armory scale.

### Card states

| State | Look | Click |
| --- | --- | --- |
| **Default available** | Darkest card, dimmed art, diagonal hatch, `DEFAULT AVAILABLE` prompt | Card click selects and opens details; never toggles |
| **Schema missing** | Grayed-out art (brighter than default, no hatch), darker rarity-shaded **X** badge with subtle gray frame | Card click selects; clicking the **X** badge (or the tier button) marks that schema tier unlocked |
| **Schema unlocked** | Full-colour art, rarity-coloured **check** badge | Card click selects; clicking the **check** badge (or the tier button) marks that schema tier missing again |
| **Selected** | Lime outline (beige for defaults) | Opens the **Featured** panel; each tier badge is its own hit target |

Badge backgrounds always follow the tier's rarity (Standard grey, Enhanced green, Deluxe blue, Superior purple, Prestige gold, Priority lime); unlocked badges use the bright rarity colour with a dark check, while missing badges dim that colour and show a light X. Multi-tier items get one badge per tier on the card and one `TIER — MARK AS ...` button per tier in the Featured panel. Clicking a card body only selects the item; schema state changes exclusively through those badges and buttons.

The 29 defaults are 7 weapons, 3 chips, 8XS Base Pack, Protector V1, 5 standard consumables (Patch Kit, Shield Charge, OS Debug, Mechanic's Kit, Mercy Kit), 3 standard equipment items (Smoke Grenade, Ammo Crate, Claymore Mine) and 9 standard cores. Standard implants rotate through the common pool, so `STANDARD IMPLANTS` is rendered as three `ROTATION ITEM` placeholders; every common (Standard-rarity) implant sits in its Head/Torso/Leg section, is markable, and its detail panel shows a greyed `DEFAULT (IN ARMOURY ROTATION)` notice above the tier buttons. `Advanced Patch Kit` and `Advanced OS Debug` are trackable, not default. The list is asserted by `model::tests::screenshots_defaults_are_marked`.

### Search

The search box sits in the Armory header and searches **every category at once**, regardless of the selected tab. Matching is case- and accent-insensitive (`pinata` finds **Piñata**), multi-word AND, and covers item names, sections, types, rarities and slots.

- `explosive` → 2 matches across Implants and Cores
- `barrel` → 22 matches across Weapons
- `enhanced` → 182 matches across all 5 categories

Press `Ctrl+F` or `/` to focus search, `Esc` to clear it, or use the inline clear button. Results are grouped as `CATEGORY / SECTION` so cross-category hits are obvious.

### Tracked for search

`TRACKED FOR SEARCH` is a top-level list in the left sidebar and stays visible on every tab and in search results. Select any item and press `TRACK FOR SEARCH` under the Featured progress summary to add it; press again (or the small × on a row) to remove it. Clicking a tracked row opens that item's Armory tab and selects it. The list keeps insertion order and is saved in the same local state file as unlocks.

### Possible spawns

Each item detail has a `POSSIBLE SPAWNS` block under the schema tiers. Reports live in `data/spawns.json` keyed by item id:

```json
{
  "version": 1,
  "spawns": {
    "consumable-panacea-kit": [
      { "map": "Outpost", "event": "Tick Queen", "tier": "Superior", "note": "optional" }
    ]
  }
}
```

`map` is required; `event`, `tier` and `note` are optional. Rows render the map as a lime chip, the event as an orange chip, the tier in its rarity colour and any note underneath. Current reports cover:

- **Weapons, weapon mods and chips** - Enhanced: `Any Map`, various containers (higher chance at weapon lockers/tool cabinets); Deluxe: `Outpost` / `Pinwheel` red-room and high-end strongboxes; Superior: `Outpost` / `Pinwheel` strongboxes only.
- **Backpacks and consumables** - Enhanced: `Perimeter` various containers; Deluxe/Superior: `Perimeter` / `Tick Queen` room only.
- **Implants and cores** - Enhanced: `Any Map` various containers; Deluxe/Superior: `Night Dire March` / `Upper Complex Challenge`.
- **Deluxe shield** - `Protector V2`: almost guaranteed from one of the strongboxes at `Upper Complex Challenge` end.

Items without a report (Prestige weapon mods/backpacks, Standard tiers, gadgets, grenades, keys, weapons without listed tiers, etc.) show `NO SPAWN DATA YET`. The spawn map is validated by unit tests (known item ids, non-empty map names, and key rule assertions).

### Featured panel

Clicking any card opens its detail view on the right:

- Large preview with rarity-tinted gradient (or diagonal hatch for default stock)
- Rarity, type and section
- Status callout: `SCHEMA UNLOCKED`, `SCHEMA MISSING`, `x / n TIERS UNLOCKED`, `ALL SCHEMAS UNLOCKED`, or `DEFAULT AVAILABLE`
- Action buttons for non-default items: one `MARK AS UNLOCKED` / `MARK AS MISSING` button for single-tier items, one per tier for multi-tier items
- Description and schema tiers (`ENHANCED`, `DELUXE`, `SUPERIOR`, `PRESTIGE`)
- Items without a rhea.sarl schema entry (for example **V75 SCAR**, **Stack Overflow**, **Maintenance Office**) remain trackable manually and say so explicitly

| Weapons list | Weapon mods | Cross-category search |
| --- | --- | --- |
| ![Weapons](docs/screenshots/weapons-list.webp) | ![Mods](docs/screenshots/weapon-mods.webp) | ![Search](docs/screenshots/search-cross-category.webp) |

| Unlocked schema detail | Default item detail | Schema tiers |
| --- | --- | --- |
| ![Unlocked](docs/screenshots/featured-unlocked.webp) | ![Default](docs/screenshots/featured-default.webp) | ![Tiers](docs/screenshots/featured-schema-tiers.webp) |

More captures: [Weapons top](docs/screenshots/armory-weapons.webp) · [Cores](docs/screenshots/cores.webp) · [Implants](docs/screenshots/implants.webp) · [Shields/Backpacks](docs/screenshots/shields-backpacks.webp) · [Darksight Lens / mod rarity detail](docs/screenshots/featured-mod-rarities.webp) · [Salvage empty state](docs/screenshots/salvage-empty.webp).

## Memory layout

The catalogue is built from an `ijson::IValue` DOM and stored in compact field types, following the measurements in silv's `docs/memory-benchmarks.md` (there ijson cut a log-record layer from ~4.8 KB to ~1.25 KB per record):

- **`ijson::IString`** (8-byte interned handle) for low-cardinality text — category, section, kind, slot, rarity, image, type text and schema tiers — so repeated values are stored once.
- **`CompactString`** for unique per-item text (id, name, description): short values stay inline (≤24 B) and long descriptions avoid intern-table overhead.
- **`SmallVec<[IString; 4]>`** for schema tiers, replacing one heap `Vec` allocation per item with an inline 40-byte array. `display_tiers` also returns a stack `SmallVec<[&str; 4]>` instead of cloning `Vec<String>` for every card rendered.
- Unused resident fields (`schema_slugs`, `price`) were dropped from the runtime `Item`; `spawns.json` uses the same ijson → `IString`/`SmallVec` path.
- `items.json` is parsed once at startup through `ijson`, then the DOM is dropped; the interned handles kept by `Item` stay shared.

Measured with the test-only counting allocator on Windows (original 511-item catalogue):

| representation | live bytes | live blocks |
| --- | ---: | ---: |
| old `serde_json` typed structs (`String`/`Vec`) | 345,156 B | 6,575 |
| ijson + `CompactString` + `SmallVec` | ≈181 KB (181–182k B) | ≈1,350 |
| reduction | **≈-47%** | **≈-79.5%** |

Cumulative startup allocations are roughly flat (≈6,589 → ≈6,120, ≈-7%) because the ijson parse and interning still allocate transiently; the win is in resident memory and fragmentation. Exact bytes vary by a few hundred between runs because of intern-table ordering. Reproduce the report with:

```sh
cargo test memory_report -- --ignored --test-threads=1 --nocapture
```

### Images and fonts

GPUI decodes each image to full-resolution BGRA and keeps it in its asset cache for the whole session, and the grid renders every card at once — so decoded pixel count, not file size, drove ~0.5 GB RSS. Item art is alpha-cropped (healing consumables keep their padded 160 px canvas so they don't outgrow the other cards), never upscaled, and stored as WebP (the only alpha-capable compressed format GPUI's bundled `image` features can decode): longest side ≤192 px for items, width ≤512 px for weapons. That cuts decoded RGBA from 230.6 MiB to 44.8 MiB (5.2×) and file size from 3.0 MiB to 1.7 MiB; measured process working set after startup is ~176 MB. AVIF would shrink files further but needs `image`'s `avif-native` (dav1d) decoder, which GPUI does not enable.

The bundled fonts are single-weight static faces, so labels no longer request `FontWeight::BOLD`: DirectWrite would emulate bold against Bounded's weight 500 face and produce uneven strokes.

## Run

Requires a recent stable Rust toolchain (tested with Rust 1.100 on Windows 11).

```sh
cargo run
```

Dependencies are compiled with `opt-level = 2` even in the dev profile, so the app is smooth while staying quick to rebuild. For a standalone executable, use `cargo build --release`.

A fresh launch starts at `0 / 740` unlocked. Progress is saved locally after every toggle (legacy state files with plain item ids keep working — a plain id unlocks all tiers of a multi-tier item):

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

Eleven model tests cover:

- dataset shape: 506 items, 29 defaults, 477 trackable items / 740 schema tiers, unique IDs, every item has an image
- the 32 screenshot-derived defaults are marked correctly and the two advanced consumables are not
- Armory section names and order for Weapons, Consumables, Implants and Cores
- common → rare ordering in every sorted section, big-before-compact within `WEAPONS`, plus fixed Armory order for `CONSUMABLES`
- weapon-mod rarity rules (triple-tier, gold, Darksight mods never Enhanced, thermal sights, Roman-numeral tiers)
- the 12 compact weapon tiles and the 20 full-width weapon tiles
- cross-category, multi-word and accent-insensitive search
- progress stats ignore defaults while still toggling tracked schemas
- multi-tier unlocks are stored and counted per tier, with legacy plain-id saves unlocking all tiers
- ignored `memory_report` test with a counting allocator: asserts the optimized catalogue stays under 70% of legacy live bytes and under one third of legacy live blocks
- tracked-for-search add / remove order, legacy state files without `tracked`, and corrupt-state recovery
- spawn data keys resolve to known item ids and contain non-empty maps/events

The built app was exercised through a Win32 harness and inspected via `PrintWindow` captures:

- clicking a card body only selects it (no schema change); clicking the card's check / X badge toggles state without changing the selection and writes `state.json`
- clicking default cards selects them without changing progress
- `TRACK FOR SEARCH` adds/removes the selected item, the tracked list persists across tab changes, clicking a row opens its tab/item, and the row × removes it without switching pages
- category buttons switch tabs and clear search/selection
- `Ctrl+F` (or `/`) focuses search without typing the shortcut into the field; plain `F` no longer hijacks typing; `Esc` clears the query
- wheel scrolling works; scrolling is keyed per category/search generation
- details, tier chips, cross-category search, empty states and the idle legend fit at the default 1440×900 window (1180×700 minimum)
- screenshots in `docs/screenshots/` were taken from the running app with a seeded progress file (`250 / 479`, 2 tracked items) so all card states and the tracked list are visible; a fresh state file starts at zero

## Web build

The same library compiles to WebAssembly with the official GPUI web platform
(`gpui_platform_web`). The desktop binary and wasm library share `src/app`,
`src/model` and `src/ui`; the wasm entrypoint is `src/web.rs` and the bundled
images/fonts/icons are embedded into the wasm binary via `build.rs` +
`src/assets.rs`. Progress on the web is stored in `localStorage`.

```powershell
rustup target add wasm32-unknown-unknown
cargo binstall wasm-bindgen-cli@0.2.130
./web/build.ps1                 # or ./web/build.sh
python -m http.server 8080 --directory web
```

Open `http://localhost:8080` in a browser with WebGL2 (WebGPU is used when
available, WebGL2 is the automatic fallback). Generated `web/wasm/` output is
gitignored; see `web/README.md` for details.

## Project layout

```
src/main.rs          desktop entrypoint (CLI flags, window bootstrap)
src/lib.rs           shared library root (desktop + wasm)
src/ui.rs            palette, fonts, rarity/status helpers, theme setup
src/app/             AppView state + UI split by area (mod, layout, sidebar, content, cards, featured, detail)
src/model/           catalogue, unlock state, stats, prices, spawns, state I/O, tests
src/assets.rs        embedded web AssetSource (images, patterns, salvage, kit icons)
src/web.rs           wasm-bindgen entrypoint using the GPUI web platform
build.rs             generates the embedded-asset table (wasm builds)
web/                 static web shell (index.html, main.js) + build scripts/README
data/items.json      item catalogue in Armory section/sort order (506 entries)
data/spawns.json     map/event/tier/note spawn reports keyed by item id
data/source/         original BemSchemas.ods spreadsheet
data/README.md       data provenance + naming/default/sorting rules
assets/items/        item art from rhea.sarl (310 files; implant icons cropped to content)
assets/weapons/      weapon renders composed from rhea.sarl layers
assets/fonts/        Belgiano Serif, Bounded, Iosevka Extended (Latin subset), UAV OSD Sans Mono
assets/icons/        Armory line icons + emblem + credits coin
assets/salvage/      salvage currency icons for tier prices
assets/patterns/     diagonal hatch tiles for default items
docs/screenshots/    captures of the running app
```

GPUI Kit supplies the app/window bootstrap, theme, `Input`, `Icon` and scrollbars; the custom Armory surfaces are built from GPUI primitives. `ijson`, `compact_str` and `smallvec` back the compact catalogue described under [Memory layout](#memory-layout). Fonts and item art are bundled locally so the app runs without network access.

## Data, credits and caveats

- Sheet data: **Bem's Schema Checklist V1.3** (`@universalhug` on Discord), retrieved from the shared Proton Drive file in the [r/MarathonGame post](https://www.reddit.com/r/MarathonGame/comments/1ymjy0x/community_spreadsheet_to_track_unlocked_schemas/). The original `.ods` is preserved in `data/source/`.
- Item art, rarities, descriptions and schema tiers: [rhea.sarl](https://rhea.sarl) (items and schemas indexes, retrieved 2026-12-17). Weapon renders were composed from rhea's default-skin layers; Stack Overflow uses the chip icon from marathon-guide.com and Drum Mag (Vector Rounds) / Maintenance Office reuse the closest matching rhea art.
- Equipment grouping into Grenades/Gadgets follows the community equipment indexes (MarathonMeta / TauCeti.GG), since rhea.sarl lists Equipment as one type.
- Default availability and section order were confirmed from in-game Armory screenshots provided during development; sorting rules were confirmed by the user (common → rare by default, `CONSUMABLES` rare → common, standard sections in Armory order).
- All Marathon assets and content are © Bungie, Inc. This is an unofficial fan tool, not affiliated with Bungie. Fonts are included for visual parity with the game/Rhea; check their licences before redistributing the repo publicly.
- Tracking is **per base item**, matching the spreadsheet — not per rarity tier. Higher-tier schemas are listed in the detail panel for context.
- Data is a static snapshot; there is no live game sync. Items not yet indexed by rhea.sarl stay manually trackable.
- `data/spawns.json` contains the current weapon/mod/chip, backpack/consumable, implant/core, and Deluxe shield spawn reports; columns without reports stay empty.

