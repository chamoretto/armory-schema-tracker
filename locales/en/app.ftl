window-title = The Armory - Schema Tracker
brand-armory = ARMORY
brand-tracker = SCHEMA TRACKER

topbar-shells = SHELLS
topbar-vault = VAULT
topbar-armory = ARMORY
topbar-cradle = CRADLE
topbar-upgrades = UPGRADES
topbar-contracts = CONTRACTS
topbar-local-save = LOCAL SAVE
topbar-save-error = SAVE ERROR
topbar-season = SEASON 4 // SYMBIOSIS
topbar-settings-tooltip = Settings
settings-do-not-check-updates = Do not check updates
settings-import-state = Import state
settings-export-state = Export state
settings-state-imported = State imported
settings-state-exported = State exported
settings-state-import-failed = Import failed: { $reason }
settings-state-export-failed = Export failed: { $reason }
topbar-github-tooltip = Check source code, give a star if you like app
topbar-update = UPDATE
topbar-update-checking = CHECKING...
topbar-update-up-to-date = UP TO DATE
topbar-update-updating = UPDATING...
topbar-update-restart = RESTART TO UPDATE
topbar-update-cargo = USE CARGO
topbar-update-retry = RETRY UPDATE
topbar-update-checking-tooltip = Checking for updates...
topbar-update-up-to-date-tooltip = Up to date (v{ $version }) - click to check again
topbar-update-available-tooltip = Update available: { $current } -> { $latest } - click to install
topbar-update-updating-tooltip = Downloading and installing the update...
topbar-update-updated-tooltip = Updated to { $version }; restart the app to use it
topbar-update-cargo-tooltip = This binary is a cargo install; update with: { $command }
topbar-update-failed-tooltip = Update check failed: { $reason }; click to retry

language-toggle-tooltip = Language

header-title = THE ARMORY
header-refresh = REFRESH: { $time }
header-meta = { $count ->
    [one] SCHEMA TRACKER  //  SHEET V1.3  //  { $count } ITEM
   *[other] SCHEMA TRACKER  //  SHEET V1.3  //  { $count } ITEMS
}
header-subtitle-prefix = Track extracted schemas and default stock for your custom loadout, only for use in
header-subtitle-mode = Extraction mode.

search-placeholder = Search all items, mods, implants, keys...
search-shortcut = CTRL+F

kbd-click = CLICK
kbd-check-x = CHECK / X
kbd-esc = ESC
footer-select-item = select item
footer-toggle-schema = toggle schema
footer-search-all = search all categories
footer-clear-search = clear search
footer-data-credit = DATA: BEM'S SCHEMA CHECKLIST V1.3 + RHEA.SARL  -  UNOFFICIAL FAN TOOL
footer-legal = © Bungie, Inc. All rights reserved. Marathon, the Marathon logo, Bungie and the Bungie logo are among the trademarks of Bungie, Inc. This is an unofficial, non-commercial community tool and is not affiliated with or endorsed by Bungie.

category-weapons = WEAPONS
category-shields_backpacks = SHIELDS/BACKPACKS
category-consumables = CONSUMABLES
category-implants = IMPLANTS
category-cores = CORES
category-salvage = SALVAGE
category-carri = C.A.R.R.I.

sidebar-items = ITEMS
sidebar-events = EVENTS
sidebar-tracked = TRACKED FOR SEARCH
sidebar-tracked-empty = No active targets. Select an item, then press TRACK FOR SEARCH in the Featured panel.
sidebar-progress = TRACKER PROGRESS
sidebar-progress-copy = { $unlocked } / { $trackable } schemas unlocked
track-select-item = SELECT AN ITEM TO TRACK FOR SEARCH
track-button = TRACK FOR SEARCH
track-button-tracked = TRACKED FOR SEARCH · CLICK TO REMOVE

group-in-rotation = IN ARMOURY ROTATION
group-unique-meta = { $count } ITEMS // NO SCHEMAS
unique-watermark = UNIQUE
group-all-default = { $count } { $count ->
    [one] ITEM
   *[other] ITEMS
} · ALL DEFAULT
group-unlocked-meta = { $unlocked } / { $trackable } UNLOCKED · { $total } { $total ->
    [one] ITEM
   *[other] ITEMS
}

content-search-results = SEARCH RESULTS
content-search-meta = { $matches } { $matches ->
    [one] MATCH
   *[other] MATCHES
} ACROSS { $categories } { $categories ->
    [one] CATEGORY
   *[other] CATEGORIES
}
content-no-schemas-tracked = NO SCHEMAS TRACKED
content-category-progress = { $unlocked } / { $trackable } UNLOCKED
content-no-results-title = NO ITEMS FOUND
content-no-results-copy = Nothing in the Armory matches “{ $query }”. Try an item name, slot, rarity, category or key region.
content-clear-search = CLEAR SEARCH
content-empty-salvage-title = NO SCHEMAS IN SALVAGE
content-empty-salvage-copy = Salvage is not unlocked through schemas, so there is nothing to check off here. The Armory keeps Salvage under its own tab for upgrades and bartering.
content-empty-carri-title = NO SCHEMAS IN C.A.R.R.I.
content-empty-carri-copy = C.A.R.R.I. event rewards are not tracked by schemas. This tab mirrors the Armory navigation and stays empty until event unlocks exist.
content-rotation-item = ROTATION ITEM
card-available-by-default = AVAILABLE BY DEFAULT

