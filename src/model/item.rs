use compact_str::CompactString;
use ijson::{IObject, IString, IValue};
use smallvec::SmallVec;

use super::StringList;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UniqueMod {
    pub slot: IString,
    pub name: CompactString,
    pub rarity: IString,
    pub description: CompactString,
    pub trait_name: CompactString,
    pub trait_description: CompactString,
    pub image: IString,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UniqueStatDiff {
    pub name: IString,
    pub base: CompactString,
    pub value: CompactString,
    pub diff: CompactString,
    pub up: bool,
}

pub type UniqueModList = SmallVec<[UniqueMod; 5]>;
pub type UniqueStatDiffList = SmallVec<[UniqueStatDiff; 6]>;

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
    pub description_arrows: StringList,
    pub trait_name: CompactString,
    pub trait_description: CompactString,
    pub schema_tiers: StringList,
    pub schema_indexed: bool,
    pub default: bool,
    pub unique_weapon: bool,
    pub base_weapon: CompactString,
    pub installed_mods: UniqueModList,
    pub stat_diff: UniqueStatDiffList,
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

pub(super) fn optional_string(object: &IObject, key: &str) -> Option<IString> {
    object.get(key).and_then(|value| value.as_string()).cloned()
}

fn field_bool(object: &IObject, key: &str) -> bool {
    object.get(key).and_then(|value| value.to_bool()).unwrap_or(false)
}

fn field_strings(object: &IObject, key: &str) -> StringList {
    let mut out = StringList::new();
    if let Some(values) = object.get(key).and_then(|value| value.as_array()) {
        out.extend(values.iter().filter_map(|value| value.as_string().cloned()));
    }
    out
}

fn field_unique_mods(object: &IObject, key: &str) -> UniqueModList {
    let mut out = UniqueModList::new();
    if let Some(values) = object.get(key).and_then(|value| value.as_array()) {
        for value in values.iter() {
            let Some(mod_object) = value.as_object() else {
                continue;
            };
            out.push(UniqueMod {
                slot: field_string(mod_object, "slot"),
                name: field_compact(mod_object, "name"),
                rarity: field_string(mod_object, "rarity"),
                description: field_compact(mod_object, "description"),
                trait_name: field_compact(mod_object, "trait_name"),
                trait_description: field_compact(mod_object, "trait_description"),
                image: field_string(mod_object, "image"),
            });
        }
    }
    out
}

fn field_stat_diff(object: &IObject, key: &str) -> UniqueStatDiffList {
    let mut out = UniqueStatDiffList::new();
    if let Some(values) = object.get(key).and_then(|value| value.as_array()) {
        for value in values.iter() {
            let Some(stat_object) = value.as_object() else {
                continue;
            };
            out.push(UniqueStatDiff {
                name: field_string(stat_object, "name"),
                base: field_compact(stat_object, "base"),
                value: field_compact(stat_object, "value"),
                diff: field_compact(stat_object, "diff"),
                up: field_bool(stat_object, "up"),
            });
        }
    }
    out
}

/// Parses the embedded catalogue through an `ijson::IValue` DOM. The DOM is
/// dropped right away; the compact `Item` values keep the interned strings.
pub fn load_data(json: &str) -> Result<DataFile, String> {
    let root: IValue = serde_json::from_str(json).map_err(|error| format!("item data is not valid JSON: {error}"))?;
    let root = root
        .as_object()
        .ok_or_else(|| "item data root is not an object".to_string())?;
    let values = root
        .get("items")
        .and_then(|value| value.as_array())
        .ok_or_else(|| "item data has no items array".to_string())?;
    let mut items = Vec::with_capacity(values.len());
    for (index, value) in values.iter().enumerate() {
        let object = value
            .as_object()
            .ok_or_else(|| format!("item entry {index} is not an object"))?;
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
            description_arrows: field_strings(object, "description_arrows"),
            trait_name: field_compact(object, "trait_name"),
            trait_description: field_compact(object, "trait_description"),
            schema_tiers: field_strings(object, "schema_tiers"),
            schema_indexed: field_bool(object, "schema_indexed"),
            default: field_bool(object, "default"),
            unique_weapon: field_bool(object, "unique_weapon"),
            base_weapon: field_compact(object, "base_weapon"),
            installed_mods: field_unique_mods(object, "installed_mods"),
            stat_diff: field_stat_diff(object, "stat_diff"),
        });
    }
    Ok(DataFile { items })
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
            Category::Weapons => include_bytes!("../../assets/icons/weapons.svg"),
            Category::ShieldsBackpacks => {
                include_bytes!("../../assets/icons/shields_backpacks.svg")
            },
            Category::Consumables => include_bytes!("../../assets/icons/consumables.svg"),
            Category::Implants => include_bytes!("../../assets/icons/implants.svg"),
            Category::Cores => include_bytes!("../../assets/icons/cores.svg"),
            Category::Salvage => include_bytes!("../../assets/icons/salvage.svg"),
            Category::Carri => include_bytes!("../../assets/icons/carri.svg"),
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
pub fn is_compact_item(item: &Item) -> bool {
    is_compact_weapon(item.name.as_str()) || (item.unique_weapon && is_compact_weapon(item.base_weapon.as_str()))
}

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

/// Case- and accent-insensitive search text for Latin and Cyrillic.
pub fn fold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        for lower in ch.to_lowercase() {
            let mapped = match lower {
                'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' => 'a',
                'é' | 'è' | 'ê' | 'ë' => 'e',
                'í' | 'ì' | 'î' | 'ï' => 'i',
                'ó' | 'ò' | 'ô' | 'ö' | 'õ' => 'o',
                'ú' | 'ù' | 'û' | 'ü' => 'u',
                'ñ' => 'n',
                'ç' => 'c',
                'ё' => 'е',
                _ => lower,
            };
            out.push(mapped);
        }
    }
    out
}

pub fn matches_haystack(haystack: &str, query: &str) -> bool {
    let haystack = fold(haystack);
    let query = fold(query);
    let mut tokens = query.split_whitespace().peekable();
    if tokens.peek().is_none() {
        return false;
    }
    tokens.all(|token| haystack.contains(token))
}

pub fn filter_haystacks(haystacks: &[String], query: &str) -> Vec<usize> {
    if query.trim().is_empty() {
        return Vec::new();
    }
    haystacks
        .iter()
        .enumerate()
        .filter(|(_, haystack)| matches_haystack(haystack, query))
        .map(|(index, _)| index)
        .collect()
}
