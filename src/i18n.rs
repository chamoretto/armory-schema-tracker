use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::LazyLock;

use fluent_bundle::types::FluentValue;
use fluent_templates::{LanguageIdentifier, Loader, static_loader};
use serde::{Deserialize, Serialize};

use crate::model::{Category, Item, UniqueMod, salvage_name};

static_loader! {
    pub static LOCALES = {
        locales: "./locales",
        fallback_language: "en",
        customise: |bundle| bundle.set_use_isolating(false),
    };
}

static LANG_EN: LazyLock<LanguageIdentifier> = LazyLock::new(|| "en".parse().expect("valid en locale"));
static LANG_RU: LazyLock<LanguageIdentifier> = LazyLock::new(|| "ru".parse().expect("valid ru locale"));

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Locale {
    #[default]
    En,
    Ru,
}

impl<'de> Deserialize<'de> for Locale {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = serde_json::Value::deserialize(deserializer)?;
        Ok(match value.as_str() {
            Some("ru") => Locale::Ru,
            _ => Locale::En,
        })
    }
}

impl Locale {
    pub const ALL: [Locale; 2] = [Locale::En, Locale::Ru];

    pub fn code(self) -> &'static str {
        match self {
            Locale::En => "en",
            Locale::Ru => "ru",
        }
    }

    pub fn langid(self) -> &'static LanguageIdentifier {
        match self {
            Locale::En => &LANG_EN,
            Locale::Ru => &LANG_RU,
        }
    }

    pub fn try_t(self, key: &str) -> Option<String> {
        LOCALES.try_lookup(self.langid(), key)
    }

    pub fn t(self, key: &str) -> String {
        self.try_t(key).unwrap_or_else(|| key.to_owned())
    }

    pub fn t_args(self, key: &str, args: Vec<(&'static str, FluentValue<'static>)>) -> String {
        let args: HashMap<Cow<'static, str>, FluentValue<'static>> = args
            .into_iter()
            .map(|(name, value)| (Cow::Borrowed(name), value))
            .collect();
        LOCALES
            .try_lookup_with_args(self.langid(), key, &args)
            .unwrap_or_else(|| key.to_owned())
    }

    fn data_label(self, key: String, fallback: &str) -> String {
        match self {
            Locale::En => fallback.to_owned(),
            Locale::Ru => self.try_t(&key).unwrap_or_else(|| fallback.to_owned()),
        }
    }

    pub fn category(self, category: Category) -> String {
        self.data_label(format!("category-{}", category.slug()), category.label())
    }

    pub fn section(self, section: &str) -> String {
        self.data_label(format!("section-{}", slugify(section)), section)
    }

    pub fn rarity(self, rarity: &str) -> String {
        self.data_label(format!("rarity-{}", slugify(rarity)), rarity)
    }

    pub fn kind(self, kind: &str) -> String {
        self.data_label(format!("kind-{}", slugify(kind)), kind)
    }

    pub fn item_type(self, item: &Item) -> String {
        if item.type_text.trim().is_empty() {
            return String::new();
        }
        self.data_label(format!("type-{}", slugify(item.type_text.as_str())), item.type_text.as_str())
    }

    pub fn stat(self, stat: &str) -> String {
        if stat.is_empty() {
            return String::new();
        }
        self.data_label(format!("stat-{}", slugify(stat)), stat)
    }

    pub fn slot(self, slot: &str) -> String {
        if slot.is_empty() {
            return String::new();
        }
        self.data_label(format!("slot-{}", slugify(slot)), slot)
    }

    pub fn item_name(self, item: &Item) -> String {
        match self {
            Locale::En => item.name.to_string(),
            Locale::Ru => self
                .try_t(&format!("item-{}-name", item.id))
                .unwrap_or_else(|| item.name.to_string()),
        }
    }

    pub fn item_description(self, item: &Item) -> String {
        match self {
            Locale::En => item.description.to_string(),
            Locale::Ru => self
                .try_t(&format!("item-{}-desc", item.id))
                .unwrap_or_else(|| item.description.to_string()),
        }
    }

    pub fn item_trait_name(self, item: &Item) -> String {
        if item.trait_name.is_empty() {
            return String::new();
        }
        match self {
            Locale::En => item.trait_name.to_string(),
            Locale::Ru => self
                .try_t(&format!("item-{}-trait-name", item.id))
                .unwrap_or_else(|| item.trait_name.to_string()),
        }
    }

    pub fn item_trait_description(self, item: &Item) -> String {
        if item.trait_description.is_empty() {
            return String::new();
        }
        match self {
            Locale::En => item.trait_description.to_string(),
            Locale::Ru => self
                .try_t(&format!("item-{}-trait-desc", item.id))
                .unwrap_or_else(|| item.trait_description.to_string()),
        }
    }

    pub fn unique_mod_name(self, item_id: &str, index: usize, installed: &UniqueMod) -> String {
        self.data_label(format!("item-{item_id}-mod-{index}-name"), installed.name.as_str())
    }

    pub fn unique_mod_description(self, item_id: &str, index: usize, installed: &UniqueMod) -> String {
        self.data_label(format!("item-{item_id}-mod-{index}-desc"), installed.description.as_str())
    }

    pub fn unique_mod_trait_name(self, item_id: &str, index: usize, installed: &UniqueMod) -> String {
        self.data_label(format!("item-{item_id}-mod-{index}-trait-name"), installed.trait_name.as_str())
    }

    pub fn unique_mod_trait_description(self, item_id: &str, index: usize, installed: &UniqueMod) -> String {
        self.data_label(format!("item-{item_id}-mod-{index}-trait-desc"), installed.trait_description.as_str())
    }

    pub fn salvage(self, icon: &str) -> String {
        self.data_label(format!("salvage-{icon}"), salvage_name(icon))
    }

    pub fn spawn_map(self, map: &str) -> String {
        self.data_label(format!("spawn-map-{}", slugify(map)), map)
    }

    pub fn spawn_event(self, event: &str) -> String {
        self.data_label(format!("spawn-event-{}", slugify(event)), event)
    }

    pub fn spawn_note(self, note: &str) -> String {
        let key = spawn_note_key(note);
        match (self, key) {
            (Locale::Ru, Some(key)) => self.try_t(key).unwrap_or_else(|| note.to_owned()),
            _ => note.to_owned(),
        }
    }
}

