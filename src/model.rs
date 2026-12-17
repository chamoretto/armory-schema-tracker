use compact_str::CompactString;
use ijson::{IObject, IString, IValue};
use serde::{Deserialize, Serialize};
use smallvec::SmallVec;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub const DATA_JSON: &str = include_str!("../data/items.json");
pub const SPAWNS_JSON: &str = include_str!("../data/spawns.json");

/// Item strings are `ijson::IString` handles (8 bytes, short strings inline,
/// longer ones interned process-wide). Lists are inline `SmallVec`s because an
/// item never has more than four schema tiers or slugs.
pub type StringList = SmallVec<[IString; 4]>;

#[derive(Debug, Clone)]
pub struct Item {
    // Unique per-item text stays inline in CompactString (<= 24 B) instead of
    // paying intern-table overhead.
    pub id: CompactString,
    pub name: CompactString,
    pub description: CompactString,
    // Low-cardinality text is interned by ijson and shared across all items.
    pub category: IString,
    pub section: IString,
    pub kind: IString,
    pub slot: IString,
    pub rarity: IString,
    pub image: IString,
    pub type_text: IString,
    pub schema_tiers: StringList,
    pub schema_indexed: bool,
    pub default: bool,
}

#[derive(Debug, Clone)]
pub struct DataFile {
    pub items: Vec<Item>,
}

fn field_string(object: &IObject, key: &str) -> IString {
    object
        .get(key)
        .and_then(|value| value.as_string())
        .cloned()
        .unwrap_or_default()
}

fn field_compact(object: &IObject, key: &str) -> CompactString {
    object
        .get(key)
        .and_then(|value| value.as_string())
        .map(|value| CompactString::from(value.as_str()))
        .unwrap_or_default()
}

fn optional_string(object: &IObject, key: &str) -> Option<IString> {
    object.get(key).and_then(|value| value.as_string()).cloned()
}

fn field_bool(object: &IObject, key: &str) -> bool {
    object
        .get(key)
        .and_then(|value| value.to_bool())
        .unwrap_or(false)
}

fn field_strings(object: &IObject, key: &str) -> StringList {
    let mut out = StringList::new();
    if let Some(values) = object.get(key).and_then(|value| value.as_array()) {
        out.extend(values.iter().filter_map(|value| value.as_string().cloned()));
    }
    out
}

/// Parses the embedded catalogue through an `ijson::IValue` DOM. The DOM is
/// dropped right away; the compact `Item` values keep the interned strings.
pub fn load_data(json: &str) -> DataFile {
    let root: IValue = serde_json::from_str(json).expect("embedded item data is valid JSON");
    let values = root
        .get("items")
        .and_then(|value| value.as_array())
        .expect("item data has an items array");
    let mut items = Vec::with_capacity(values.len());
    for value in values.iter() {
        let object = value.as_object().expect("item entry is an object");
        items.push(Item {
            id: field_compact(object, "id"),
            name: field_compact(object, "name"),
            description: field_compact(object, "description"),
            category: field_string(object, "category"),
            section: field_string(object, "section"),
            kind: field_string(object, "kind"),
            slot: field_string(object, "slot"),
            rarity: field_string(object, "rarity"),
            image: field_string(object, "image"),
            type_text: field_string(object, "type_text"),
            schema_tiers: field_strings(object, "schema_tiers"),
            schema_indexed: field_bool(object, "schema_indexed"),
            default: field_bool(object, "default"),
        });
    }
    DataFile { items }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Category {
    Weapons,
    ShieldsBackpacks,
    Consumables,
    Implants,
    Cores,
    Salvage,
    Carri,
}

impl Category {
    pub const ALL: [Category; 7] = [
        Category::Weapons,
        Category::ShieldsBackpacks,
        Category::Consumables,
        Category::Implants,
        Category::Cores,
        Category::Salvage,
        Category::Carri,
    ];

    pub fn slug(self) -> &'static str {
        match self {
            Category::Weapons => "weapons",
            Category::ShieldsBackpacks => "shields_backpacks",
            Category::Consumables => "consumables",
            Category::Implants => "implants",
            Category::Cores => "cores",
            Category::Salvage => "salvage",
            Category::Carri => "carri",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Category::Weapons => "WEAPONS",
            Category::ShieldsBackpacks => "SHIELDS/BACKPACKS",
            Category::Consumables => "CONSUMABLES",
            Category::Implants => "IMPLANTS",
            Category::Cores => "CORES",
            Category::Salvage => "SALVAGE",
            Category::Carri => "C.A.R.R.I.",
        }
    }

    pub fn from_slug(slug: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.slug() == slug)
    }

    pub fn icon(self) -> &'static [u8] {
        match self {
            Category::Weapons => include_bytes!("../assets/icons/weapons.svg"),
            Category::ShieldsBackpacks => include_bytes!("../assets/icons/shields_backpacks.svg"),
            Category::Consumables => include_bytes!("../assets/icons/consumables.svg"),
            Category::Implants => include_bytes!("../assets/icons/implants.svg"),
            Category::Cores => include_bytes!("../assets/icons/cores.svg"),
            Category::Salvage => include_bytes!("../assets/icons/salvage.svg"),
            Category::Carri => include_bytes!("../assets/icons/carri.svg"),
        }
    }

    pub fn is_empty_category(self) -> bool {
        matches!(self, Category::Salvage | Category::Carri)
    }
}

pub fn category_of(item: &Item) -> Category {
    Category::from_slug(item.category.as_str()).unwrap_or(Category::Weapons)
}

/// Weapon cards that use the half-width Armory tile (sidearms, SMGs and
/// similar compact weapons). Everything else keeps the full-width weapon tile.
pub fn is_compact_weapon(name: &str) -> bool {
    matches!(
        name,
        "CE Tactical Sidearm"
            | "V11 Punch"
            | "V22 Volt Thrower"
            | "V17 Flamethrower"
            | "Magnum MC"
            | "Copperhead RF"
            | "WSTR Combat Shotgun"
            | "Bully SMG"
            | "D54 Battle Pistol"
            | "Maverick"
            | "KKV-9SD"
            | "BRRT SMG"
    )
}

/// Case- and accent-insensitive search text.
pub fn fold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        let lower = ch.to_ascii_lowercase();
        let mapped = match lower {
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            _ => lower,
        };
        out.push(mapped);
    }
    out
}

