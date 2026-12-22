# Third-party notices

The MIT license in `LICENSE` applies to this project's source code only.
Bundled game content, data, fonts, icons and other third-party assets remain
subject to their original owners' terms and licenses as described below.

## Marathon game content and data

Marathon and all related names, logos, item names, descriptions, images,
icons, artwork and other game content are trademarks and copyrights of
Bungie, Inc. or their respective owners. This is an unofficial,
non-commercial community tool and is not affiliated with or endorsed by
Bungie, Inc.

- Item checklist data: Bem's Schema Checklist V1.3 (`@universalhug` on
  Discord), preserved in `data/source/BemSchemas.ods`.
- Item art, rarities, descriptions, schema tiers, stats, stat arrow icons
  (`assets/arrows/`) and salvage price icons: [rhea.sarl](https://rhea.sarl),
  with the exceptions credited in `README.md` and `data/README.md`.
- Equipment grouping and spawn reports: community equipment indexes and
  player reports, as described in `data/README.md` and `data/spawns.json`.
- No official Marathon or Bungie logo is included.

## Fonts

The bundled fonts are distributed under the SIL Open Font License 1.1. The
license texts are kept next to the font files in `assets/fonts/` and are
copied into release and web bundles under `licenses/`:

- Playfair Display: `assets/fonts/OFL-PlayfairDisplay.txt`
- Unbounded: `assets/fonts/OFL-Unbounded.txt`
- JetBrains Mono: `assets/fonts/OFL-JetBrainsMono.txt`
- Play: `assets/fonts/OFL-Play.txt`

## Icons

- Phosphor Icons `blueprint` and `gear-six` (fill): MIT License, see
  `assets/icons/LICENSE-phosphor.txt`. The app icon, favicons and PWA icons are
  derived from `blueprint`; the topbar settings button uses `gear-six`.
- GitHub mark (`mark-github-16.svg`): GitHub Octicons, MIT License, see
  `assets/icons/LICENSE-octicons.txt`. GitHub and the GitHub logo are
  trademarks of GitHub, Inc.
- Other UI marks and category icons are part of this project's visual assets;
  Marathon-related imagery remains Bungie's or its owners' property.

## Libraries

Rust crate dependencies are listed in `Cargo.lock` and remain under their own
licenses.
