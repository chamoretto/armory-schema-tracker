# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

<!-- git-cliff: end of header -->

## [Unreleased]

### Added

- Add smooth scrolling and virtualize the item grid
- Localize Russian UI and add stats panel and language dropdown
- Add GitHub link and desktop self-update
- Add offline PWA support
- Add state import and export

### Fixed

- Match rhea.sarl gradients with CSS stop/angle compensation
- Harden state, search, accessibility and release packaging
- Display item stats with values and rhea arrows
- Add mod description arrows and optic traits
- Harden state import and offline updates
- Expose settings checkbox as checkbox and avoid pdb collision

### Removed

- Remove inaccessible Inferior items and fix F search shortcut/button

### Documentation

- Document import order and generalize AGENTS.md

### Performance

- Optimize and strip wasm bundle

### Styling

- Group imports by crate order

### Miscellaneous Tasks

- Add contributing guide and GitHub automation

### Other

- Build Armory-styled Marathon schema tracker with GPUI
- Reorganize Armory sections and sort items common to rare
- Add tracked-for-search list, badge-only toggles, and spawn system
- Apply Armory mod rarities, rarity card gradients, compact weapon tiles, and implant icon sizing
- Optimize catalogue memory with ijson interned strings, CompactString, and SmallVec
- Fix icon centering, shrink item art, and drop synthetic bold on labels
- Restore padded canvases for healing consumable icons
- Constrain image aspect ratio in cards; shrink mods and shields
- Color schema badges by rarity and track multi-tier schemas per tier
- Dim missing X badges instead of outlining them red
- Align tier badges under rarity stripes, dim missing badges, drop Enhanced from Darksight/scopes
- Restore Enhanced tier for Cold Vigilance Scope and TwinScope Optic
- Use fixed Armory order for CONSUMABLES section
- Rotate STANDARD IMPLANTS, make all common implants markable, add rotation notice
- Render STANDARD IMPLANTS as rotation placeholders; put common implants in slot sections
- Soften rarity card backgrounds and brighten disabled cards
- Show tier prices with salvage icons and mark tracked cards with an eye badge
- Enlarge salvage price icons and crop them to content
- Add full-name tooltips to salvage and credit price icons
- Apply weapon-mod price rules to chips
- Populate spawn reports for weapons, mods, consumables, implants, cores, and shields
- Corner-focused rarity gradient; slot-specific implant prices with common Unstable Gel
- Rebind search focus shortcut from F to Ctrl+F
- Refactor into lib modules: model split by domain, app UI split by screen area
- Add WebAssembly target: embedded assets, localStorage state, wasm-bindgen entry, web shell and build scripts
- Add AGENTS.md development guide for LLM agents
- Refresh docs and screenshots, align agent/git conventions, add legal and fair use notes
- Update legal/fair use notes with Bungie official fan-content policy and Game Content Usage Rules
- Rename project to Armory Schema Tracker, add legal notice to UI footer, update policy notes
- Use Phosphor blueprint icon across app/favicon/topbar; adopt rhea.sarl Oklab gradients