pub fn item_haystack(item: &Item) -> String {
    format!(
        "{} {} {} {} {} {} {}",
        item.name,
        item.section,
        category_of(item).label(),
        item.type_text,
        item.rarity,
        item.slot,
        item.kind
    )
}

pub fn matches_query(item: &Item, query: &str) -> bool {
    let haystack = fold(&item_haystack(item));
    fold(query)
        .split_whitespace()
        .all(|token| haystack.contains(token))
}

/// Cross-category search: searches every item regardless of the active Armory tab.
pub fn filter_items(items: &[Item], query: &str) -> Vec<usize> {
    if query.trim().is_empty() {
        return Vec::new();
    }
    items
        .iter()
        .enumerate()
        .filter(|(_, item)| matches_query(item, query))
        .map(|(index, _)| index)
        .collect()
}

/// Armory price for one schema tier: either credits or a quantity of salvage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Price {
    Credits(u32),
    Salvage { qty: u32, icon: &'static str },
}

pub fn format_credits(amount: u32) -> String {
    if amount >= 1000 {
        let whole = amount / 1000;
        let frac = (amount % 1000) / 100;
        if frac == 0 {
            format!("{whole}k")
        } else {
            format!("{whole}.{frac}k")
        }
    } else {
        amount.to_string()
    }
}

pub fn salvage_name(icon: &str) -> &'static str {
    match icon {
        "deimosite-rods" => "Deimosite Rods",
        "cetinite-rods" => "Cetinite Rods",
        "biolens-seed" => "Biolens Seed",
        "alien-alloy" => "Alien Alloy",
        "dermachem-pack" => "Dermachem Pack",
        "neurochem-pack" => "Neurochem Pack",
        "predictive-framework" => "Predictive Framework",
        "hazard-capsule" => "Hazard Capsule",
        "altered-wire" => "Altered Wire",
        "anomalous-wire" => "Anomalous Wire",
        "reflex-coil" => "Reflex Coil",
        "synapse-cube" => "Synapse Cube",
        "ballistic-turbine" => "Ballistic Turbine",
        "tarax-seed" => "Tarax Seed",
        "sparkleaf" => "Sparkleaf",
        "dynamic-compounds" => "Dynamic Compounds",
        "volatile-compounds" => "Volatile Compounds",
        "uesc-obedience-matrix" => "UESC Obedience Matrix",
        "shell-id" => "Shell ID",
        "unstable-gel" => "Unstable Gel",
        "biomata-node" => "Biomata Node",
        "drone-resin" => "Drone Resin",
        "biomata-resin" => "Biomata Resin",
        "fractal-circuit" => "Fractal Circuit",
        "paradox-circuit" => "Paradox Circuit",
        _ => "Salvage",
    }
}

