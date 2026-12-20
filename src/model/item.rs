use compact_str::CompactString;
use ijson::{IObject, IString, IValue};

use super::StringList;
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

pub fn matches_haystack(haystack: &str, query: &str) -> bool {
    let haystack = fold(haystack);
    fold(query).split_whitespace().all(|token| haystack.contains(token))
}

pub fn matches_query(item: &Item, query: &str) -> bool {
    matches_haystack(&item_haystack(item), query)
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
