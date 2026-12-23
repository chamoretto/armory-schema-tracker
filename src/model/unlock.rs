use std::collections::BTreeSet;

use super::Item;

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
    if item.default || item.unique_weapon {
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
    if item.default || item.unique_weapon {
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
    if item.default || item.unique_weapon {
        return;
    }
    if is_multi_tier(item) {
        let tier = match tier {
            Some(tier) if item.schema_tiers.iter().any(|existing| existing.as_str() == tier) => tier,
            Some(_) => return,
            None => item.schema_tiers[0].as_str(),
        };
        let legacy = item.id.as_str().to_owned();
        if unlocked.remove(&legacy) {
            for existing in &item.schema_tiers {
                unlocked.insert(unlock_key(item.id.as_str(), existing.as_str()));
            }
        }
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
        } else if item.unique_weapon {
            continue;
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