/// Schema-tier price rules from the in-game Armory economy.
pub fn tier_price(item: &Item, tier: &str) -> Option<Price> {
    // Consumables are priced per item rather than purely by tier.
    match item.name.as_str() {
        "Panacea Kit" => return Some(Price::Credits(500)),
        "Self-Revive" => {
            return Some(Price::Salvage {
                qty: 1,
                icon: "ballistic-turbine",
            });
        }
        "Cardio Kick" | "Energy Amp" => {
            return Some(Price::Salvage {
                qty: 1,
                icon: "tarax-seed",
            });
        }
        _ => {}
    }
    let salvage = |qty: u32, icon: &'static str| Some(Price::Salvage { qty, icon });
    match item.kind.as_str() {
        "mod" | "chip" => match tier {
            "Enhanced" => salvage(1, "deimosite-rods"),
            "Deluxe" => salvage(1, "cetinite-rods"),
            "Superior" => salvage(1, "biolens-seed"),
            "Prestige" => salvage(1, "alien-alloy"),
            _ => None,
        },
        "implant" => match tier {
            "Standard" => salvage(2, "unstable-gel"),
            "Enhanced" => match item.section.as_str() {
                "HEAD IMPLANTS" => salvage(1, "fractal-circuit"),
                "TORSO IMPLANTS" => salvage(1, "drone-resin"),
                _ => salvage(1, "dermachem-pack"),
            },
            "Deluxe" => match item.section.as_str() {
                "HEAD IMPLANTS" => salvage(1, "paradox-circuit"),
                "TORSO IMPLANTS" => salvage(1, "biomata-resin"),
                _ => salvage(1, "neurochem-pack"),
            },
            "Superior" => salvage(1, "predictive-framework"),
            "Prestige" => salvage(1, "hazard-capsule"),
            _ => None,
        },
        "core" => match tier {
            "Enhanced" => salvage(1, "altered-wire"),
            "Deluxe" => salvage(1, "anomalous-wire"),
            "Superior" => salvage(1, "reflex-coil"),
            "Prestige" => salvage(1, "synapse-cube"),
            _ => None,
        },
        "backpack" => match tier {
            "Enhanced" => Some(Price::Credits(500)),
            "Deluxe" => Some(Price::Credits(2800)),
            "Superior" => Some(Price::Credits(8200)),
            _ => None,
        },
        "shield" => match tier {
            "Enhanced" => Some(Price::Credits(1200)),
            "Deluxe" => Some(Price::Credits(4000)),
            _ => None, // Superior price is not known in game yet.
        },
        "consumable" => match tier {
            "Enhanced" => salvage(1, "sparkleaf"),
            _ => None,
        },
        "equipment" => {
            if item.section.as_str() == "GRENADES" {
                match tier {
                    "Enhanced" => salvage(2, "dynamic-compounds"),
                    "Deluxe" => salvage(2, "volatile-compounds"),
                    _ => None,
                }
            } else if item.section.as_str() == "GADGETS" {
                match tier {
                    "Enhanced" => salvage(1, "dynamic-compounds"),
                    "Deluxe" => salvage(1, "volatile-compounds"),
                    _ => None,
                }
            } else {
                None
            }
        }
        "key" => match tier {
            "Deluxe" => salvage(5, "uesc-obedience-matrix"),
            "Superior" => salvage(4, "shell-id"),
            "Prestige" => salvage(10, "shell-id"),
            _ => None,
        },
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Stats {
    pub unlocked: usize,
    pub trackable: usize,
    pub total: usize,
    pub defaults: usize,
}

/// Items with more than one schema tier get one checkbox per tier; put the
/// tier in the unlock key so each rarity is tracked independently.
pub fn is_multi_tier(item: &Item) -> bool {
    item.schema_tiers.len() > 1
}

pub fn unlock_key(id: &str, tier: &str) -> String {
    format!("{id}::{tier}")
}

pub fn tier_unlocked(item: &Item, tier: &str, unlocked: &BTreeSet<String>) -> bool {
    if item.default {
        return false;
    }
    if is_multi_tier(item) {
        unlocked.contains(&unlock_key(item.id.as_str(), tier))
            // Old state files stored the plain item id; treat it as all tiers.
            || unlocked.contains(item.id.as_str())
    } else {
        unlocked.contains(item.id.as_str())
    }
}

pub fn any_tier_unlocked(item: &Item, unlocked: &BTreeSet<String>) -> bool {
    if item.default {
        return false;
    }
    if is_multi_tier(item) {
        unlocked.contains(item.id.as_str())
            || item
                .schema_tiers
                .iter()
                .any(|tier| unlocked.contains(&unlock_key(item.id.as_str(), tier.as_str())))
    } else {
        unlocked.contains(item.id.as_str())
    }
}

pub fn toggle_unlock(unlocked: &mut BTreeSet<String>, item: &Item, tier: Option<&str>) {
    if item.default {
        return;
    }
    if is_multi_tier(item) {
        let legacy = item.id.as_str().to_owned();
        if unlocked.remove(&legacy) {
            for existing in &item.schema_tiers {
                unlocked.insert(unlock_key(item.id.as_str(), existing.as_str()));
            }
        }
        let tier = tier.unwrap_or(item.rarity.as_str());
        let key = unlock_key(item.id.as_str(), tier);
        if !unlocked.remove(&key) {
            unlocked.insert(key);
        }
    } else {
        let key = item.id.as_str().to_owned();
        if !unlocked.remove(&key) {
            unlocked.insert(key);
        }
    }
}

pub fn stats_for<'a>(items: impl Iterator<Item = &'a Item>, unlocked: &BTreeSet<String>) -> Stats {
    let mut stats = Stats::default();
    for item in items {
        stats.total += 1;
        if item.default {
            stats.defaults += 1;
        } else if is_multi_tier(item) {
            stats.trackable += item.schema_tiers.len();
            stats.unlocked += item
                .schema_tiers
                .iter()
                .filter(|tier| tier_unlocked(item, tier.as_str(), unlocked))
                .count();
        } else {
            stats.trackable += 1;
            if unlocked.contains(item.id.as_str()) {
                stats.unlocked += 1;
            }
        }
    }
    stats
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackerState {
    #[serde(default)]
    pub unlocked: BTreeSet<String>,
    /// Items the player is currently hunting ("tracked for search"), in the
    /// order they were added.
    #[serde(default)]
    pub tracked: Vec<String>,
}

/// A reported spawn location. `event` covers named events/activities; `tier`
/// and `note` are optional refinements (e.g. a Prestige-only drop).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spawn {
    pub map: IString,
    pub event: Option<IString>,
    pub tier: Option<IString>,
    pub note: Option<IString>,
}

pub type SpawnList = SmallVec<[Spawn; 2]>;
pub type SpawnMap = BTreeMap<String, SpawnList>;

#[derive(Debug, Clone, Default)]
pub struct SpawnData {
    #[allow(dead_code)]
    pub version: u32,
    pub spawns: SpawnMap,
}

/// Parses `spawns.json` through the same compact ijson DOM as the catalogue.
pub fn parse_spawns() -> SpawnData {
    let Ok(root) = serde_json::from_str::<IValue>(SPAWNS_JSON) else {
        return SpawnData::default();
    };
    let mut spawns = SpawnMap::new();
    if let Some(entries) = root.get("spawns").and_then(|value| value.as_object()) {
        for (item_id, value) in entries.iter() {
            let mut locations = SpawnList::new();
            if let Some(values) = value.as_array() {
                for value in values.iter() {
                    let Some(object) = value.as_object() else {
                        continue;
                    };
                    let Some(map) = object.get("map").and_then(|value| value.as_string()) else {
                        continue;
                    };
                    locations.push(Spawn {
                        map: map.clone(),
                        event: optional_string(object, "event"),
                        tier: optional_string(object, "tier"),
                        note: optional_string(object, "note"),
                    });
                }
            }
            spawns.insert(item_id.as_str().to_owned(), locations);
        }
    }
    SpawnData {
        version: root
            .get("version")
            .and_then(|value| value.to_u32())
            .unwrap_or(1),
        spawns,
    }
}

/// Adds an item to the tracked-for-search list, or removes it if already there.
/// Returns true when the item is tracked after the call.
pub fn toggle_tracked(tracked: &mut Vec<String>, id: &str) -> bool {
    if let Some(position) = tracked.iter().position(|tracked_id| tracked_id == id) {
        tracked.remove(position);
        false
    } else {
        tracked.push(id.to_string());
        true
    }
}

pub fn load_state(path: &Path) -> TrackerState {
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

pub fn save_state(path: &Path, state: &TrackerState) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let bytes = serde_json::to_vec_pretty(state).map_err(io::Error::other)?;
    fs::write(path, bytes)
}

/// State location can be overridden for tests and screenshot runs.
pub fn state_path() -> PathBuf {
    if let Ok(path) = std::env::var("MARATHON_TRACKER_STATE") {
        return PathBuf::from(path);
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        return PathBuf::from(appdata)
            .join("marathon-schema-tracker")
            .join("state.json");
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("marathon-schema-tracker")
            .join("state.json");
    }
    PathBuf::from("marathon-schema-state.json")
}

/// Images are loaded from disk so the binary stays small; locate them next to
/// the repo, the executable, or an explicit override.
pub fn asset_root() -> PathBuf {
    if let Ok(path) = std::env::var("MARATHON_TRACKER_ASSETS") {
        return PathBuf::from(path);
    }
    if let Ok(cwd) = std::env::current_dir() {
        if cwd.join("assets").join("items").is_dir() {
            return cwd.join("assets");
        }
    }
    let manifest_assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    if manifest_assets.join("items").is_dir() {
        return manifest_assets;
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let next_to_exe = dir.join("assets");
            if next_to_exe.join("items").is_dir() {
                return next_to_exe;
            }
        }
    }
    PathBuf::from("assets")
}

#[cfg(test)]
pub mod alloc_counter {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::atomic::{AtomicUsize, Ordering};

    pub struct Counting;

