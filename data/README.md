# Data provenance

- `items.json` contains the 511 unique items extracted from **Bem's Schema Checklist V1.3** (sheet tab `Schemas V1.3`, dated 2026-12-16). The original spreadsheet is kept at `source/BemSchemas.ods`.
- The sheet repeats several implant and weapon-mod rows (copied dropdown ranges); `items.json` de-duplicates them per category and section.
- Images, rarities, descriptions and schema-tier information come from [rhea.sarl](https://rhea.sarl) (items + schemas indexes, retrieved 2026-12-17). Weapon renders were composed from rhea's layered weapon images.
- The 34 **default available** items were confirmed from in-game Armory screenshots: 7 weapons, 3 chips, 2 shields/backpacks, 7 consumables, 3 equipment items, 3 implants and 9 cores. Default items are excluded from schema progress.
- Names follow rhea/game spelling (for example *Demolition HMG*, *Chem Grenade*, *Guerrilla*, *Inoculation Kit*, *Piñata*, *Regen Matrix*). Sheet-only entries (*Maintenance Office*, *Stack Overflow*, *Drum Mag (Vector Rounds)*) use a closely matching image and remain trackable manually.
- All Marathon assets and content are © Bungie, Inc. This is an unofficial fan tool.
