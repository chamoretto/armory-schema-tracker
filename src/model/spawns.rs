use ijson::{IString, IValue};
use smallvec::SmallVec;
use std::collections::BTreeMap;

use super::SPAWNS_JSON;
use super::item::optional_string;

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