pub fn slugify(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut pending_dash = false;
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            if pending_dash && !out.is_empty() {
                out.push('-');
            }
            out.push(ch.to_ascii_lowercase());
            pending_dash = false;
        } else if !ch.is_ascii() && ch.is_alphanumeric() {
            if pending_dash && !out.is_empty() {
                out.push('-');
            }
            out.extend(ch.to_lowercase());
            pending_dash = false;
        } else {
            pending_dash = true;
        }
    }
    out
}

fn spawn_note_key(note: &str) -> Option<&'static str> {
    match note {
        "Almost guaranteed from one of the strongboxes at challenge end." => Some("spawn-note-almost-guaranteed"),
        "Boss drop." => Some("spawn-note-boss-drop"),
        "Boss loot room." => Some("spawn-note-boss-loot-room"),
        "Boss loot room (shield and schema)." => Some("spawn-note-boss-loot-room-schema"),
        "Gold mod: strongboxes behind Command Wing in PvE; strongboxes in Pinwheel in PvP (since Dec 22)." => {
            Some("spawn-note-gold-mods")
        },
        "Oval fungus-covered crate in the extract room after the Tick Queen (green-key arsenal room)." => {
            Some("spawn-note-oval-fungus-crate")
        },
        "Puzzle room." => Some("spawn-note-puzzle-room"),
        "Red room." => Some("spawn-note-red-room"),
        "Random Folio near Data Wall." => Some("spawn-note-folio-data-wall"),
        "Rare one-tier upgrade from a Deluxe contract reward." => Some("spawn-note-contract-upgrade"),
        "Red Room strongboxes and high-end strongboxes at Pinwheel." => Some("spawn-note-red-room-pinwheel"),
        "Standard contract reward from VIP 10+; small chance to drop one tier higher." => {
            Some("spawn-note-contract-vip10")
        },
        "Standard contract reward from rank 20+; small chance to drop one tier higher." => {
            Some("spawn-note-contract-rank20")
        },
        "Strongboxes only (Red Room / high-end strongboxes at Pinwheel)." => Some("spawn-note-strongboxes-only"),
        "Tick Queen reward room." => Some("spawn-note-tick-queen-reward-room-only"),
        "Tick Queen reward room (item and schema); since Dec 22 (season week 3)." => {
            Some("spawn-note-tick-queen-reward-room")
        },
        "Tick Queen room only." => Some("spawn-note-tick-queen-room"),
        "Tool cart." => Some("spawn-note-tool-cart"),
        "Unique version builds 3 Prize Fighter stacks instead of 2." => Some("spawn-note-hand-of-fate-stacks"),
        "Tool carts on all maps (expedition and extraction)." => Some("spawn-note-tool-carts-all-maps"),
        "Various containers." => Some("spawn-note-various-containers"),
        "Various containers; higher chance at weapon lockers and tool cabinets." => {
            Some("spawn-note-containers-lockers")
        },
        _ => None,
    }
}

#[cfg(target_family = "wasm")]
pub fn sync_web_language(locale: Locale) {
    if let Some(document) = web_sys::window().and_then(|window| window.document()) {
        document.set_title(&locale.t("window-title"));
        if let Some(element) = document.document_element() {
            let _ = element.set_attribute("lang", locale.code());
        }
    }
}

/// Search text covering both the English catalogue and the Russian overlay,
/// so queries work in either language regardless of the active UI locale.
pub fn search_haystack(item: &Item) -> String {
    let category = crate::model::category_of(item);
    let mut parts = vec![
        item.name.to_string(),
        item.section.to_string(),
        category.label().to_owned(),
        item.type_text.to_string(),
        item.rarity.to_string(),
        item.slot.to_string(),
        item.kind.to_string(),
        item.base_weapon.to_string(),
    ];
    for installed in &item.installed_mods {
        parts.push(installed.slot.to_string());
        parts.push(installed.name.to_string());
        parts.push(installed.description.to_string());
        parts.push(installed.trait_name.to_string());
        parts.push(installed.trait_description.to_string());
    }
    for stat in &item.stat_diff {
        parts.push(stat.name.to_string());
    }
    for tier in &item.schema_tiers {
        parts.push(tier.to_string());
    }
    for locale in [Locale::En, Locale::Ru] {
        parts.push(locale.item_name(item));
        parts.push(locale.section(item.section.as_str()));
        parts.push(locale.category(category));
        parts.push(locale.item_type(item));
        parts.push(locale.rarity(item.rarity.as_str()));
        parts.push(locale.slot(item.slot.as_str()));
        parts.push(locale.kind(item.kind.as_str()));
        for tier in &item.schema_tiers {
            parts.push(locale.rarity(tier.as_str()));
        }
    }
    parts.join(" ")
}
