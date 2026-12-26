use std::collections::BTreeSet;
use std::fs;

use ijson::{IString, IValue};
use serde::Deserialize;
use smallvec::SmallVec;

use super::*;
use crate::i18n::{Locale, search_haystack};

fn data() -> DataFile {
    load_data(DATA_JSON).expect("embedded item data is valid")
}

#[test]
fn dataset_has_expected_shape() {
    let data = data();
    assert_eq!(data.items.len(), 566);
    assert_eq!(data.items.iter().filter(|i| i.default).count(), 29);
    let uniques: Vec<_> = data.items.iter().filter(|i| i.unique_weapon).collect();
    assert_eq!(uniques.len(), 60);
    let mut unique_traits = 0;
    for item in &uniques {
        assert_eq!(item.section.as_str(), "UNIQUE WEAPONS");
        assert!(!item.default);
        assert!(item.schema_tiers.is_empty(), "{} must have no schema tiers", item.name);
        assert!(
            data.items
                .iter()
                .any(|other| !other.unique_weapon && other.name == item.base_weapon),
            "{} has unknown base weapon {}",
            item.name,
            item.base_weapon
        );
        assert!(!item.image.is_empty(), "{} has no image", item.name);
        assert!(!item.description.is_empty(), "{} has no description", item.name);
        for installed in &item.installed_mods {
            assert!(!installed.name.is_empty(), "{} has an unnamed installed mod", item.name);
            if !installed.trait_name.is_empty() {
                assert!(!installed.trait_description.is_empty(), "{} trait has no description", installed.name);
                unique_traits += 1;
            }
            if !installed.image.is_empty() {
                assert!(installed.image.starts_with("assets/items/"));
            }
        }
    }
    assert_eq!(unique_traits, 123);
    let pestilent = uniques.iter().find(|i| i.name.as_str() == "Pestilent").unwrap();
    let swarm = &pestilent.installed_mods[0];
    assert_eq!(swarm.name.as_str(), "Swarm Directive");
    assert_eq!(swarm.trait_name.as_str(), "Toxic Replicator");
    assert!(swarm.trait_description.contains("{status_toxin}"));
    assert!(swarm.image.ends_with("alarmist.CMkJfWjX.webp"));
    assert_eq!(
        uniques
            .iter()
            .find(|i| i.name.as_str() == "Final Inferno")
            .unwrap()
            .rarity
            .as_str(),
        "Superior"
    );
    let mut ids = BTreeSet::new();
    for item in &data.items {
        assert!(ids.insert(item.id.as_str().to_owned()), "duplicate id {}", item.id);
        assert!(!item.image.is_empty(), "{} has no image", item.name);
        assert!(
            Category::from_slug(item.category.as_str()).is_some(),
            "{} has unknown category {}",
            item.name,
            item.category
        );
        if !item.description_arrows.is_empty() {
            assert_eq!(
                item.description_arrows.len(),
                item.description.split('\n').count(),
                "{} arrow lines do not match description",
                item.name
            );
            assert!(
                item.description_arrows
                    .iter()
                    .all(|arrow| matches!(arrow.as_str(), "" | "up" | "down")),
                "{} has invalid description arrow",
                item.name
            );
            assert!(
                item.description_arrows
                    .iter()
                    .any(|arrow| matches!(arrow.as_str(), "up" | "down")),
                "{} has no description arrow",
                item.name
            );
        }
        if !item.trait_name.is_empty() {
            assert!(!item.trait_description.is_empty(), "{} has no trait description", item.name);
        }
    }
    assert_eq!(
        data.items
            .iter()
            .filter(|item| !item.description_arrows.is_empty())
            .count(),
        113
    );
    assert_eq!(data.items.iter().filter(|item| !item.trait_name.is_empty()).count(), 9);
    let stats = stats_for(data.items.iter(), &BTreeSet::new());
    assert_eq!(data.items.iter().filter(|item| !item.default).count(), 537);
    assert_eq!(stats.total, 566);
    assert_eq!(stats.defaults, 29);
    assert_eq!(stats.trackable, 740);
    assert_eq!(stats.unlocked, 0);
}