    static LIVE: AtomicUsize = AtomicUsize::new(0);
    static BLOCKS: AtomicUsize = AtomicUsize::new(0);
    static ALLOCS: AtomicUsize = AtomicUsize::new(0);

    #[derive(Clone, Copy)]
    pub struct Snapshot {
        pub live: usize,
        pub blocks: usize,
        pub allocs: usize,
    }

    #[inline]
    fn record_alloc(size: usize) {
        LIVE.fetch_add(size, Ordering::Relaxed);
        BLOCKS.fetch_add(1, Ordering::Relaxed);
        ALLOCS.fetch_add(1, Ordering::Relaxed);
    }

    unsafe impl GlobalAlloc for Counting {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            let ptr = unsafe { System.alloc(layout) };
            if !ptr.is_null() {
                record_alloc(layout.size());
            }
            ptr
        }

        unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
            let ptr = unsafe { System.alloc_zeroed(layout) };
            if !ptr.is_null() {
                record_alloc(layout.size());
            }
            ptr
        }

        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
            BLOCKS.fetch_sub(1, Ordering::Relaxed);
            unsafe { System.dealloc(ptr, layout) }
        }

        unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
            let new_ptr = unsafe { System.realloc(ptr, layout, new_size) };
            if !new_ptr.is_null() {
                if new_size >= layout.size() {
                    LIVE.fetch_add(new_size - layout.size(), Ordering::Relaxed);
                } else {
                    LIVE.fetch_sub(layout.size() - new_size, Ordering::Relaxed);
                }
                ALLOCS.fetch_add(1, Ordering::Relaxed);
            }
            new_ptr
        }
    }

    /// Live bytes, live allocation blocks and cumulative allocations.
    pub fn snapshot() -> Snapshot {
        Snapshot {
            live: LIVE.load(Ordering::Relaxed),
            blocks: BLOCKS.load(Ordering::Relaxed),
            allocs: ALLOCS.load(Ordering::Relaxed),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> DataFile {
        load_data(DATA_JSON)
    }

    #[test]
    fn dataset_has_expected_shape() {
        let data = data();
        assert_eq!(data.items.len(), 506);
        assert_eq!(data.items.iter().filter(|i| i.default).count(), 29);
        let mut ids = BTreeSet::new();
        for item in &data.items {
            assert!(
                ids.insert(item.id.as_str().to_owned()),
                "duplicate id {}",
                item.id
            );
            assert!(!item.image.is_empty(), "{} has no image", item.name);
        }
        let stats = stats_for(data.items.iter(), &BTreeSet::new());
        assert_eq!(data.items.iter().filter(|item| !item.default).count(), 477);
        assert_eq!(stats.defaults, 29);
        assert_eq!(stats.trackable, 740);
        assert_eq!(stats.unlocked, 0);
    }

    #[test]
    fn screenshots_defaults_are_marked() {
        let data = data();
        for name in [
            "Hardline PR",
            "Overrun AR",
            "Retaliator LMG",
            "CE Tactical Sidearm",
            "V11 Punch",
            "V22 Volt Thrower",
            "V17 Flamethrower",
            "Endless Runner",
            "Background Process",
            "Buffer Overflow",
            "8XS Base Pack",
            "Protector V1",
            "Patch Kit",
            "Shield Charge",
            "OS Debug",
            "Mechanic's Kit",
            "Mercy Kit",
            "Smoke Grenade",
            "Ammo Crate",
            "Claymore Mine",
            "Trophy Hunter",
            "Bombing Run",
            "Tag!",
            "Hot Pursuit",
            "Crime Spree",
            "Fresh Install",
            "Breathing Space",
            "Safeguard",
            "Launch Control",
        ] {
            let item = data
                .items
                .iter()
                .find(|i| i.name.as_str() == name)
                .unwrap_or_else(|| panic!("missing {name}"));
            assert!(item.default, "{name} should be default available");
        }
        // Latest Armory correction: only five consumables are standard stock.
        for name in ["Advanced Patch Kit", "Advanced OS Debug"] {
            let item = data.items.iter().find(|i| i.name.as_str() == name).unwrap();
            assert!(!item.default, "{name} should be trackable, not default");
            assert_eq!(item.section.as_str(), "CONSUMABLES");
        }
        // Standard implants rotate in Armory (3 UI placeholders, no fixed items).
        assert!(
            data.items
                .iter()
                .all(|i| i.section.as_str() != "STANDARD IMPLANTS")
        );
        for (name, section) in [
            ("Energy Reservoir", "HEAD IMPLANTS"),
            ("Volt Resistance", "HEAD IMPLANTS"),
            ("Petty Theft", "TORSO IMPLANTS"),
            ("Savior Complex", "TORSO IMPLANTS"),
            ("Adrenal Converter", "LEG IMPLANTS"),
            ("Explosive and Melee Resistance", "LEG IMPLANTS"),
        ] {
            let item = data.items.iter().find(|i| i.name.as_str() == name).unwrap();
            assert_eq!(item.section.as_str(), section, "{name} section");
            assert!(!item.default, "{name} should be markable");
        }
        for item in data.items.iter().filter(|i| i.kind.as_str() == "implant") {
            assert!(!item.default, "{} should be markable", item.name);
        }
    }

    #[test]
    fn armory_sections_and_sorting_follow_game_order() {
        let data = data();
        let sections = |cat: Category| -> Vec<&'static str> {
            let mut out: Vec<&'static str> = Vec::new();
            for item in data.items.iter().filter(|i| category_of(i) == cat) {
                let interned = match item.section.as_str() {
                    "STANDARD WEAPONS" => "STANDARD WEAPONS",
                    "WEAPONS" => "WEAPONS",
                    "WEAPON CHIP MODS" => "WEAPON CHIP MODS",
                    "WEAPON OPTIC MODS" => "WEAPON OPTIC MODS",
                    "WEAPON MAGAZINE MODS" => "WEAPON MAGAZINE MODS",
                    "WEAPON MUZZLE MODS" => "WEAPON MUZZLE MODS",
                    "WEAPON FOREGRIP MODS" => "WEAPON FOREGRIP MODS",
                    "SPECIALIZED WEAPON MODS" => "SPECIALIZED WEAPON MODS",
                    "STANDARD CONSUMABLES" => "STANDARD CONSUMABLES",
                    "STANDARD EQUIPMENT" => "STANDARD EQUIPMENT",
                    "CONSUMABLES" => "CONSUMABLES",
                    "GRENADES" => "GRENADES",
                    "GADGETS" => "GADGETS",
                    "KEYS" => "KEYS",
                    "STANDARD IMPLANTS" => "STANDARD IMPLANTS",
                    "HEAD IMPLANTS" => "HEAD IMPLANTS",
                    "TORSO IMPLANTS" => "TORSO IMPLANTS",
                    "LEG IMPLANTS" => "LEG IMPLANTS",
                    "STANDARD CORES" => "STANDARD CORES",
                    "DESTROYER CORES" => "DESTROYER CORES",
                    "RECON CORES" => "RECON CORES",
                    "VANDAL CORES" => "VANDAL CORES",
                    "TRIAGE CORES" => "TRIAGE CORES",
                    "ASSASSIN CORES" => "ASSASSIN CORES",
                    "THIEF CORES" => "THIEF CORES",
                    "SENTINEL CORES" => "SENTINEL CORES",
                    "BISHOP CORES" => "BISHOP CORES",
                    "BACKPACKS" => "BACKPACKS",
                    "SHIELDS" => "SHIELDS",
                    other => panic!("unexpected section {other}"),
                };
                if out.last() != Some(&interned) {
                    out.push(interned);
                }
            }
            out
        };

        assert_eq!(
            sections(Category::Weapons),
            vec![
                "STANDARD WEAPONS",
                "WEAPONS",
                "WEAPON CHIP MODS",
                "WEAPON OPTIC MODS",
                "WEAPON MAGAZINE MODS",
                "WEAPON MUZZLE MODS",
                "WEAPON FOREGRIP MODS",
                "SPECIALIZED WEAPON MODS",
            ]
        );
        assert_eq!(
            sections(Category::Consumables),
            vec![
                "STANDARD CONSUMABLES",
                "STANDARD EQUIPMENT",
                "CONSUMABLES",
                "GRENADES",
                "GADGETS",
                "KEYS",
            ]
        );
        assert_eq!(
            sections(Category::Implants),
            vec!["HEAD IMPLANTS", "TORSO IMPLANTS", "LEG IMPLANTS"]
        );
        assert_eq!(
            sections(Category::Cores),
            vec![
                "STANDARD CORES",
                "DESTROYER CORES",
                "RECON CORES",
                "VANDAL CORES",
                "TRIAGE CORES",
                "ASSASSIN CORES",
                "THIEF CORES",
                "SENTINEL CORES",
                "BISHOP CORES",
            ]
        );

        let consumables: Vec<&str> = data
            .items
            .iter()
            .filter(|item| item.section.as_str() == "CONSUMABLES")
            .map(|item| item.name.as_str())
            .collect();
        assert_eq!(
            consumables,
            [
                "Panacea Kit",
                "Self-Revive",
                "Cardio Kick",
                "Energy Amp",
                "Advanced Patch Kit",
                "Advanced Shield Charge",
                "Advanced OS Debug",
                "Advanced Mechanic's Kit",
                "Signal Jammer",
                "Anti-Virus Pack",
            ]
        );

        let rank = |rarity: &str| match rarity {
            "Standard" => 0,
            "Enhanced" => 1,
            "Deluxe" => 2,
            "Superior" => 3,
            "Prestige" => 4,
            "Contraband" => 5,
            "Priority" => 6,
            other => panic!("unknown rarity {other}"),
        };
        let mut current_section = "";
        // (size group, rarity rank, name): big weapons come before compact
        // weapons in WEAPONS; every other section uses size group 0.
        let mut prev: Option<(usize, usize, String)> = None;
        for item in data.items.iter() {
            let section = item.section.as_str();
            if section != current_section {
                current_section = section;
                prev = None;
            }
            let fixed_order = matches!(
                section,
                "STANDARD WEAPONS" | "STANDARD CONSUMABLES" | "STANDARD EQUIPMENT" | "CONSUMABLES"
            );
            if fixed_order || section == "STANDARD CORES" {
                prev = None;
                continue;
            }
            let size_group = if section == "WEAPONS" && is_compact_weapon(&item.name) {
                1
            } else {
                0
            };
            let value = if item.kind.as_str() == "weapon" {
                rank(
                    item.schema_tiers
                        .first()
                        .map(|tier| tier.as_str())
                        .unwrap_or(item.rarity.as_str()),
                )
            } else {
                rank(item.rarity.as_str())
            };
            let name = fold(&item.name);
            if let Some((pg, p, pname)) = &prev {
                assert!(
                    *pg < size_group
                        || (*pg == size_group && (*p < value || (*p == value && *pname <= name))),
                    "{} out of common->rare order in {}",
                    item.name,
                    item.section
                );
            }
            prev = Some((size_group, value, name));
        }
    }

    #[test]
    fn compact_weapon_tiles_match_armory() {
        let data = data();
        let expected = [
            "CE Tactical Sidearm",
            "V11 Punch",
            "V22 Volt Thrower",
            "V17 Flamethrower",
            "Magnum MC",
            "Copperhead RF",
            "WSTR Combat Shotgun",
            "Bully SMG",
            "D54 Battle Pistol",
            "Maverick",
            "KKV-9SD",
            "BRRT SMG",
        ];
        let weapons: Vec<&Item> = data
            .items
            .iter()
            .filter(|i| i.kind.as_str() == "weapon")
            .collect();
        assert_eq!(weapons.len(), 32);
        assert_eq!(expected.len(), 12);
        for weapon in &weapons {
            assert_eq!(
                is_compact_weapon(&weapon.name),
                expected.contains(&weapon.name.as_str()),
                "{} has the wrong card width",
                weapon.name
            );
        }
    }

    #[test]
    fn weapon_mod_rarities_follow_armory_rules() {
        let data = data();
        let mods: Vec<&Item> = data
            .items
            .iter()
            .filter(|i| i.kind.as_str() == "mod")
            .collect();
        assert_eq!(mods.len(), 144);
        let mut triple = 0;
        let mut single = 0;
        let mut gold = 0;
        let mut darksight_or_scope = 0;
        for item in &mods {
            let tiers: Vec<&str> = item.schema_tiers.iter().map(|tier| tier.as_str()).collect();
            let roman = item
                .name
                .rsplit_once(' ')
                .and_then(|(_, suffix)| match suffix {
                    "I" => Some("Enhanced"),
                    "II" => Some("Deluxe"),
                    "III" => Some("Superior"),
                    _ => None,
                });
            if matches!(
                item.name.as_str(),
                "Darksight Holo"
                    | "Darksight Optic"
                    | "Darksight Scope"
                    | "Darksight Surveyor"
                    | "Darksight Lens"
            ) {
                // Darksight mods never roll Enhanced; other scopes can.
                assert_eq!(tiers, ["Deluxe", "Superior"], "{}", item.name);
                assert_eq!(item.rarity.as_str(), "Deluxe");
                darksight_or_scope += 1;
            } else if matches!(
                item.name.as_str(),
                "Duelist Lens" | "Shortwave Scout Optic" | "Thermal Optic"
            ) {
                assert_eq!(tiers, ["Superior"], "{}", item.name);
                assert_eq!(item.rarity.as_str(), "Superior");
                single += 1;
            } else if let Some(expected) = roman {
                assert_eq!(tiers, [expected], "{}", item.name);
                assert_eq!(item.rarity.as_str(), expected, "{}", item.name);
                single += 1;
            } else if item.rarity.as_str() == "Prestige" {
                assert_eq!(tiers, ["Prestige"], "{}", item.name);
                gold += 1;
            } else {
                assert_eq!(tiers, ["Enhanced", "Deluxe", "Superior"], "{}", item.name);
                assert_eq!(item.rarity.as_str(), "Enhanced", "{}", item.name);
                triple += 1;
            }
        }
        assert_eq!(triple, 85);
        assert_eq!(darksight_or_scope, 5);
        assert_eq!(single, 23);
        assert_eq!(gold, 31);
    }

    #[test]
    fn search_is_cross_category_and_accent_insensitive() {
        let data = data();
        // Same query hits items in different Armory tabs.
        let hits = filter_items(&data.items, "pinata");
        assert!(
            hits.iter()
                .any(|&i| data.items[i].name.as_str() == "Piñata")
        );
        let hits = filter_items(&data.items, "kinetic");
        assert!(
            hits.is_empty()
                || hits
                    .iter()
                    .all(|&i| matches_query(&data.items[i], "kinetic"))
        );
        let hits = filter_items(&data.items, "overrun");
        assert!(
            hits.iter()
                .any(|&i| data.items[i].name.as_str() == "Overrun AR")
        );
        let hits = filter_items(&data.items, "key perimeter");
        assert!(!hits.is_empty());
        assert!(
            hits.iter()
                .all(|&i| category_of(&data.items[i]) == Category::Consumables)
        );
        let hits = filter_items(&data.items, "enhanced head");
        assert!(
            hits.iter()
                .any(|&i| data.items[i].section.as_str() == "HEAD IMPLANTS")
        );
        // Multi-word search spans categories.
        let hits = filter_items(&data.items, "breathing");
        let breathing: Vec<_> = hits.iter().map(|&i| data.items[i].name.as_str()).collect();
        assert!(breathing.contains(&"Breathing Space"));
        assert!(filter_items(&data.items, "   ").is_empty());
    }

    #[test]
    fn stats_ignore_default_items_for_tracking() {
        let data = data();
        let mut unlocked = BTreeSet::new();
        let overrun = data
            .items
            .iter()
            .find(|i| i.name.as_str() == "Overrun AR")
            .unwrap();
        let ares = data
            .items
            .iter()
            .find(|i| i.name.as_str() == "ARES RG")
            .unwrap();
        unlocked.insert(overrun.id.as_str().to_owned());
        unlocked.insert(ares.id.as_str().to_owned());
        let stats = stats_for(
            data.items
                .iter()
                .filter(|i| category_of(i) == Category::Weapons),
            &unlocked,
        );
        assert_eq!(stats.unlocked, 1);
        assert_eq!(stats.trackable, 402);
        assert_eq!(stats.defaults, 10);
        assert_eq!(stats.total, 237);
    }

    #[test]
    fn multi_tier_unlocks_are_tracked_per_tier() {
        let data = data();
        let item = data
            .items
            .iter()
            .find(|i| i.name.as_str() == "Accu-Sight Lens")
            .unwrap();
        assert_eq!(item.schema_tiers.len(), 3);
        let mut unlocked = BTreeSet::new();

        // First tier: only that tier is unlocked and counted.
        toggle_unlock(&mut unlocked, item, Some("Enhanced"));
        assert!(tier_unlocked(item, "Enhanced", &unlocked));
        assert!(!tier_unlocked(item, "Deluxe", &unlocked));
        assert!(any_tier_unlocked(item, &unlocked));
        let stats = stats_for(std::iter::once(item), &unlocked);
        assert_eq!((stats.trackable, stats.unlocked), (3, 1));

        toggle_unlock(&mut unlocked, item, Some("Deluxe"));
        assert_eq!(stats_for(std::iter::once(item), &unlocked).unlocked, 2);

        // Legacy plain item id means every tier is unlocked; toggling one tier
        // off keeps the others unlocked.
        let mut legacy = BTreeSet::new();
        legacy.insert(item.id.as_str().to_owned());
        for tier in &item.schema_tiers {
            assert!(tier_unlocked(item, tier.as_str(), &legacy));
        }
        assert_eq!(stats_for(std::iter::once(item), &legacy).unlocked, 3);
        toggle_unlock(&mut legacy, item, Some("Deluxe"));
        assert!(tier_unlocked(item, "Enhanced", &legacy));
        assert!(!tier_unlocked(item, "Deluxe", &legacy));
        assert!(tier_unlocked(item, "Superior", &legacy));
        assert!(!legacy.contains(item.id.as_str()));
    }

    #[test]
    fn state_roundtrip() {
        let dir =
            std::env::temp_dir().join(format!("marathon-tracker-test-{}", std::process::id()));
        let path = dir.join("state.json");
        let _ = fs::remove_file(&path);
        let mut state = TrackerState::default();
        state.unlocked.insert("weapon-ares-rg".to_string());
        state.tracked.push("weapon-ares-rg".to_string());
        state
            .tracked
            .push("implant-leg-explosive-and-melee-resistance".to_string());
        save_state(&path, &state).unwrap();
        let loaded = load_state(&path);
        assert_eq!(loaded.unlocked, state.unlocked);
        assert_eq!(loaded.tracked, state.tracked);
        // Old state files without the tracked field still load.
        fs::write(&path, br#"{"unlocked":["weapon-ares-rg"]}"#).unwrap();
        let legacy = load_state(&path);
        assert_eq!(legacy.unlocked.len(), 1);
        assert!(legacy.tracked.is_empty());
        // Corrupt state never crashes startup.
        fs::write(&path, b"not json").unwrap();
        let corrupt = load_state(&path);
        assert!(corrupt.unlocked.is_empty());
        assert!(corrupt.tracked.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn tracked_for_search_keeps_insertion_order() {
        let mut tracked = Vec::new();
        assert!(toggle_tracked(&mut tracked, "weapon-ares-rg"));
        assert!(toggle_tracked(&mut tracked, "key-outpost-command-facility"));
        assert!(toggle_tracked(&mut tracked, "implant-head-blindside"));
        assert_eq!(
            tracked,
            vec![
                "weapon-ares-rg",
                "key-outpost-command-facility",
                "implant-head-blindside"
            ]
        );
        // Toggling an existing item removes it and keeps the rest in order.
        assert!(!toggle_tracked(
            &mut tracked,
            "key-outpost-command-facility"
        ));
        assert_eq!(tracked, vec!["weapon-ares-rg", "implant-head-blindside"]);
    }

    #[test]
    fn tier_prices_match_armory_economy() {
        let data = data();
        let price = |name: &str, tier: &str| {
            let item = data.items.iter().find(|i| i.name.as_str() == name).unwrap();
            tier_price(item, tier)
        };
        let s = |qty: u32, icon: &'static str| Some(Price::Salvage { qty, icon });
        assert_eq!(price("Accu-Sight Lens", "Enhanced"), s(1, "deimosite-rods"));
        assert_eq!(price("Accu-Sight Lens", "Deluxe"), s(1, "cetinite-rods"));
        assert_eq!(price("Accu-Sight Lens", "Superior"), s(1, "biolens-seed"));
        assert_eq!(price("Pistol Scope", "Prestige"), s(1, "alien-alloy"));
        assert_eq!(price("Alarmist", "Enhanced"), s(1, "deimosite-rods"));
        assert_eq!(price("Afterburner", "Deluxe"), s(1, "cetinite-rods"));
        assert_eq!(
            price("Alternating Current", "Superior"),
            s(1, "biolens-seed")
        );
        assert_eq!(price("Piñata", "Standard"), s(2, "unstable-gel"));
        assert_eq!(price("Piñata", "Enhanced"), s(1, "fractal-circuit"));
        assert_eq!(price("Piñata", "Deluxe"), s(1, "paradox-circuit"));
        assert_eq!(price("Piñata", "Superior"), s(1, "predictive-framework"));
        assert_eq!(price("Piñata", "Prestige"), s(1, "hazard-capsule"));
        assert_eq!(price("Bedside Manner", "Enhanced"), s(1, "fractal-circuit"));
        assert_eq!(price("Back in Action", "Enhanced"), s(1, "drone-resin"));
        assert_eq!(price("Back in Action", "Deluxe"), s(1, "biomata-resin"));
        assert_eq!(
            price("Adrenal Converter", "Enhanced"),
            s(1, "dermachem-pack")
        );
        assert_eq!(price("Adrenal Converter", "Deluxe"), s(1, "neurochem-pack"));
        assert_eq!(price("Guerrilla", "Enhanced"), s(1, "altered-wire"));
        assert_eq!(price("Guerrilla", "Deluxe"), s(1, "anomalous-wire"));
        assert_eq!(price("Guerrilla", "Superior"), s(1, "reflex-coil"));
        assert_eq!(price("Shadow Strike", "Prestige"), s(1, "synapse-cube"));
        assert_eq!(
            price("16XS Ammo Pack", "Deluxe"),
            Some(Price::Credits(2800))
        );
        assert_eq!(
            price("24XS Ammo Pack", "Superior"),
            Some(Price::Credits(8200))
        );
        assert_eq!(
            price("8XS Ammo Pack", "Enhanced"),
            Some(Price::Credits(500))
        );
        assert_eq!(
            price("Reinforced Shields V1", "Enhanced"),
            Some(Price::Credits(1200))
        );
        assert_eq!(price("Protector V2", "Deluxe"), Some(Price::Credits(4000)));
        assert_eq!(price("Protector V3", "Superior"), None);
        assert_eq!(price("Panacea Kit", "Superior"), Some(Price::Credits(500)));
        assert_eq!(price("Self-Revive", "Superior"), s(1, "ballistic-turbine"));
        assert_eq!(price("Cardio Kick", "Deluxe"), s(1, "tarax-seed"));
        assert_eq!(price("Energy Amp", "Deluxe"), s(1, "tarax-seed"));
        assert_eq!(price("Signal Jammer", "Enhanced"), s(1, "sparkleaf"));
        assert_eq!(
            price("Advanced Ammo Crate", "Deluxe"),
            s(1, "volatile-compounds")
        );
        assert_eq!(
            price("Enhanced Ammo Crate", "Enhanced"),
            s(1, "dynamic-compounds")
        );
        assert_eq!(price("Frag Grenade", "Enhanced"), s(2, "dynamic-compounds"));
        assert_eq!(price("Chem Grenade", "Deluxe"), s(2, "volatile-compounds"));
        assert_eq!(
            price("Dormitories", "Deluxe"),
            s(5, "uesc-obedience-matrix")
        );
        assert_eq!(price("Data Wall Upper Level", "Superior"), s(4, "shell-id"));
        assert_eq!(price("AI Uplink Servers", "Prestige"), s(10, "shell-id"));
        assert_eq!(format_credits(500), "500");
        assert_eq!(format_credits(1200), "1.2k");
        assert_eq!(format_credits(4000), "4k");
        assert_eq!(format_credits(8200), "8.2k");
        assert_eq!(salvage_name("dynamic-compounds"), "Dynamic Compounds");
        assert_eq!(
            salvage_name("uesc-obedience-matrix"),
            "UESC Obedience Matrix"
        );
        assert_eq!(salvage_name("shell-id"), "Shell ID");
        assert_eq!(salvage_name("unstable-gel"), "Unstable Gel");
        assert_eq!(salvage_name("fractal-circuit"), "Fractal Circuit");
    }

    #[test]
    fn spawn_data_is_valid_and_uses_known_items() {
        let data = data();
        let spawns = parse_spawns();
        for (id, locations) in &spawns.spawns {
            assert!(
                data.items.iter().any(|item| item.id.as_str() == id),
                "spawn data references unknown item id {id}"
            );
            assert!(!locations.is_empty(), "empty spawn list for {id}");
            for location in locations {
                assert!(!location.map.trim().is_empty(), "empty map for {id}");
                if let Some(event) = &location.event {
                    assert!(!event.trim().is_empty(), "blank event for {id}");
                }
            }
        }
        let loc = |id: &str| -> Vec<(&str, Option<&str>, Option<&str>, Option<&str>)> {
            spawns
                .spawns
                .get(id)
                .unwrap_or_else(|| panic!("missing spawns for {id}"))
                .iter()
                .map(|spawn| {
                    (
                        spawn.map.as_str(),
                        spawn.event.as_deref(),
                        spawn.tier.as_deref(),
                        spawn.note.as_deref(),
                    )
                })
                .collect()
        };
        // Weapons and mods: Enhanced anywhere, Deluxe at Pinwheel, Superior strongboxes only.
        assert_eq!(
            loc("weapon-ares-rg"),
            [(
                "Any Map",
                None,
                Some("Enhanced"),
                Some("Various containers; higher chance at weapon lockers and tool cabinets.")
            )]
        );
        assert_eq!(
            loc("weapon-br33-volley-rifle"),
            [(
                "Outpost",
                Some("Pinwheel"),
                Some("Deluxe"),
                Some("Red Room strongboxes and high-end strongboxes at Pinwheel.")
            )]
        );
        assert_eq!(
            loc("weapon-impact-h-ar"),
            [(
                "Outpost",
                Some("Pinwheel"),
                Some("Superior"),
                Some("Strongboxes only (Red Room / high-end strongboxes at Pinwheel).")
            )]
        );
        assert_eq!(loc("mod-lmg-optic-mods-accu-sight-lens")[0].0, "Any Map");
        assert_eq!(loc("mod-lmg-optic-mods-accu-sight-lens").len(), 3);
        // Backpacks and consumables: Enhanced containers, Deluxe/Superior Tick Queen room.
        assert_eq!(
            loc("consumable-panacea-kit"),
            [(
                "Perimeter",
                Some("Tick Queen"),
                Some("Superior"),
                Some("Tick Queen room only.")
            )]
        );
        // Implants and cores: Enhanced containers, Deluxe/Superior Night Dire March challenge.
        let pinata = loc("implant-head-pinata");
        assert_eq!(pinata.len(), 3);
        assert_eq!(pinata[0].0, "Any Map");
        assert_eq!(
            (pinata[1].0, pinata[1].1, pinata[1].2),
            (
                "Night Dire March",
                Some("Upper Complex Challenge"),
                Some("Deluxe")
            )
        );
        assert_eq!(
            (pinata[2].0, pinata[2].1, pinata[2].2),
            (
                "Night Dire March",
                Some("Upper Complex Challenge"),
                Some("Superior")
            )
        );
        // Deluxe shield almost guaranteed at the challenge-end strongbox.
        assert_eq!(loc("shield-protector-v2").len(), 1);
        assert_eq!(loc("shield-protector-v2")[0].2, Some("Deluxe"));
        assert!(
            loc("shield-protector-v2")[0]
                .3
                .unwrap()
                .contains("Almost guaranteed")
        );
    }
    #[derive(Deserialize)]
    #[allow(dead_code)]
    struct LegacyItem {
        id: String,
        name: String,
        category: String,
        section: String,
        kind: String,
        #[serde(default)]
        slot: String,
        rarity: String,
        #[serde(default)]
        schema_tiers: Vec<String>,
        #[serde(default)]
        schema_slugs: Vec<String>,
        #[serde(default)]
        schema_indexed: bool,
        #[serde(default)]
        default: bool,
        image: String,
        #[serde(default)]
        description: String,
        #[serde(default)]
        type_text: String,
        #[serde(default)]
        price: Option<f64>,
    }

    #[derive(Deserialize)]
    #[allow(dead_code)]
    struct LegacyData {
        items: Vec<LegacyItem>,
    }

    /// Memory evidence for the ijson + SmallVec pass (mirrors the old
    /// serde_json typed representation). Ignored by default because it reads
    /// the process-wide counting allocator, so run it single-threaded:
    /// `cargo test memory_report -- --ignored --test-threads=1 --nocapture`
    #[test]
    #[ignore = "allocator measurement; run single-threaded with --ignored --nocapture"]
    fn memory_report() {
        assert_eq!(std::mem::size_of::<IString>(), 8);
        assert_eq!(std::mem::size_of::<IValue>(), 8);
        assert_eq!(std::mem::size_of::<SmallVec<[IString; 4]>>(), 40);

        let before = alloc_counter::snapshot();
        let legacy: LegacyData = serde_json::from_str(DATA_JSON).expect("legacy parse");
        let legacy_snap = alloc_counter::snapshot();
        let legacy_live = legacy_snap.live.saturating_sub(before.live);
        let legacy_blocks = legacy_snap.blocks.saturating_sub(before.blocks);
        let legacy_allocs = legacy_snap.allocs.saturating_sub(before.allocs);
        drop(legacy);

        let after_legacy = alloc_counter::snapshot();
        let catalog = load_data(DATA_JSON);
        let new_snap = alloc_counter::snapshot();
        let new_live = new_snap.live.saturating_sub(after_legacy.live);
        let new_blocks = new_snap.blocks.saturating_sub(after_legacy.blocks);
        let new_allocs = new_snap.allocs.saturating_sub(after_legacy.allocs);

        println!(
            "legacy serde_json typed: {legacy_live:>7} B live, {legacy_blocks:>5} live blocks, {legacy_allocs:>5} allocs"
        );
        println!(
            "ijson + SmallVec + CompactString: {new_live:>7} B live, {new_blocks:>5} live blocks, {new_allocs:>5} allocs ({} items, {} B/item)",
            catalog.items.len(),
            new_live / catalog.items.len().max(1)
        );
        println!(
            "reduction: {:.1}% live bytes, {:.1}% live blocks, {:.1}% cumulative allocations",
            100.0 * (1.0 - new_live as f64 / legacy_live as f64),
            100.0 * (1.0 - new_blocks as f64 / legacy_blocks as f64),
            100.0 * (1.0 - new_allocs as f64 / legacy_allocs as f64)
        );
        assert!(
            new_live * 100 < legacy_live * 70,
            "resident catalog should shrink by at least 30%"
        );
        assert!(
            new_blocks * 3 < legacy_blocks,
            "live allocation blocks should drop by at least two thirds"
        );
    }
}
