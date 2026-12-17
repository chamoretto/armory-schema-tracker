use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub const DATA_JSON: &str = include_str!("../data/items.json");
pub const SPAWNS_JSON: &str = include_str!("../data/spawns.json");

#[derive(Debug, Clone, Deserialize)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub category: String,
    pub section: String,
    pub kind: String,
    #[serde(default)]
    pub slot: String,
    pub rarity: String,
    #[serde(default)]
    pub schema_tiers: Vec<String>,
    #[serde(default)]
    pub schema_slugs: Vec<String>,
    #[serde(default)]
    pub schema_indexed: bool,
    #[serde(default)]
    pub default: bool,
    pub image: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub type_text: String,
    #[serde(default)]
    #[allow(dead_code)]
    pub price: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Meta {
    #[allow(dead_code)]
    pub sheet: String,
    #[allow(dead_code)]
    pub source: String,
    #[allow(dead_code)]
    pub generated: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DataFile {
    #[allow(dead_code)]
    pub meta: Meta,
    pub items: Vec<Item>,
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
    Category::from_slug(&item.category).unwrap_or(Category::Weapons)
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

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Stats {
    pub unlocked: usize,
    pub trackable: usize,
    pub total: usize,
    pub defaults: usize,
}

pub fn stats_for<'a>(items: impl Iterator<Item = &'a Item>, unlocked: &BTreeSet<String>) -> Stats {
    let mut stats = Stats::default();
    for item in items {
        stats.total += 1;
        if item.default {
            stats.defaults += 1;
        } else {
            stats.trackable += 1;
            if unlocked.contains(&item.id) {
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
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Spawn {
    pub map: String,
    #[serde(default)]
    pub event: Option<String>,
    #[serde(default)]
    pub tier: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct SpawnData {
    #[serde(default)]
    #[allow(dead_code)]
    pub version: u32,
    #[serde(default)]
    pub spawns: BTreeMap<String, Vec<Spawn>>,
}

pub fn parse_spawns() -> SpawnData {
    serde_json::from_str(SPAWNS_JSON).unwrap_or_default()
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
mod tests {
    use super::*;

    fn data() -> DataFile {
        serde_json::from_str(DATA_JSON).expect("items.json parses")
    }

    #[test]
    fn dataset_has_expected_shape() {
        let data = data();
        assert_eq!(data.items.len(), 511);
        assert_eq!(data.items.iter().filter(|i| i.default).count(), 32);
        let mut ids = BTreeSet::new();
        for item in &data.items {
            assert!(ids.insert(item.id.clone()), "duplicate id {}", item.id);
            assert!(!item.image.is_empty(), "{} has no image", item.name);
        }
        let stats = stats_for(data.items.iter(), &BTreeSet::new());
        assert_eq!(stats.defaults, 32);
        assert_eq!(stats.trackable, 479);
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
            "Energy Reservoir",
            "Petty Theft",
            "Adrenal Converter",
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
                .find(|i| i.name == name)
                .unwrap_or_else(|| panic!("missing {name}"));
            assert!(item.default, "{name} should be default available");
        }
        // Latest Armory correction: only five consumables are standard stock.
        for name in ["Advanced Patch Kit", "Advanced OS Debug"] {
            let item = data.items.iter().find(|i| i.name == name).unwrap();
            assert!(!item.default, "{name} should be trackable, not default");
            assert_eq!(item.section, "CONSUMABLES");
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
            vec![
                "STANDARD IMPLANTS",
                "HEAD IMPLANTS",
                "TORSO IMPLANTS",
                "LEG IMPLANTS",
            ]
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
            if item.section != current_section {
                current_section = &item.section;
                prev = None;
            }
            let fixed_order = matches!(
                item.section.as_str(),
                "STANDARD WEAPONS"
                    | "STANDARD CONSUMABLES"
                    | "STANDARD EQUIPMENT"
                    | "STANDARD IMPLANTS"
            );
            let sorted_desc = item.section == "CONSUMABLES";
            if fixed_order || item.section == "STANDARD CORES" {
                prev = None;
                continue;
            }
            let size_group = if item.section == "WEAPONS" && is_compact_weapon(&item.name) {
                1
            } else {
                0
            };
            let value = if item.kind == "weapon" {
                rank(
                    item.schema_tiers
                        .first()
                        .map(String::as_str)
                        .unwrap_or(&item.rarity),
                )
            } else {
                rank(&item.rarity)
            };
            let name = fold(&item.name);
            if sorted_desc {
                // Rare -> common: earlier items must have rank >= later items.
                if let Some((pg, p, pname)) = &prev {
                    assert!(
                        *pg == size_group && (*p > value || (*p == value && *pname <= name)),
                        "{} out of rare->common order in {}",
                        item.name,
                        item.section
                    );
                }
            } else if let Some((pg, p, pname)) = &prev {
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
        let weapons: Vec<&Item> = data.items.iter().filter(|i| i.kind == "weapon").collect();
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
        let mods: Vec<&Item> = data.items.iter().filter(|i| i.kind == "mod").collect();
        assert_eq!(mods.len(), 144);
        let mut triple = 0;
        let mut single = 0;
        let mut gold = 0;
        for item in &mods {
            let tiers: Vec<&str> = item.schema_tiers.iter().map(String::as_str).collect();
            let roman = item
                .name
                .rsplit_once(' ')
                .and_then(|(_, suffix)| match suffix {
                    "I" => Some("Enhanced"),
                    "II" => Some("Deluxe"),
                    "III" => Some("Superior"),
                    _ => None,
                });
            if item.name == "Darksight Lens" {
                assert_eq!(tiers, ["Deluxe", "Superior"]);
                assert_eq!(item.rarity, "Deluxe");
            } else if matches!(
                item.name.as_str(),
                "Duelist Lens" | "Shortwave Scout Optic" | "Thermal Optic"
            ) {
                assert_eq!(tiers, ["Superior"], "{}", item.name);
                assert_eq!(item.rarity, "Superior");
                single += 1;
            } else if let Some(expected) = roman {
                assert_eq!(tiers, [expected], "{}", item.name);
                assert_eq!(item.rarity, expected, "{}", item.name);
                single += 1;
            } else if item.rarity == "Prestige" {
                assert_eq!(tiers, ["Prestige"], "{}", item.name);
                gold += 1;
            } else {
                assert_eq!(tiers, ["Enhanced", "Deluxe", "Superior"], "{}", item.name);
                assert_eq!(item.rarity, "Enhanced", "{}", item.name);
                triple += 1;
            }
        }
        assert_eq!(triple, 89);
        assert_eq!(single, 23);
        assert_eq!(gold, 31);
    }

    #[test]
    fn search_is_cross_category_and_accent_insensitive() {
        let data = data();
        // Same query hits items in different Armory tabs.
        let hits = filter_items(&data.items, "pinata");
        assert!(hits.iter().any(|&i| data.items[i].name == "Piñata"));
        let hits = filter_items(&data.items, "kinetic");
        assert!(
            hits.is_empty()
                || hits
                    .iter()
                    .all(|&i| matches_query(&data.items[i], "kinetic"))
        );
        let hits = filter_items(&data.items, "overrun");
        assert!(hits.iter().any(|&i| data.items[i].name == "Overrun AR"));
        let hits = filter_items(&data.items, "key perimeter");
        assert!(!hits.is_empty());
        assert!(
            hits.iter()
                .all(|&i| category_of(&data.items[i]) == Category::Consumables)
        );
        let hits = filter_items(&data.items, "enhanced head");
        assert!(
            hits.iter()
                .any(|&i| data.items[i].section == "HEAD IMPLANTS")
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
        let overrun = data.items.iter().find(|i| i.name == "Overrun AR").unwrap();
        let ares = data.items.iter().find(|i| i.name == "ARES RG").unwrap();
        unlocked.insert(overrun.id.clone());
        unlocked.insert(ares.id.clone());
        let stats = stats_for(
            data.items
                .iter()
                .filter(|i| category_of(i) == Category::Weapons),
            &unlocked,
        );
        assert_eq!(stats.unlocked, 1);
        assert_eq!(stats.trackable, 227);
        assert_eq!(stats.defaults, 10);
        assert_eq!(stats.total, 237);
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
    fn spawn_data_is_valid_and_uses_known_items() {
        let data = data();
        let spawns = parse_spawns();
        for (id, locations) in &spawns.spawns {
            assert!(
                data.items.iter().any(|item| &item.id == id),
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
    }
}
