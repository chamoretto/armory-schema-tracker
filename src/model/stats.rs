use ijson::{IString, IValue};
use smallvec::SmallVec;
use std::collections::BTreeMap;

use super::STATS_JSON;

/// One numeric stat value shown on an item's detail panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatValue {
    pub name: IString,
    pub value: i32,
}

/// Stat values for one rarity variant of an item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatTier {
    pub rarity: IString,
    pub values: SmallVec<[StatValue; 6]>,
}

pub type StatTierList = SmallVec<[StatTier; 5]>;
pub type StatsMap = BTreeMap<String, StatTierList>;

/// A stat row across rarity variants, e.g. Agility: Deluxe +5 / Superior +10 / Prestige +15.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatRow {
    pub name: IString,
    pub values: SmallVec<[(IString, i32); 5]>,
}

/// Parses `stats.json` (mod ratings and implant stats from rhea.sarl) through
/// the same compact ijson DOM used by the item catalogue.
pub fn parse_stats() -> StatsMap {
    let Ok(root) = serde_json::from_str::<IValue>(STATS_JSON) else {
        return StatsMap::new();
    };
    let mut stats = StatsMap::new();
    let Some(entries) = root.get("stats").and_then(|value| value.as_object()) else {
        return stats;
    };
    for (item_id, value) in entries.iter() {
        let mut tiers = StatTierList::new();
        let Some(values) = value.as_array() else {
            continue;
        };
        for value in values.iter() {
            let Some(object) = value.as_object() else {
                continue;
            };
            let Some(rarity) = object.get("rarity").and_then(|value| value.as_string()) else {
                continue;
            };
            let mut tier_values = SmallVec::new();
            if let Some(pairs) = object.get("values").and_then(|value| value.as_array()) {
                for pair in pairs.iter() {
                    let Some(pair) = pair.as_array() else {
                        continue;
                    };
                    let mut fields = pair.iter();
                    let name = fields.next().and_then(|value| value.as_string());
                    let value = fields.next().and_then(|value| value.to_i32());
                    if let (Some(name), Some(value)) = (name, value) {
                        tier_values.push(StatValue {
                            name: name.clone(),
                            value,
                        });
                    }
                }
            }
            if !tier_values.is_empty() {
                tiers.push(StatTier {
                    rarity: rarity.clone(),
                    values: tier_values,
                });
            }
        }
        if !tiers.is_empty() {
            stats.insert(item_id.as_str().to_owned(), tiers);
        }
    }
    stats
}

/// Groups per-rarity values into one row per stat, preserving first-seen order.
pub fn stat_rows(tiers: &[StatTier]) -> Vec<StatRow> {
    let mut rows: Vec<StatRow> = Vec::new();
    for tier in tiers {
        for value in tier.values.iter() {
            if let Some(row) = rows.iter_mut().find(|row| row.name == value.name) {
                row.values.push((tier.rarity.clone(), value.value));
            } else {
                let mut values = SmallVec::new();
                values.push((tier.rarity.clone(), value.value));
                rows.push(StatRow {
                    name: value.name.clone(),
                    values,
                });
            }
        }
    }
    rows
}
