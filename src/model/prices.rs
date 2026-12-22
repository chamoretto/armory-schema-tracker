use super::Item;

/// Armory price for one schema tier: either credits or a quantity of salvage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Price {
    Credits(u32),
    Salvage { qty: u32, icon: &'static str },
}

pub fn format_credits(amount: u32) -> String {
    if amount >= 1000 {
        let rounded = ((u64::from(amount) + 50) / 100) * 100;
        let whole = rounded / 1000;
        let frac = (rounded % 1000) / 100;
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
        },
        "Cardio Kick" | "Energy Amp" => {
            return Some(Price::Salvage {
                qty: 1,
                icon: "tarax-seed",
            });
        },
        _ => {},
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
        },
        "key" => match tier {
            "Deluxe" => salvage(5, "uesc-obedience-matrix"),
            "Superior" => salvage(4, "shell-id"),
            "Prestige" => salvage(10, "shell-id"),
            _ => None,
        },
        _ => None,
    }
}