#[test]
fn malformed_item_data_returns_error() {
    assert!(load_data("{}").is_err());
    assert!(load_data("[]").is_err());
    assert!(load_data(r#"{"items":[1]}"#).is_err());
    assert!(load_data("not json").is_err());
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
        assert!(item.default, "{name} should be available by default");
    }
    // Latest Armory correction: only five consumables are standard stock.
    for name in ["Advanced Patch Kit", "Advanced OS Debug"] {
        let item = data.items.iter().find(|i| i.name.as_str() == name).unwrap();
        assert!(!item.default, "{name} should be trackable, not default");
        assert_eq!(item.section.as_str(), "CONSUMABLES");
    }
    // Standard implants rotate in Armory (3 UI placeholders, no fixed items).
    assert!(data.items.iter().all(|i| i.section.as_str() != "STANDARD IMPLANTS"));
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
                "UNIQUE WEAPONS" => "UNIQUE WEAPONS",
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
            "UNIQUE WEAPONS",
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
    assert_eq!(sections(Category::Implants), vec!["HEAD IMPLANTS", "TORSO IMPLANTS", "LEG IMPLANTS"]);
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
            "UNIQUE WEAPONS" | "STANDARD WEAPONS" | "STANDARD CONSUMABLES" | "STANDARD EQUIPMENT" | "CONSUMABLES"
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
                *pg < size_group || (*pg == size_group && (*p < value || (*p == value && *pname <= name))),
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
    let weapons: Vec<&Item> = data.items.iter().filter(|i| i.kind.as_str() == "weapon").collect();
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
    let mods: Vec<&Item> = data.items.iter().filter(|i| i.kind.as_str() == "mod").collect();
    assert_eq!(mods.len(), 144);
    let mut triple = 0;
    let mut single = 0;
    let mut gold = 0;
    let mut darksight_or_scope = 0;
    for item in &mods {
        let tiers: Vec<&str> = item.schema_tiers.iter().map(|tier| tier.as_str()).collect();
        let roman = item.name.rsplit_once(' ').and_then(|(_, suffix)| match suffix {
            "I" => Some("Enhanced"),
            "II" => Some("Deluxe"),
            "III" => Some("Superior"),
            _ => None,
        });
        if matches!(
            item.name.as_str(),
            "Darksight Holo" | "Darksight Optic" | "Darksight Scope" | "Darksight Surveyor" | "Darksight Lens"
        ) {
            // Darksight mods never roll Enhanced; other scopes can.
            assert_eq!(tiers, ["Deluxe", "Superior"], "{}", item.name);
            assert_eq!(item.rarity.as_str(), "Deluxe");
            darksight_or_scope += 1;
        } else if matches!(item.name.as_str(), "Duelist Lens" | "Shortwave Scout Optic" | "Thermal Optic") {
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
    let haystacks: Vec<String> = data.items.iter().map(search_haystack).collect();
    let search = |query: &str| filter_haystacks(&haystacks, query);
    // Same query hits items in different Armory tabs.
    let hits = search("pinata");
    assert!(hits.iter().any(|&i| data.items[i].name.as_str() == "Piñata"));
    let hits = search("kinetic");
    assert!(hits.iter().all(|&i| matches_haystack(&haystacks[i], "kinetic")));
    let hits = search("overrun");
    assert!(hits.iter().any(|&i| data.items[i].name.as_str() == "Overrun AR"));
    let hits = search("key perimeter");
    assert!(!hits.is_empty());
    assert!(
        hits.iter()
            .all(|&i| category_of(&data.items[i]) == Category::Consumables)
    );
    let hits = search("enhanced head");
    assert!(hits.iter().any(|&i| data.items[i].section.as_str() == "HEAD IMPLANTS"));
    // Multi-word search spans categories.
    let hits = search("breathing");
    let breathing: Vec<_> = hits.iter().map(|&i| data.items[i].name.as_str()).collect();
    assert!(breathing.contains(&"Breathing Space"));
    assert!(search("   ").is_empty());
    assert!(!matches_haystack("anything", "   "));
}

#[test]
fn stats_ignore_default_items_for_tracking() {
    let data = data();
    let mut unlocked = BTreeSet::new();
    let overrun = data.items.iter().find(|i| i.name.as_str() == "Overrun AR").unwrap();
    let ares = data.items.iter().find(|i| i.name.as_str() == "ARES RG").unwrap();
    unlocked.insert(overrun.id.as_str().to_owned());
    unlocked.insert(ares.id.as_str().to_owned());
    let stats = stats_for(data.items.iter().filter(|i| category_of(i) == Category::Weapons), &unlocked);
    assert_eq!(stats.unlocked, 1);
    assert_eq!(stats.trackable, 402);
    assert_eq!(stats.defaults, 10);
    assert_eq!(stats.total, 297);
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

    // A tier outside schema_tiers must not create a phantom key.
    let before = unlocked.clone();
    toggle_unlock(&mut unlocked, item, Some("Standard"));
    assert_eq!(unlocked, before);
    let mut from_none = BTreeSet::new();
    toggle_unlock(&mut from_none, item, None);
    assert_eq!(from_none.len(), 1);
    assert!(tier_unlocked(item, item.schema_tiers[0].as_str(), &from_none));
}

#[test]
fn state_roundtrip() {
    let dir = std::env::temp_dir().join(format!("armory-tracker-test-{}", std::process::id()));
    let path = dir.join("state.json");
    let _ = fs::remove_dir_all(&dir);
    let mut state = TrackerState::default();
    state.unlocked.insert("weapon-ares-rg".to_string());
    state.tracked.push("weapon-ares-rg".to_string());
    state.language = Locale::Ru;
    state.no_update = true;
    state
        .tracked
        .push("implant-leg-explosive-and-melee-resistance".to_string());
    save_state(&path, &state).unwrap();
    assert!(!dir.join("state.json.tmp").exists());
    let export = dir.join("export.json");
    fs::write(&export, b"old export").unwrap();
    write_file_atomic(&export, b"new export").unwrap();
    assert_eq!(fs::read(&export).unwrap(), b"new export");
    assert!(!dir.join("export.json.tmp").exists());
    let loaded = load_state(&path);
    assert_eq!(loaded.unlocked, state.unlocked);
    assert_eq!(loaded.tracked, state.tracked);
    assert_eq!(loaded.language, Locale::Ru);
    assert!(loaded.no_update);
    // Old state files without the tracked, language or no_update fields still load.
    fs::write(&path, br#"{"unlocked":["weapon-ares-rg"]}"#).unwrap();
    let legacy = load_state(&path);
    assert_eq!(legacy.unlocked.len(), 1);
    assert!(legacy.tracked.is_empty());
    assert_eq!(legacy.language, Locale::En);
    assert!(!legacy.no_update);
    // Unknown language codes fall back to English without dropping progress.
    fs::write(&path, br#"{"unlocked":["weapon-ares-rg"],"tracked":["weapon-ares-rg"],"language":"de"}"#).unwrap();
    let unknown_language = load_state(&path);
    assert_eq!(unknown_language.unlocked.len(), 1);
    assert_eq!(unknown_language.tracked, vec!["weapon-ares-rg"]);
    assert_eq!(unknown_language.language, Locale::En);
    // Corrupt state is preserved as a backup and never crashes startup.
    fs::write(&path, b"not json").unwrap();
    let corrupt = load_state(&path);
    assert!(corrupt.unlocked.is_empty());
    assert!(corrupt.tracked.is_empty());
    assert_eq!(corrupt.language, Locale::En);
    assert!(!path.exists());
    assert_eq!(fs::read(dir.join("state.json.bak")).unwrap(), b"not json");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn exported_state_roundtrips_and_filters_unknown_entries() {
    let data = data();
    let multi = data
        .items
        .iter()
        .find(|item| !item.default && item.schema_tiers.len() > 1)
        .expect("dataset has a multi-tier item");
    let single = data
        .items
        .iter()
        .find(|item| !item.default && !item.unique_weapon && item.schema_tiers.len() <= 1)
        .expect("dataset has a single-tier item");
    let unique = data
        .items
        .iter()
        .find(|item| item.unique_weapon)
        .expect("dataset has a unique weapon");
    let mut state = TrackerState::default();
    state.unlocked.insert(single.id.to_string());
    state.unlocked.insert(unique.id.to_string());
    state.unlocked.insert("missing-item".to_string());
    state.unlocked.insert(multi.id.to_string());
    state.tracked = vec![
        single.id.to_string(),
        unique.id.to_string(),
        "missing-item".to_string(),
        "missing-item".to_string(),
        single.id.to_string(),
    ];
    state.language = Locale::Ru;
    state.no_update = true;

    let json = export_state_json(&state).expect("exports");
    assert!(!json.contains("no_update"), "update preference stays local: {json}");
    let decoded = decode_state_json(&json, &data.items).expect("imports");
    assert_eq!(decoded.language, Locale::Ru);
    assert!(!decoded.no_update);
    assert!(decoded.unlocked.contains(single.id.as_str()));
    assert!(!decoded.unlocked.contains(unique.id.as_str()));
    assert!(!decoded.unlocked.contains("missing-item"));
    for tier in &multi.schema_tiers {
        assert!(
            decoded.unlocked.contains(&unlock_key(multi.id.as_str(), tier.as_str())),
            "legacy plain id expands to tier keys"
        );
    }
    assert_eq!(decoded.tracked, vec![single.id.to_string()]);

    assert!(decode_state_json("not json", &data.items).is_err());
    assert!(decode_state_json("[]", &data.items).is_err());
    assert!(decode_state_json("{}", &data.items).is_err());
    assert!(decode_state_json(r#"{"other":1}"#, &data.items).is_err());
    assert!(decode_state_json(r#"{"language":"ru"}"#, &data.items).is_err());
    assert!(decode_state_json(r#"{"unlocked":"nope"}"#, &data.items).is_err());
    assert!(decode_state_json(r#"{"unlocked":[]}"#, &data.items).is_ok());
    assert!(state_import_size_error(STATE_IMPORT_MAX_BYTES).is_none());
    assert!(state_import_size_error(STATE_IMPORT_MAX_BYTES + 1).is_some());
}

#[test]
fn search_is_language_independent_and_case_insensitive() {
    let data = data();
    let haystacks: Vec<String> = data.items.iter().map(search_haystack).collect();
    let ares = data
        .items
        .iter()
        .position(|item| item.id.as_str() == "weapon-ares-rg")
        .unwrap();
    let pinata = data
        .items
        .iter()
        .position(|item| item.id.as_str() == "implant-head-pinata")
        .unwrap();
    for query in ["ares", "ARES", "рельсотрон", "РЕЛЬСОТРОН"] {
        let hits = filter_haystacks(&haystacks, query);
        assert!(hits.contains(&ares), "{query} should find ARES RG");
    }
    for query in ["pinata", "Piñata", "пиньята", "ПИНЬЯТА"] {
        let hits = filter_haystacks(&haystacks, query);
        assert!(hits.contains(&pinata), "{query} should find Pinata");
    }
    // Russian type and rarity labels are searchable from English UI too.
    assert!(filter_haystacks(&haystacks, "винтовка").len() > 1);
    assert!(filter_haystacks(&haystacks, "улучшенный").len() > 1);
    // The Russian overlay is actually loaded for item names and descriptions.
    assert_eq!(Locale::Ru.item_name(&data.items[ares]), "ARES RG");
    assert!(!Locale::Ru.item_description(&data.items[ares]).is_empty());
    assert_ne!(Locale::Ru.item_description(&data.items[ares]), data.items[ares].description.to_string());
    let key_item = data
        .items
        .iter()
        .find(|item| item.name.as_str() == "AI Uplink Servers")
        .unwrap();
    let key_desc = Locale::Ru.item_description(key_item);
    assert!(key_desc.contains('\n'));
    assert!(key_desc.contains("РЕГИОН:"));
    assert!(key_desc.contains("======="));
}

#[test]
fn russian_data_overlay_covers_catalogue() {
    let data = data();
    for item in &data.items {
        assert_ne!(
            Locale::Ru.item_description(item),
            item.description.to_string(),
            "missing ru description for {}",
            item.id
        );
        assert_ne!(Locale::Ru.section(item.section.as_str()), item.section.to_string());
        assert_ne!(Locale::Ru.rarity(item.rarity.as_str()), item.rarity.to_string());
        assert_ne!(Locale::Ru.kind(item.kind.as_str()), item.kind.to_string());
        if !item.type_text.trim().is_empty() {
            assert_ne!(Locale::Ru.item_type(item), item.type_text.to_string());
        }
        if !item.slot.is_empty() {
            assert_ne!(Locale::Ru.slot(item.slot.as_str()), item.slot.to_string());
        }
        if !item.description_arrows.is_empty() {
            assert_eq!(
                item.description_arrows.len(),
                Locale::Ru.item_description(item).split('\n').count(),
                "{} ru description lines do not match arrows",
                item.name
            );
        }
        if !item.trait_name.is_empty() {
            assert_ne!(
                Locale::Ru.item_trait_name(item),
                item.trait_name.to_string(),
                "missing ru trait name for {}",
                item.id
            );
            assert_ne!(
                Locale::Ru.item_trait_description(item),
                item.trait_description.to_string(),
                "missing ru trait description for {}",
                item.id
            );
        }
    }
    for item in data.items.iter().filter(|item| item.unique_weapon) {
        for (index, installed) in item.installed_mods.iter().enumerate() {
            if !installed.description.is_empty() {
                assert_ne!(
                    Locale::Ru.unique_mod_description(item.id.as_str(), index, installed),
                    installed.description.to_string(),
                    "missing ru unique mod description for {} mod {index}",
                    item.id
                );
            }
            if !installed.trait_description.is_empty() {
                assert_ne!(
                    Locale::Ru.unique_mod_trait_description(item.id.as_str(), index, installed),
                    installed.trait_description.to_string(),
                    "missing ru unique mod trait description for {} mod {index}",
                    item.id
                );
            }
        }
    }
    let testament = data
        .items
        .iter()
        .find(|item| item.id.as_str() == "chip-testament")
        .unwrap();
    assert_eq!(
        Locale::Ru.item_description(testament),
        "После очень короткого прицеливания значительно увеличивает дальность и помощь в прицеливании."
    );
    for icon in [
        "deimosite-rods",
        "cetinite-rods",
        "biolens-seed",
        "alien-alloy",
        "dermachem-pack",
        "neurochem-pack",
        "predictive-framework",
        "hazard-capsule",
        "altered-wire",
        "anomalous-wire",
        "reflex-coil",
        "synapse-cube",
        "ballistic-turbine",
        "tarax-seed",
        "sparkleaf",
        "dynamic-compounds",
        "volatile-compounds",
        "uesc-obedience-matrix",
        "shell-id",
        "unstable-gel",
        "drone-resin",
        "biomata-resin",
        "fractal-circuit",
        "paradox-circuit",
    ] {
        assert_ne!(Locale::Ru.salvage(icon), salvage_name(icon));
    }
    let spawns = parse_spawns();
    for locations in spawns.spawns.values() {
        for spawn in locations {
            assert_ne!(Locale::Ru.spawn_map(spawn.map.as_str()), spawn.map.to_string());
            if let Some(event) = &spawn.event {
                assert_ne!(Locale::Ru.spawn_event(event.as_str()), event.to_string());
            }
            if let Some(note) = &spawn.note {
                assert_ne!(Locale::Ru.spawn_note(note.as_str()), note.to_string());
            }
        }
    }
}

#[test]
fn ui_translation_keys_and_russian_plurals_work() {
    fn message_ids(text: &str) -> Vec<&str> {
        text.lines()
            .filter(|line| !line.starts_with(' ') && !line.starts_with('#') && !line.trim().is_empty())
            .filter_map(|line| line.split_once('=').map(|(key, _)| key.trim()))
            .filter(|key| key.contains('-'))
            .collect()
    }
    let en_ids = message_ids(include_str!("../../locales/en/app.ftl"));
    let ru_ids = message_ids(include_str!("../../locales/ru/app.ftl"));
    assert_eq!(en_ids, ru_ids);
    let parameterized: Vec<&str> = include_str!("../../locales/en/app.ftl")
        .lines()
        .filter(|line| !line.starts_with(' ') && line.contains("= ") && line.contains("{ $"))
        .filter_map(|line| line.split_once('=').map(|(key, _)| key.trim()))
        .collect();
    for key in en_ids.iter().filter(|key| !parameterized.contains(key)) {
        assert!(Locale::En.try_t(key).is_some(), "missing en key {key}");
        assert!(Locale::Ru.try_t(key).is_some(), "missing ru key {key}");
    }
    for key in &parameterized {
        assert!(!Locale::En.t_args(key, vec![]).is_empty());
        assert!(!Locale::Ru.t_args(key, vec![]).is_empty());
    }
    let plural = |count: usize| Locale::Ru.t_args("header-meta", vec![("count", count.into())]);
    assert!(plural(1).contains("1 ПРЕДМЕТ") && !plural(1).contains("ПРЕДМЕТОВ"));
    assert!(plural(2).contains("2 ПРЕДМЕТА"));
    assert!(plural(5).contains("5 ПРЕДМЕТОВ"));
    assert!(plural(21).contains("21 ПРЕДМЕТ") && !plural(21).contains("ПРЕДМЕТОВ"));
    assert!(plural(506).contains("506 ПРЕДМЕТОВ"));
    assert_eq!(Locale::En.t_args("featured-defaults", vec![("count", 29usize.into())]), "29 DEFAULT");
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
    assert!(!toggle_tracked(&mut tracked, "key-outpost-command-facility"));
    assert_eq!(tracked, vec!["weapon-ares-rg", "implant-head-blindside"]);
}

#[test]
fn thermal_and_darksight_traits_and_description_arrows_are_populated() {
    let data = data();
    let item = |name: &str| {
        data.items
            .iter()
            .find(|item| item.name.as_str() == name)
            .unwrap_or_else(|| panic!("missing {name}"))
    };
    for name in [
        "Accu-Sight Lens",
        "Duelist Lens",
        "Shortwave Scout Optic",
        "Thermal Optic",
    ] {
        let item = item(name);
        assert_eq!(item.trait_name.as_str(), "Thermal Sight");
        assert_eq!(item.trait_description.as_str(), "This sight highlights hostile heat signatures.");
    }
    for name in [
        "Darksight Holo",
        "Darksight Lens",
        "Darksight Optic",
        "Darksight Scope",
        "Darksight Surveyor",
    ] {
        let item = item(name);
        assert_eq!(item.trait_name.as_str(), "Darksight Scope");
        assert_eq!(item.trait_description.as_str(), "[Key] Press: To reveal structures and hostiles.");
    }
    let thermal = item("Thermal Optic");
    assert_eq!(
        thermal
            .description_arrows
            .iter()
            .map(|arrow| arrow.as_str())
            .collect::<Vec<_>>(),
        vec!["up", "down"]
    );
    let balanced = item("Balanced Payload");
    assert_eq!(
        balanced
            .description_arrows
            .iter()
            .map(|arrow| arrow.as_str())
            .collect::<Vec<_>>(),
        vec!["up"]
    );
    let pistol = item("Pistol Scope");
    assert_eq!(
        pistol
            .description_arrows
            .iter()
            .map(|arrow| arrow.as_str())
            .collect::<Vec<_>>(),
        vec!["", "up"]
    );
    let darksight = item("Darksight Holo");
    assert_eq!(
        darksight
            .description_arrows
            .iter()
            .map(|arrow| arrow.as_str())
            .collect::<Vec<_>>(),
        vec!["up"]
    );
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
    assert_eq!(price("Alternating Current", "Superior"), s(1, "biolens-seed"));
    assert_eq!(price("Piñata", "Standard"), s(2, "unstable-gel"));
    assert_eq!(price("Piñata", "Enhanced"), s(1, "fractal-circuit"));
    assert_eq!(price("Piñata", "Deluxe"), s(1, "paradox-circuit"));
    assert_eq!(price("Piñata", "Superior"), s(1, "predictive-framework"));
    assert_eq!(price("Piñata", "Prestige"), s(1, "hazard-capsule"));
    assert_eq!(price("Bedside Manner", "Enhanced"), s(1, "fractal-circuit"));
    assert_eq!(price("Back in Action", "Enhanced"), s(1, "drone-resin"));
    assert_eq!(price("Back in Action", "Deluxe"), s(1, "biomata-resin"));
    assert_eq!(price("Adrenal Converter", "Enhanced"), s(1, "dermachem-pack"));
    assert_eq!(price("Adrenal Converter", "Deluxe"), s(1, "neurochem-pack"));
    assert_eq!(price("Guerrilla", "Enhanced"), s(1, "altered-wire"));
    assert_eq!(price("Guerrilla", "Deluxe"), s(1, "anomalous-wire"));
    assert_eq!(price("Guerrilla", "Superior"), s(1, "reflex-coil"));
    assert_eq!(price("Shadow Strike", "Prestige"), s(1, "synapse-cube"));
    assert_eq!(price("16XS Ammo Pack", "Deluxe"), Some(Price::Credits(2800)));
    assert_eq!(price("24XS Ammo Pack", "Superior"), Some(Price::Credits(8200)));
    assert_eq!(price("8XS Ammo Pack", "Enhanced"), Some(Price::Credits(500)));
    assert_eq!(price("Reinforced Shields V1", "Enhanced"), Some(Price::Credits(1200)));
    assert_eq!(price("Protector V2", "Deluxe"), Some(Price::Credits(4000)));
    assert_eq!(price("Protector V3", "Superior"), None);
    assert_eq!(price("Panacea Kit", "Superior"), Some(Price::Credits(500)));
    assert_eq!(price("Self-Revive", "Superior"), s(1, "ballistic-turbine"));
    assert_eq!(price("Cardio Kick", "Deluxe"), s(1, "tarax-seed"));
    assert_eq!(price("Energy Amp", "Deluxe"), s(1, "tarax-seed"));
    assert_eq!(price("Signal Jammer", "Enhanced"), s(1, "sparkleaf"));
    assert_eq!(price("Advanced Ammo Crate", "Deluxe"), s(1, "volatile-compounds"));
    assert_eq!(price("Enhanced Ammo Crate", "Enhanced"), s(1, "dynamic-compounds"));
    assert_eq!(price("Frag Grenade", "Enhanced"), s(2, "dynamic-compounds"));
    assert_eq!(price("Chem Grenade", "Deluxe"), s(2, "volatile-compounds"));
    assert_eq!(price("Dormitories", "Deluxe"), s(5, "uesc-obedience-matrix"));
    assert_eq!(price("Data Wall Upper Level", "Superior"), s(4, "shell-id"));
    assert_eq!(price("AI Uplink Servers", "Prestige"), s(10, "shell-id"));
    assert_eq!(format_credits(500), "500");
    assert_eq!(format_credits(1200), "1.2k");
    assert_eq!(format_credits(1250), "1.3k");
    assert_eq!(format_credits(1999), "2k");
    assert_eq!(format_credits(4000), "4k");
    assert_eq!(format_credits(8200), "8.2k");
    assert_eq!(salvage_name("dynamic-compounds"), "Dynamic Compounds");
    assert_eq!(salvage_name("uesc-obedience-matrix"), "UESC Obedience Matrix");
    assert_eq!(salvage_name("shell-id"), "Shell ID");
    assert_eq!(salvage_name("unstable-gel"), "Unstable Gel");
    assert_eq!(salvage_name("fractal-circuit"), "Fractal Circuit");
}

#[test]
fn all_prices_use_known_salvage_icons() {
    let data = data();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join("salvage");
    for item in &data.items {
        let mut tiers: BTreeSet<&str> = BTreeSet::new();
        tiers.insert(item.rarity.as_str());
        for tier in &item.schema_tiers {
            tiers.insert(tier.as_str());
        }
        for tier in tiers {
            if let Some(Price::Salvage { icon, .. }) = tier_price(item, tier) {
                assert_ne!(salvage_name(icon), "Salvage", "{} tier {tier} uses unknown icon {icon}", item.name);
                assert!(
                    root.join(format!("{icon}.webp")).is_file(),
                    "missing salvage icon {icon}.webp for {} tier {tier}",
                    item.name
                );
            }
        }
    }
}

#[test]
fn spawn_data_is_valid_and_uses_known_items() {
    let data = data();
    let spawns = parse_spawns();
    for (id, locations) in &spawns.spawns {
        assert!(data.items.iter().any(|item| item.id.as_str() == id), "spawn data references unknown item id {id}");
        assert!(!locations.is_empty(), "empty spawn list for {id}");
        for location in locations {
            assert!(!location.map.trim().is_empty(), "empty map for {id}");
            if let Some(event) = &location.event {
                assert!(!event.trim().is_empty(), "blank event for {id}");
            }
        }
    }
    type SpawnRow<'a> = (&'a str, Option<&'a str>, Option<&'a str>, Option<&'a str>);
    let loc = |id: &str| -> Vec<SpawnRow<'_>> {
        spawns
            .spawns
            .get(id)
            .unwrap_or_else(|| panic!("missing spawns for {id}"))
            .iter()
            .map(|spawn| (spawn.map.as_str(), spawn.event.as_deref(), spawn.tier.as_deref(), spawn.note.as_deref()))
            .collect()
    };
    let rank20 = Some("Standard contract reward from rank 20+; small chance to drop one tier higher.");
    let vip10 = Some("Standard contract reward from VIP 10+; small chance to drop one tier higher.");
    let upgrade = Some("Rare one-tier upgrade from a Deluxe contract reward.");
    // Weapons and mods: Enhanced anywhere, Deluxe at Pinwheel, Superior strongboxes only.
    assert_eq!(
        loc("weapon-ares-rg"),
        [
            (
                "Any Map",
                None,
                Some("Enhanced"),
                Some("Various containers; higher chance at weapon lockers and tool cabinets.")
            ),
            ("Any Map", Some("Traxus Contracts"), Some("Enhanced"), rank20)
        ]
    );
    assert_eq!(
        loc("weapon-br33-volley-rifle"),
        [
            (
                "Outpost",
                Some("Pinwheel"),
                Some("Deluxe"),
                Some("Red Room strongboxes and high-end strongboxes at Pinwheel.")
            ),
            ("Any Map", Some("Traxus Contracts"), Some("Deluxe"), vip10)
        ]
    );
    assert_eq!(
        loc("weapon-impact-h-ar"),
        [
            (
                "Outpost",
                Some("Pinwheel"),
                Some("Superior"),
                Some("Strongboxes only (Red Room / high-end strongboxes at Pinwheel).")
            ),
            ("Any Map", Some("Traxus Contracts"), Some("Superior"), upgrade)
        ]
    );
    assert_eq!(loc("mod-lmg-optic-mods-accu-sight-lens")[0].0, "Any Map");
    assert_eq!(loc("mod-lmg-optic-mods-accu-sight-lens").len(), 6);
    assert_eq!(
        loc("mod-lmg-optic-mods-accu-sight-lens")[3],
        ("Any Map", Some("Traxus Contracts"), Some("Enhanced"), rank20)
    );
    // Backpacks and consumables: Enhanced containers, Deluxe/Superior Tick Queen room.
    assert_eq!(
        loc("consumable-panacea-kit"),
        [
            ("Perimeter", Some("Tick Queen"), Some("Superior"), Some("Tick Queen room only.")),
            ("Any Map", Some("NuCaloric Contracts"), Some("Superior"), upgrade)
        ]
    );
    // Implants and cores: Enhanced containers, Deluxe/Superior Dire Marsh (Night) challenge.
    let pinata = loc("implant-head-pinata");
    assert_eq!(pinata.len(), 6);
    assert_eq!(pinata[0].0, "Any Map");
    assert_eq!(
        (pinata[1].0, pinata[1].1, pinata[1].2),
        ("Dire Marsh (Night)", Some("Upper Complex Challenge"), Some("Deluxe"))
    );
    assert_eq!(
        (pinata[2].0, pinata[2].1, pinata[2].2),
        ("Dire Marsh (Night)", Some("Upper Complex Challenge"), Some("Superior"))
    );
    assert_eq!(pinata[3], ("Any Map", Some("Arachne Contracts"), Some("Enhanced"), rank20));
    assert_eq!(pinata[4], ("Any Map", Some("Arachne Contracts"), Some("Deluxe"), vip10));
    assert_eq!(pinata[5], ("Any Map", Some("Arachne Contracts"), Some("Superior"), upgrade));
    // Deluxe shield almost guaranteed at the challenge-end strongbox.
    assert_eq!(loc("shield-protector-v2").len(), 1);
    assert_eq!(loc("shield-protector-v2")[0].2, Some("Deluxe"));
    assert!(loc("shield-protector-v2")[0].3.unwrap().contains("Almost guaranteed"));
    // Video and comment reports: Upper Complex shields and keys, Outpost key rooms,
    // tool carts on all maps, Perimeter Folio and Outpost Pinwheel tool cart.
    assert_eq!(
        loc("shield-protector-v3"),
        [("Dire Marsh (Night)", Some("Upper Complex Challenge"), Some("Superior"), None)]
    );
    for id in ["shield-reinforced-shields-v2", "shield-spectre-armor"] {
        assert_eq!(
            loc(id),
            [(
                "Dire Marsh (Night)",
                Some("Upper Complex Challenge"),
                Some("Prestige"),
                Some("Boss loot room (shield and schema).")
            )]
        );
    }
    for id in [
        "backpack-24xs-ammo-pack",
        "backpack-24xs-med-pack",
        "backpack-24xs-sneak-pack",
    ] {
        assert_eq!(
            loc(id),
            [(
                "Perimeter",
                Some("Tick Queen"),
                Some("Prestige"),
                Some("Tick Queen reward room (item and schema); since Dec 22 (season week 3).")
            )]
        );
    }
    let gold_mods: Vec<_> = data
        .items
        .iter()
        .filter(|item| item.kind.as_str() == "mod" && item.rarity.as_str() == "Prestige")
        .collect();
    assert_eq!(gold_mods.len(), 31);
    for item in &gold_mods {
        assert_eq!(
            loc(item.id.as_str()),
            [(
                "Outpost",
                Some("Pinwheel"),
                Some("Prestige"),
                Some(
                    "Gold mod: strongboxes behind Command Wing in PvE; strongboxes in Pinwheel in PvP (since Dec 22)."
                )
            )],
            "gold mod {} spawn",
            item.name
        );
    }
    assert_eq!(
        loc("key-outpost-drone-wing"),
        [
            (
                "Outpost",
                Some("Pinwheel"),
                Some("Superior"),
                Some("Strongboxes only (Red Room / high-end strongboxes at Pinwheel).")
            ),
            ("Dire Marsh (Night)", Some("Upper Complex Challenge"), Some("Superior"), Some("Boss loot room."))
        ]
    );
    for item in data
        .items
        .iter()
        .filter(|item| item.kind.as_str() == "key" && item.rarity.as_str() == "Superior")
    {
        let rows = loc(item.id.as_str());
        assert_eq!(rows.len(), 2, "superior key {} should have both key-room reports", item.id);
        assert_eq!(rows[0].0, "Outpost");
        assert_eq!(rows[1].1, Some("Upper Complex Challenge"));
    }
    assert_eq!(
        loc("weapon-misriah-2442")[1],
        ("Perimeter", None, Some("Superior"), Some("Random Folio near Data Wall."))
    );
    assert_eq!(loc("implant-leg-parting-gift")[3], ("Outpost", Some("Pinwheel"), Some("Enhanced"), Some("Tool cart.")));
    let tool_carts = Some("Tool carts on all maps (expedition and extraction).");
    assert_eq!(loc("shield-reinforced-shields-v1"), [("Any Map", None, Some("Enhanced"), tool_carts)]);
    assert_eq!(
        loc("equipment-frag-grenade"),
        [
            ("Any Map", None, Some("Enhanced"), tool_carts),
            ("Any Map", Some("MIDA Contracts"), Some("Enhanced"), rank20)
        ]
    );
    assert_eq!(loc("backpack-8xs-ammo-pack")[2], ("Any Map", Some("CyberAcme Contracts"), Some("Enhanced"), rank20));
    assert_eq!(
        loc("consumable-advanced-os-debug")[2],
        ("Any Map", Some("NuCaloric Contracts"), Some("Enhanced"), rank20)
    );
    // Faction contract mapping for cores, and rare upgrade comment for No Good Deed.
    assert_eq!(loc("core-triage-no-good-deed")[1], ("Any Map", Some("Sekiguchi Contracts"), Some("Superior"), upgrade));
    // Unique weapon spawn reports.
    assert_eq!(loc("unique-pestilent"), [("Perimeter", Some("Tick Queen"), None, Some("Tick Queen room only."))]);
    assert_eq!(loc("unique-3d-printer"), [("Perimeter", Some("Tick Queen"), None, Some("Tick Queen room only."))]);
    assert_eq!(loc("unique-exitus"), [("Perimeter", Some("Tick Queen"), None, Some("Tick Queen reward room."))]);
    for id in [
        "unique-agony-disciple",
        "unique-d54-raptor",
        "unique-misery-surge",
        "unique-conjuration",
    ] {
        assert_eq!(loc(id), [("Dire Marsh (Night)", Some("Upper Complex Challenge"), None, Some("Boss loot room."))]);
    }
    let oval_crate =
        Some("Oval fungus-covered crate in the extract room after the Tick Queen (green-key arsenal room).");
    for id in ["unique-circuit-overload", "unique-siege-engine-lmg", "unique-two-pair"] {
        assert_eq!(loc(id), [("Perimeter", Some("Tick Queen"), None, oval_crate)]);
    }
    for (id, vault) in [
        ("unique-torment-disciple", "Vault 1"),
        ("unique-nemesis-siphon", "Vault 2"),
        ("unique-the-tyrant", "Vault 4"),
        ("unique-competitive-integrity", "Vault 5"),
        ("unique-drrvish", "Vault 6"),
    ] {
        assert_eq!(loc(id), [("Cryo Archive", Some(vault), None, None)]);
    }
    assert_eq!(
        loc("unique-hand-of-fate"),
        [("Cryo Archive", Some("Vault 3"), None, Some("Unique version builds 3 Prize Fighter stacks instead of 2."))]
    );
    assert_eq!(loc("unique-brass-knuckle"), [("Dire Marsh (Night)", Some("Anomalous Rift"), None, Some("Boss drop."))]);
    for id in ["unique-tilt-shift-ls", "unique-quicksight", "unique-the-boss"] {
        assert_eq!(loc(id), [("Perimeter", Some("Red Room"), None, Some("Red room."))]);
    }
    assert_eq!(
        loc("unique-final-inferno"),
        [
            ("Perimeter", Some("Tick Queen"), None, Some("Boss drop.")),
            ("Perimeter", Some("Reservoir"), None, Some("Puzzle room.")),
        ]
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
    schema_indexed: bool,
    #[serde(default)]
    default: bool,
    image: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    type_text: String,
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
    let catalog = load_data(DATA_JSON).expect("embedded item data is valid");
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
    let reduction = |new: usize, legacy: usize| {
        if legacy == 0 {
            0.0
        } else {
            100.0 * (1.0 - new as f64 / legacy as f64)
        }
    };
    println!(
        "reduction: {:.1}% live bytes, {:.1}% live blocks, {:.1}% cumulative allocations",
        reduction(new_live, legacy_live),
        reduction(new_blocks, legacy_blocks),
        reduction(new_allocs, legacy_allocs)
    );
    assert!(new_live * 100 < legacy_live * 70, "resident catalog should shrink by at least 30%");
    assert!(new_blocks * 3 < legacy_blocks, "live allocation blocks should drop by at least two thirds");
}

#[test]
fn css_linear_gradient_compensates_gpui_shader() {
    for (w, h, css_angle) in [
        (118.0f32, 114.0f32, 150.0f32),
        (274.0, 152.0, 125.0),
        (145.0, 154.0, 125.0),
    ] {
        let (angle, stop) = crate::ui::css_linear_gradient(w, h, css_angle);
        // Reproduce the GPUI shader's normalized gradient coordinate.
        let radians = (angle - 90.0).to_radians();
        let (mut dx, mut dy) = (radians.cos(), radians.sin());
        if w > h {
            dy *= h / w;
        } else {
            dx *= w / h;
        }
        let extent = if dx.abs() > dy.abs() { w } else { h };
        let len = (dx * dx + dy * dy).sqrt();
        let css = css_angle.to_radians();
        let (cx, cy) = (css.sin(), -css.cos());
        let line = w * cx.abs() + h * cy.abs();
        for p in [0.0f32, 0.25, 0.5, 0.75, 1.0] {
            let px = w * 0.5 + (p - 0.5) * line * cx;
            let py = h * 0.5 + (p - 0.5) * line * cy;
            let u = (((px - w * 0.5) * dx / len) + ((py - h * 0.5) * dy / len)) / extent + 0.5;
            let t = (u - stop(0.0)) / (stop(1.0) - stop(0.0));
            assert!((t - p).abs() < 1e-4, "{w}x{h}@{css_angle}: css {p} -> gpui {t}");
        }
    }
}

#[test]
fn hide_missing_filter_keeps_defaults_and_checked_items() {
    let data = data();
    let default = data.items.iter().find(|item| item.default).expect("default item");
    let unique = data
        .items
        .iter()
        .find(|item| item.unique_weapon)
        .expect("unique weapon");
    let single = data
        .items
        .iter()
        .find(|item| !item.default && !item.unique_weapon && !is_multi_tier(item))
        .expect("single-tier item");
    let multi = data
        .items
        .iter()
        .find(|item| !item.default && is_multi_tier(item) && !item.schema_tiers.is_empty())
        .expect("multi-tier item");
    let mut unlocked = BTreeSet::new();
    assert!(crate::ui::visible_with_hide_missing(default, &unlocked, true));
    assert!(crate::ui::visible_with_hide_missing(unique, &unlocked, true));
    assert!(!crate::ui::visible_with_hide_missing(single, &unlocked, true));
    assert!(crate::ui::visible_with_hide_missing(single, &unlocked, false));
    unlocked.insert(single.id.to_string());
    assert!(crate::ui::visible_with_hide_missing(single, &unlocked, true));
    assert!(!crate::ui::visible_with_hide_missing(multi, &unlocked, true));
    unlocked.insert(unlock_key(multi.id.as_str(), multi.schema_tiers[0].as_str()));
    assert!(crate::ui::visible_with_hide_missing(multi, &unlocked, true));
}

#[test]
fn stats_cover_mods_and_implants_and_group_by_rarity() {
    let stats = parse_stats();
    let data = data();
    assert_eq!(stats.len(), 293);
    let implants = data.items.iter().filter(|item| item.kind.as_str() == "implant").count();
    assert_eq!(implants, 97);
    assert_eq!(
        data.items
            .iter()
            .filter(|item| item.kind.as_str() == "implant" && stats.contains_key(item.id.as_str()))
            .count(),
        97
    );
    assert_eq!(
        data.items
            .iter()
            .filter(|item| item.kind.as_str() == "mod" && stats.contains_key(item.id.as_str()))
            .count(),
        143
    );
    assert_eq!(
        data.items
            .iter()
            .filter(|item| item.kind.as_str() == "chip" && stats.contains_key(item.id.as_str()))
            .count(),
        53
    );
    for (id, tiers) in &stats {
        let item = data
            .items
            .iter()
            .find(|item| item.id.as_str() == id.as_str())
            .unwrap_or_else(|| panic!("stats for unknown item {id}"));
        assert!(matches!(item.kind.as_str(), "mod" | "chip" | "implant"), "unexpected stats on {}", item.name);
        for tier in tiers {
            assert!(!tier.values.is_empty() || !tier.effects.is_empty());
            for value in tier.values.iter() {
                let localized = Locale::Ru.stat(value.name.as_str());
                assert_ne!(localized, value.name.as_str(), "missing ru stat {}", value.name);
            }
            for effect in tier.effects.iter() {
                assert!(!effect.label.is_empty());
                assert!(!effect.amount.is_empty());
                assert!(matches!(effect.polarity.as_deref(), None | Some("up") | Some("down")));
                let localized = Locale::Ru.stat(effect.label.as_str());
                assert_ne!(localized, effect.label.as_str(), "missing ru stat {}", effect.label);
            }
        }
    }
    let rows = stat_rows(&stats["mod-generator-mag-mods-balanced-payload"]);
    let stability = rows
        .iter()
        .find(|row| row.name.as_str() == "Stability")
        .expect("Balanced Payload stability stat");
    let values: Vec<(&str, i32)> = stability
        .values
        .iter()
        .map(|(rarity, value)| (rarity.as_str(), *value))
        .collect();
    assert_eq!(values, vec![("Enhanced", 10), ("Deluxe", 20), ("Superior", 30)]);
    let pinata = stat_rows(&stats["implant-head-pinata"]);
    let agility = pinata
        .iter()
        .find(|row| row.name.as_str() == "Agility")
        .expect("Pinata agility stat");
    let values: Vec<(&str, i32)> = agility
        .values
        .iter()
        .map(|(rarity, value)| (rarity.as_str(), *value))
        .collect();
    assert_eq!(
        values,
        vec![
            ("Standard", 5),
            ("Enhanced", 10),
            ("Deluxe", 15),
            ("Superior", 20),
            ("Prestige", 20)
        ]
    );
    let dark = stat_rows(&stats["mod-lmg-optic-mods-darksight-holo"]);
    let ads_speed = dark
        .iter()
        .find(|row| row.name.as_str() == "ADS Speed")
        .expect("Darksight Holo ADS Speed");
    let values: Vec<(&str, i32)> = ads_speed
        .values
        .iter()
        .map(|(rarity, value)| (rarity.as_str(), *value))
        .collect();
    assert_eq!(values, vec![("Deluxe", 30), ("Superior", 60)]);

    // Solid percent and duration effects show text; bare relative effects show arrows.
    let punishment = effect_rows(&stats["chip-punishment"]);
    assert_eq!(punishment.len(), 1);
    assert_eq!(punishment[0].label.as_str(), "Damage");
    assert_eq!(punishment[0].values[0].amount.as_str(), "+15% vs Compiler");
    assert!(effect_is_solid(punishment[0].values[0].amount.as_str()));
    assert!(effect_is_up(punishment[0].values[0].polarity.as_deref(), punishment[0].values[0].amount.as_str()));
    let see_ya = effect_rows(&stats["chip-see-ya"]);
    assert_eq!(see_ya.len(), 1);
    assert_eq!(see_ya[0].label.as_str(), "Duration");
    assert_eq!(see_ya[0].values[0].amount.as_str(), "4s");
    assert!(effect_is_solid(see_ya[0].values[0].amount.as_str()));
    let bushwhack = effect_rows(&stats["chip-bushwhack"]);
    let labels: Vec<&str> = bushwhack.iter().map(|row| row.label.as_str()).collect();
    assert_eq!(labels, vec!["Accuracy", "ADS Spread", "Moving Accuracy", "Aim Assist"]);
    for row in &bushwhack {
        let value = &row.values[0];
        assert!(!effect_is_solid(value.amount.as_str()));
        assert!(effect_is_up(value.polarity.as_deref(), value.amount.as_str()));
    }
    let mini_jammer = &stats["chip-mini-jammer"];
    let ads_speed = stat_rows(mini_jammer)
        .into_iter()
        .find(|row| row.name.as_str() == "ADS Speed")
        .expect("Mini Jammer ADS Speed");
    assert_eq!(ads_speed.values[0].1, -40);
    let delay = effect_rows(mini_jammer);
    assert_eq!(delay[0].label.as_str(), "Delay");
    assert_eq!(delay[0].values[0].amount.as_str(), "1s");
    assert!(effect_is_solid(delay[0].values[0].amount.as_str()));
    let thermal = stat_rows(&stats["mod-precision-optic-mods-thermal-optic"]);
    let thermal_values: Vec<(&str, i32)> = thermal.iter().map(|row| (row.name.as_str(), row.values[0].1)).collect();
    assert_eq!(
        thermal_values,
        vec![
            ("Zoom", 18),
            ("ADS Speed", -20),
            ("Moving Accuracy", 60),
            ("ADS Spread", 60)
        ]
    );
    assert!(effect_is_solid("100%"));
    assert!(!effect_is_solid("+60"));
    assert!(!effect_is_solid("+25–+60"));
    assert!(effect_is_up(Some("up"), "+25–+60"));
    assert!(!effect_is_up(Some("down"), "+1.1"));
    assert!(!effect_is_up(None, "-40"));
}
