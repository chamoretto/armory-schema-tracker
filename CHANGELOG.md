# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

<!-- git-cliff: end of header -->

## [Unreleased]

### Added

- Add Armory refresh countdown timer

## [0.1.4] - 2026-12-26

### Added

- Make content sections foldable ([bc9712e](https://github.com/chamoretto/armory-schema-tracker/commit/bc9712e54bb7c04a0f83891a441576f5c931b9b5))
- Add unique weapons with spawns and detail data ([f5c4e8a](https://github.com/chamoretto/armory-schema-tracker/commit/f5c4e8ae72daac75c4134a67230c5d6736a022de))
- Add new spawn discoveries and website link ([293cc71](https://github.com/chamoretto/armory-schema-tracker/commit/293cc7186388aa18ff1267771e33a986a6c1233b))

### Fixed

- Use official location names and Russian unique text ([04aef08](https://github.com/chamoretto/armory-schema-tracker/commit/04aef08981717dd8ba918723a8030aaacdf23475))

## [0.1.0] - 2026-12-22

### Added

- Add smooth scrolling and virtualize the item grid ([48957b9](https://github.com/chamoretto/armory-schema-tracker/commit/48957b92e71154758e4582a8904e7cce8424fd17))
- Localize Russian UI and add stats panel and language dropdown ([36ad560](https://github.com/chamoretto/armory-schema-tracker/commit/36ad560a6d3a9b2be8d45927abe72a9b62fdc14b))
- Add GitHub link and desktop self-update ([e472b86](https://github.com/chamoretto/armory-schema-tracker/commit/e472b86c1fef557fa0522d560d63c319e177baa1))
- Add offline PWA support ([5e4fab3](https://github.com/chamoretto/armory-schema-tracker/commit/5e4fab3f5c17f06ba879d24ff018e12c1329d90d))
- Add state import and export ([b876344](https://github.com/chamoretto/armory-schema-tracker/commit/b876344f24d1b81acc85023140c5dcd2a6fed73a))

### Fixed

- Match rhea.sarl gradients with CSS stop/angle compensation ([e7ff5e0](https://github.com/chamoretto/armory-schema-tracker/commit/e7ff5e0cd2ce87a519ccca3b8364649dc1d0f3bc))
- Harden state, search, accessibility and release packaging ([70c1da7](https://github.com/chamoretto/armory-schema-tracker/commit/70c1da7f239bdb744ed7af53bb9cdc4d118daa6b))
- Display item stats with values and rhea arrows ([a8b3776](https://github.com/chamoretto/armory-schema-tracker/commit/a8b37760f7b2096c01c03ecc9a9f95c1582428a4))
- Add mod description arrows and optic traits ([245929e](https://github.com/chamoretto/armory-schema-tracker/commit/245929ed77477d153e352da3b25a5c54b087bdaf))
- Harden state import and offline updates ([9fc2373](https://github.com/chamoretto/armory-schema-tracker/commit/9fc2373e572efbb2af8caba9da9b79397f84c845))
- Expose settings checkbox as checkbox and avoid pdb collision ([2ad18a3](https://github.com/chamoretto/armory-schema-tracker/commit/2ad18a357b3190424fc45901a24349573ef79a45))

### Removed

- Remove inaccessible Inferior items and fix F search shortcut/button ([aa5b504](https://github.com/chamoretto/armory-schema-tracker/commit/aa5b50486fcce59cef4038a27c9046f343897706))

### Documentation

- Document import order and generalize AGENTS.md ([25a75b7](https://github.com/chamoretto/armory-schema-tracker/commit/25a75b72b519926ae9ece16bb99f256f93aef324))

### Performance

- Optimize and strip wasm bundle ([8d35ae2](https://github.com/chamoretto/armory-schema-tracker/commit/8d35ae2df23d4b0f5dae62caad78e3be56d602c4))

### Styling

- Group imports by crate order ([f48a276](https://github.com/chamoretto/armory-schema-tracker/commit/f48a276fad45775316fd901619deb3c9430b604a))

### Miscellaneous Tasks

- Add contributing guide and GitHub automation ([a172b89](https://github.com/chamoretto/armory-schema-tracker/commit/a172b89e73c55c2e2027eaf692364e7a5a0279af))

### Other

- Build Armory-styled Marathon schema tracker with GPUI ([53ec972](https://github.com/chamoretto/armory-schema-tracker/commit/53ec9722d2a3f8ef7e20326b9687189861349fe6))
- Reorganize Armory sections and sort items common to rare ([c0e375c](https://github.com/chamoretto/armory-schema-tracker/commit/c0e375c41fe79e196418e1291c5c868b59e0488d))
- Add tracked-for-search list, badge-only toggles, and spawn system ([298e613](https://github.com/chamoretto/armory-schema-tracker/commit/298e613f928030bca161787f234e627c655b5423))
- Apply Armory mod rarities, rarity card gradients, compact weapon tiles, and implant icon sizing ([5b20d0f](https://github.com/chamoretto/armory-schema-tracker/commit/5b20d0f8c1c046d57eee34af39fc99670f42e731))
- Optimize catalogue memory with ijson interned strings, CompactString, and SmallVec ([9f4ede4](https://github.com/chamoretto/armory-schema-tracker/commit/9f4ede4b1b34a55e7088ecaf321acc2a6cabdac2))
- Fix icon centering, shrink item art, and drop synthetic bold on labels ([9928385](https://github.com/chamoretto/armory-schema-tracker/commit/99283854846286d63147271ccb403b8f99eb2a6c))
- Restore padded canvases for healing consumable icons ([1e44ec6](https://github.com/chamoretto/armory-schema-tracker/commit/1e44ec66f75257e36c421c77ecf6b4ffdea58910))
- Constrain image aspect ratio in cards; shrink mods and shields ([96283bc](https://github.com/chamoretto/armory-schema-tracker/commit/96283bc17868fab8a7abe7df0af70b1c6fc28fc0))
- Color schema badges by rarity and track multi-tier schemas per tier ([7eae1c2](https://github.com/chamoretto/armory-schema-tracker/commit/7eae1c21750c3c947b83f2b4597ed43698ffdcc3))
- Dim missing X badges instead of outlining them red ([7b2eb22](https://github.com/chamoretto/armory-schema-tracker/commit/7b2eb22610ce944f894d1212a1eaf682f9f6513f))
- Align tier badges under rarity stripes, dim missing badges, drop Enhanced from Darksight/scopes ([dff208f](https://github.com/chamoretto/armory-schema-tracker/commit/dff208fdf0aaef1b9bb82b457d2efa15fc2dfa44))
- Restore Enhanced tier for Cold Vigilance Scope and TwinScope Optic ([202579e](https://github.com/chamoretto/armory-schema-tracker/commit/202579e089b1f0d15b066ece3d2eeffb784518b7))
- Use fixed Armory order for CONSUMABLES section ([7e4e16a](https://github.com/chamoretto/armory-schema-tracker/commit/7e4e16ac41c24872d2f3b1f3d4b23553eda6facf))
- Rotate STANDARD IMPLANTS, make all common implants markable, add rotation notice ([ba69ed7](https://github.com/chamoretto/armory-schema-tracker/commit/ba69ed7408744b246f31845eb66393e11da04fb6))
- Render STANDARD IMPLANTS as rotation placeholders; put common implants in slot sections ([658a2e7](https://github.com/chamoretto/armory-schema-tracker/commit/658a2e7c65356349ad0f420a78aa2b53a70aef1b))
- Soften rarity card backgrounds and brighten disabled cards ([95cc5e8](https://github.com/chamoretto/armory-schema-tracker/commit/95cc5e8133365d0989aafc9f9214d3b485b9c1f0))
- Show tier prices with salvage icons and mark tracked cards with an eye badge ([bca5aef](https://github.com/chamoretto/armory-schema-tracker/commit/bca5aef4d58392f03cde10bf67201d165b432b6f))
- Enlarge salvage price icons and crop them to content ([8053dc4](https://github.com/chamoretto/armory-schema-tracker/commit/8053dc499b96f4a9d382e43048701fe12e948138))
- Add full-name tooltips to salvage and credit price icons ([25387ba](https://github.com/chamoretto/armory-schema-tracker/commit/25387ba72d98d184b57b2a69d172d93751442d87))
- Apply weapon-mod price rules to chips ([4677bd0](https://github.com/chamoretto/armory-schema-tracker/commit/4677bd0b06d17ea4aa0408d2756fb9771c10206c))
- Populate spawn reports for weapons, mods, consumables, implants, cores, and shields ([f1cc20e](https://github.com/chamoretto/armory-schema-tracker/commit/f1cc20e94e324d8e70f58b1aa1719b19101fe2f1))
- Corner-focused rarity gradient; slot-specific implant prices with common Unstable Gel ([27f4a46](https://github.com/chamoretto/armory-schema-tracker/commit/27f4a46f4475159326272f53e7f838febbf29b58))
- Rebind search focus shortcut from F to Ctrl+F ([3c4feef](https://github.com/chamoretto/armory-schema-tracker/commit/3c4feef42a92c873ff9a626b1a1a18c68f933134))
- Refactor into lib modules: model split by domain, app UI split by screen area ([7eb67fd](https://github.com/chamoretto/armory-schema-tracker/commit/7eb67fd4a4887c48bdb97338be507f9bcce10c88))
- Add WebAssembly target: embedded assets, localStorage state, wasm-bindgen entry, web shell and build scripts ([5978f01](https://github.com/chamoretto/armory-schema-tracker/commit/5978f01a5e21d6136600e4ac58cf493a146773cf))
- Add AGENTS.md development guide for LLM agents ([b7ea716](https://github.com/chamoretto/armory-schema-tracker/commit/b7ea71611cd2ab2c78c2e632e1d6dec4c1c95c91))
- Refresh docs and screenshots, align agent/git conventions, add legal and fair use notes ([305bba4](https://github.com/chamoretto/armory-schema-tracker/commit/305bba40ae4dfb018b3ee0a9e655cc303650a157))
- Update legal/fair use notes with Bungie official fan-content policy and Game Content Usage Rules ([e0f311d](https://github.com/chamoretto/armory-schema-tracker/commit/e0f311d0571e8e83da06a1e5fddaf22688c30b4f))
- Rename project to Armory Schema Tracker, add legal notice to UI footer, update policy notes ([4100c6e](https://github.com/chamoretto/armory-schema-tracker/commit/4100c6ecd2609ae4b1cfd02bc23810aa89612169))
- Use Phosphor blueprint icon across app/favicon/topbar; adopt rhea.sarl Oklab gradients ([a73eaa2](https://github.com/chamoretto/armory-schema-tracker/commit/a73eaa253e2637818016f939e6b296da9cc2eb75))


[Unreleased]: https://github.com/chamoretto/armory-schema-tracker/compare/v0.1.4...HEAD
[0.1.4]: https://github.com/chamoretto/armory-schema-tracker/compare/v0.1.0...v0.1.4
[0.1.0]: https://github.com/chamoretto/armory-schema-tracker/releases/tag/v0.1.0

