# Data provenance

- `items.json` contains 566 items: 506 schema items extracted from **Bem's Schema Checklist V1.3** (sheet tab `Schemas V1.3`, dated 2026-12-16) plus 60 unique weapons from [rhea.sarl](https://rhea.sarl) (retrieved 2026-12-23). The 5 "Inferior" variants were removed because their schemas are inaccessible in game, and Priority-rarity unique variants are excluded. The original spreadsheet is kept at `source/BemSchemas.ods`.
- Russian unique weapon names and descriptions come from the official in-game localization in the local Marathon packages (retrieved 2026-12-23); map names also follow in-game labels (`Dire Marsh (Night)`, `Cryo Archive`). The Testament chip description uses the corrected Russian wording: "После очень короткого прицеливания значительно увеличивает дальность и помощь в прицеливании."
- Unique weapons (`unique_weapon: true`) live in `UNIQUE WEAPONS` and carry no schema tiers. Their `base_weapon`, `installed_mods` (locked slot mods) and `stat_diff` come from rhea detail cards; their layered renders were composed from rhea images. Installed mods keep their card image, optional second-effect trait (`trait_name` / `trait_description`) and inline `{arrow_up}`, `{arrow_down}`, `{status_toxin}`, `{status_overheat}`, `{status_frost}` markers; Russian names/descriptions/traits come from the official game localization. `Final Inferno` is stored as `Superior` (violet).
- The sheet repeats several implant and weapon-mod rows (copied dropdown ranges); `items.json` de-duplicates them per category and section.
- Images, rarities, descriptions and schema-tier information come from [rhea.sarl](https://rhea.sarl) (items + schemas indexes, retrieved 2026-12-17). Weapon renders were composed from rhea's layered weapon images. Mod description line arrows (`description_arrows`) and special mod traits (`trait_name` / `trait_description`, e.g. Thermal Sight and Darksight Scope) also come from rhea item cards.
- `stats.json` (version 2) contains per-rarity stat data from rhea.sarl item cards: numeric `values` for weapon-mod/chip ratings and implant stats, plus `effects` (label, amount, optional polarity) from mod and chip perk rules. Implants show numeric values; mods and chips show arrows up/down for ratings and bare relative effects, and explicit text for solid effects with a percent or unit (for example `+15% vs Compiler`, `4s`, `100%`, `+0.6 m/s`). Items with no ratings, stats or effects on the source cards are omitted and show no stats panel.
- The stat up/down arrow icons are the 40x40 PNGs from rhea.sarl (`assets/arrows/stat-up.png`, `assets/arrows/stat-down.png`).
- Equipment is split into **Grenades** and **Gadgets** using the community equipment indexes (MarathonMeta / TauCeti.GG), because rhea.sarl exposes Equipment as a single type:
  - Grenades: Flechette, Frag, Hack, Heat, Throwing Knife, Vector, Chem, EMP (and Smoke, which is standard stock).
  - Gadgets: Ammo Crates, Medical Crates, Bubble Shield, Frost Mine, Proximity Sensor, Trap Pack (and standard Ammo Crate / Claymore Mine).
- The **29 items available by default** follow the in-game Armory screenshots and community reports/corrections:
  - Weapons (7): Hardline PR, Overrun AR, Retaliator LMG, CE Tactical Sidearm, V11 Punch, V22 Volt Thrower, V17 Flamethrower
  - Chips (3): Endless Runner, Background Process, Buffer Overflow
  - Shields/Backpacks (2): 8XS Base Pack, Protector V1
  - Consumables (5): Patch Kit, Shield Charge, OS Debug, Mechanic's Kit, Mercy Kit
  - Equipment (3): Smoke Grenade, Ammo Crate, Claymore Mine (Red Signal Flare is not in the sheet)
  - Implants: none are locked defaults - the common pool rotates in the Armory, so `STANDARD IMPLANTS` is UI-only placeholder slots; every common (Standard-rarity) implant lives in its `HEAD IMPLANTS` / `TORSO IMPLANTS` / `LEG IMPLANTS` section and stays markable
  - Cores (9): Trophy Hunter, Bombing Run, Tag!, Hot Pursuit, Crime Spree, Fresh Install, Breathing Space, Safeguard, Launch Control
- `Advanced Patch Kit` and `Advanced OS Debug` are trackable, not default stock.

## Section and sort rules

Items in `items.json` are stored in display order, so the app can group contiguous items by `section`.

- **Default sort**: rarity common → rare (`Standard → Enhanced → Deluxe → Superior → Prestige`), ties alphabetical. Weapons sort by their schema tier (Standard → Superior).
- **Fixed order**: the `CONSUMABLES` section (non-standard consumables) follows Armory order: Panacea Kit, Self-Revive, Cardio Kick, Energy Amp, Advanced Patch Kit, Advanced Shield Charge, Advanced OS Debug, Advanced Mechanic's Kit, Signal Jammer, Anti-Virus Pack.
- **Fixed-order standard sections**:
  - `STANDARD WEAPONS`: the 7 default weapons then the 3 default chips in Armory order
  - `STANDARD CONSUMABLES`: Patch Kit, Shield Charge, OS Debug, Mechanic's Kit, Mercy Kit
  - `STANDARD EQUIPMENT`: Smoke Grenade, Ammo Crate, Claymore Mine
  - `STANDARD IMPLANTS`: no item rows in `items.json` - the UI renders three `ROTATION ITEM` placeholders; all common (Standard-rarity) implants are stored in their Head/Torso/Leg sections with a greyed `DEFAULT (IN ARMOURY ROTATION)` notice in details
  - `STANDARD CORES`: the 9 default cores in Armory order, then the non-default universal Standard cores (common → rare)
- **Weapons tab sections**: `UNIQUE WEAPONS` (folded by default; rhea grouping order) → `STANDARD WEAPONS` → `WEAPONS` → `WEAPON CHIP MODS` → `WEAPON OPTIC MODS` → `WEAPON MAGAZINE MODS` → `WEAPON MUZZLE MODS` → `WEAPON FOREGRIP MODS` → `SPECIALIZED WEAPON MODS` (LMG/HMG shields, foldable stocks, precision barrels, generators).
- **Consumables tab sections**: `STANDARD CONSUMABLES` → `STANDARD EQUIPMENT` → `CONSUMABLES` → `GRENADES` → `GADGETS` → `KEYS`.
- **Implants tab sections**: `STANDARD IMPLANTS` → `HEAD IMPLANTS` → `TORSO IMPLANTS` → `LEG IMPLANTS`.
- **Cores tab sections**: `STANDARD CORES` → `DESTROYER CORES` → `RECON CORES` → `VANDAL CORES` → `TRIAGE CORES` → `ASSASSIN CORES` → `THIEF CORES` → `SENTINEL CORES` → `BISHOP CORES`.
- **Shields/Backpacks tab sections**: `BACKPACKS` → `SHIELDS`, both common → rare.

## Weapon mod rarity rules

Attachment mods (`kind: "mod"`) use the in-game rarity sets, stored in `rarity` (lowest tier, used for sorting and tinting) and `schema_tiers`:

- **Normal non-gold mods** (85): `Enhanced`, `Deluxe`, `Superior`.
- **Gold mods** (31): `Prestige` only — unique mods.
- **Darksight mods** (5) - Darksight Holo/Optic/Scope/Surveyor/Lens: `Deluxe`, `Superior` only (no Enhanced tier). Other scopes (Cold Vigilance Scope, TwinScope Optic) keep the normal triple tier.
- **Thermal sights** — `Duelist Lens`, `Shortwave Scout Optic`, `Thermal Optic`: `Superior` only.
- **Roman-numeral mods** (20): suffix is the tier — `I` = Enhanced, `II` = Deluxe, `III` = Superior.
- **Chips** keep their individual chip rarities and are not expanded.

Weapon mod sections are sorted by lowest rarity then name. Weapons use schema tier for colour/sort; `WEAPONS` stores big weapon tiles first, then compact weapons (which render on a fresh row). Compact weapons: CE Tactical Sidearm, V11 Punch, V22 Volt Thrower, V17 Flamethrower, Magnum MC, Copperhead RF, WSTR Combat Shotgun, Bully SMG, D54 Battle Pistol, Maverick, KKV-9SD, BRRT SMG.

Implant art files in `assets/items/` are cropped to their content bounding box (with a small transparent margin) and scaled up, so the 320×160 source frames no longer waste most of the card. Rarity colours on cards use the Rhea palette: Standard `#c5c5cb`, Enhanced `#01df83`, Deluxe `#479ce8`, Superior `#ae2aea`, Prestige `#efd806`.

## Spawn reports (`spawns.json`)

Possible map/event locations are keyed by item id:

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

- `map` is required; `event`, `tier` and `note` are optional.
- Multiple reports per item are allowed; each renders as its own row under `POSSIBLE SPAWNS`.
- `tier` uses rarity names (`Standard`, `Enhanced`, `Deluxe`, `Superior`, `Prestige`) and is coloured accordingly.
- `spawns.json` is populated from the current reports:
  - weapons, weapon mods and chips: Enhanced `Any Map` (various containers; higher chance at weapon lockers/tool cabinets), Deluxe `Outpost / Pinwheel` (red-room + high-end strongboxes), Superior `Outpost / Pinwheel` strongboxes only
  - gold (Prestige) weapon mods: `Outpost / Pinwheel` (strongboxes behind Command Wing in PvE; strongboxes in Pinwheel in PvP; since 2026-12-22)
  - backpacks and consumables: Enhanced `Perimeter` various containers plus `Any Map` tool carts; Deluxe/Superior `Perimeter / Tick Queen` room only; Prestige ("gold") backpacks (`24XS Ammo Pack+`, `24XS Med Pack+`, `24XS Sneak Pack+`) item and schema from the `Perimeter / Tick Queen` reward room since 2026-12-22 (season week 3)
  - equipment and `Reinforced Shields V1`: Enhanced `Any Map` tool carts
  - implants and cores: Enhanced `Any Map` various containers; Deluxe/Superior `Dire Marsh (Night) / Upper Complex Challenge`
  - unique weapons: `Pestilent` and `3D Printer` in the `Perimeter / Tick Queen` room; `Exitus` in the `Perimeter / Tick Queen` reward room; `Circuit Overload`, `Siege Engine LMG` and `Two Pair` in the oval fungus-covered crate in the post-Tick Queen extract room (`Perimeter / Tick Queen`, green-key arsenal room); `Conjuration` and `Agony Disciple`, `D54 Raptor` and `Misery Surge` in the `Dire Marsh (Night) / Upper Complex Challenge` boss loot room (Complex region, upper Complex / Complex Control); `The Tyrant` (`Cryo Archive / Vault 4`), `Competitive Integrity` (`Vault 5`), `Torment Disciple` (`Vault 1`), `Nemesis Siphon` (`Vault 2`), `Hand of Fate` (`Vault 3`; unique version builds 3 Prize Fighter stacks instead of 2) and `DRRVISH` (`Vault 6`) from Cryo Archive vaults; `Brass Knuckle` from the `Anomalous Rift` boss in `Dire Marsh (Night)` (Anomaly rifts); `Tilt-Shift LS`, `Quicksight` and `The Boss` in the `Perimeter` red room; `Final Inferno` from the `Tick Queen` boss and the `Perimeter / Reservoir` puzzle room
  - `Protector V2` (Deluxe shield): almost guaranteed from one of the strongboxes at `Upper Complex Challenge` end; `Protector V3` (Superior shield): `Upper Complex Challenge`; Prestige ("gold") shields `Reinforced Shields V2` and `Spectre Armor`: `Dire Marsh (Night) / Upper Complex Challenge` boss loot room (upper Complex, room after boss; item and schema)
  - Superior keys: `Outpost / Pinwheel` strongboxes and `Dire Marsh (Night) / Upper Complex Challenge` boss loot room
  - `Misriah 2442`: random Folio near Data Wall on `Perimeter`; `Parting Gift`: tool cart in `Outpost / Pinwheel`
  - faction standard contracts (any map except TDM): CyberAcme backpacks, NuCaloric consumables, Traxus weapons and weapon mods, MIDA equipment, Arachne implants, Sekiguchi cores; rank 20+ lists Enhanced, VIP 10+ lists Deluxe, and drops have a small chance to upgrade one tier (for example an Enhanced Arachne contract can drop the Deluxe variant)
- `cargo test` validates that every key is a known item id, every report has a non-empty map, and the main rules above are present.

## Naming

Names follow rhea/game spelling (for example *Demolition HMG*, *Chem Grenade*, *Guerrilla*, *Inoculation Kit*, *Piñata*, *Regen Matrix*). Sheet-only entries (*Maintenance Office*, *Stack Overflow*, *Drum Mag (Vector Rounds)*) use a closely matching image and remain trackable manually.

© Bungie, Inc. All rights reserved. Marathon, the Marathon logo, Bungie and the Bungie logo are among the trademarks of Bungie, Inc. This is an unofficial, non-commercial community tool and is not affiliated with or endorsed by Bungie.

Marathon-related data, item names, images, icons, fonts, artwork and other game content belong to their respective owners, including Bungie, Inc. and the community sources credited in this file. Third-party data, fonts and assets remain subject to their original licenses and terms.

Bungie's official fan-content guidance is in the Bungie Help article "Intellectual Property and Trademarks" (https://help.bungie.net/hc/en-us/articles/360049201911-Intellectual-Property-and-Trademarks) and the "Game Content Usage Rules" in the Bungie Terms of Use (https://www.bungie.net/en-us/view/bungie/terms). The policy supports non-commercial fan-created content using Bungie game assets subject to conditions, can change or be withdrawn at any time, and forbids selling or earning revenue (including ads, subscriptions, paid or ad-supported apps), using a Bungie game name in the content title, and infringing others' rights.

Fair use (for example 17 U.S.C. section 107 in the United States) is a fact-specific defence, not an automatic permission or guarantee, and other rights such as trademark or contract terms may still apply. This project is non-commercial and is not legal advice from its contributors.

If you are a rights holder and believe that the project violates fair use principles or Bungie's content usage rules, something should be corrected or removed, please open an issue.