featured-title = FEATURED
featured-progress = { $unlocked } / { $trackable } SCHEMAS UNLOCKED
featured-defaults = { $count } DEFAULT
featured-archive = ARCHIVE // { $code }
featured-source = SOURCE: RHEA.SARL
featured-select-item = SELECT AN ITEM
featured-idle-copy = Click an item to inspect it. Use its check / X badge to toggle a schema, and TRACK FOR SEARCH to add it to your active targets.
featured-card-states = CARD STATES
featured-legend-unlocked-title = SCHEMA UNLOCKED
featured-legend-unlocked-copy = Full-colour item with a rarity-coloured check. Multi-tier items get one badge per tier.
featured-legend-missing-title = SCHEMA MISSING
featured-legend-missing-copy = Dimmed item with a darker rarity tile, light X and subtle gray frame. Click its X to mark that schema tier as extracted.
featured-legend-default-title = AVAILABLE BY DEFAULT
featured-legend-default-copy = Dark card with diagonal lines. Always in stock — no schema needed.
featured-summary = { $trackable } trackable schemas · { $defaults } default items · progress saved on this device

detail-fallback-indexed = No field description is indexed for this item yet.
detail-fallback-not-indexed = Not listed in the rhea.sarl schema index yet. You can still track this item manually - use its check / X badge or the Featured buttons whenever you confirm the unlock in-game.
detail-status-default-title = AVAILABLE BY DEFAULT
detail-status-default-copy = Always in stock — no schema is required to buy this item.
detail-status-all-unlocked-title = ALL SCHEMAS UNLOCKED
detail-status-all-unlocked-copy = All { $count } tiers are recorded in your tracker.
detail-status-missing-title = SCHEMA MISSING
detail-status-missing-multi-copy = You haven't extracted any tier yet. Use the tier buttons below to mark one unlocked.
detail-status-partial-title = { $unlocked } / { $count } TIERS UNLOCKED
detail-status-partial-copy = Toggle each tier below as you extract its schema.
detail-status-unlocked-title = SCHEMA UNLOCKED
detail-status-unlocked-copy = Recorded in your tracker. This item is marked as available in your Armory.
detail-status-missing-single-copy = You haven't extracted this schema yet. Click the X badge on the card or the button below to mark it unlocked.
detail-rotation-notice = DEFAULT (IN ARMOURY ROTATION)
detail-mark-missing-tier = { $tier } — MARK AS MISSING
detail-mark-unlocked-tier = { $tier } — MARK AS UNLOCKED
detail-mark-missing = MARK AS MISSING
detail-mark-unlocked = MARK AS UNLOCKED
detail-no-schema-required = NO SCHEMA REQUIRED
detail-description = DESCRIPTION
detail-base-weapon = BASE WEAPON
detail-installed-mods = INSTALLED MODS
detail-stat-diff = STAT DIFF FROM BASE
detail-stat-same = SAME STATS AS BASE
detail-stats = STATS
detail-tiers-none-default = NO SCHEMA VARIANTS INDEXED
detail-tiers-indexed-default = SCHEMA VARIANTS INDEXED
detail-tiers-not-indexed = SCHEMA NOT INDEXED
detail-tiers-heading = SCHEMA TIERS
detail-tiers-copy-none-default = No higher-tier versions are indexed for this item. The default stock is always available without a schema.
detail-tiers-copy-indexed-default = The base item is always available. Higher-tier versions can still appear as schemas, but they don't gate the default stock.
detail-tiers-copy-not-indexed = This item isn't in the rhea.sarl schema index yet. It stays trackable manually.
detail-tiers-copy-indexed = Extract any listed tier to unlock this item in the Armory. Tracking is kept per tier.
detail-credits-tooltip = Credits
detail-spawns-heading = POSSIBLE SPAWNS
detail-spawns-heading-count = POSSIBLE SPAWNS  ·  { $count } { $count ->
    [one] LOCATION
   *[other] LOCATIONS
}
detail-no-spawn-data = NO SPAWN DATA YET
detail-no-spawn-copy = Map and event reports will appear here once they are added.

content-hide-missing = HIDE MISSING
content-hide-missing-empty-title = NO UNLOCKED SCHEMAS
content-hide-missing-empty-copy = HIDE MISSING is on and nothing in this tab has a check yet. Turn it off to see missing schemas.
content-hide-missing-search-title = NO UNLOCKED MATCHES
content-hide-missing-search-copy = Nothing unlocked matches "{ $query }" while HIDE MISSING is on. Turn it off to include missing schemas.
