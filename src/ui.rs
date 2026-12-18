use crate::model::Item;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::{Icon, IconName};
use gpui_kit::*;
use smallvec::SmallVec;

// Armory palette (colours lifted from the in-game captures + rhea.sarl tokens).
pub const C_BG: u32 = 0x0b0c0e;
pub const C_TOPBAR: u32 = 0x070809;
pub const C_PANEL: u32 = 0x0e0f12;
pub const C_BORDER_SOFT: u32 = 0x1e2126;
pub const C_TEXT: u32 = 0xe9e7e1;
pub const C_TEXT_SOFT: u32 = 0xb9bcc3;
pub const C_MUTED: u32 = 0x8d919b;
pub const C_DIM: u32 = 0x646872;
pub const C_LIME: u32 = 0xc0fe04;
pub const C_ORANGE: u32 = 0xff5a36;
pub const C_RED: u32 = 0xff4a4d;
pub const C_BEIGE: u32 = 0xd8cfb8;

pub const FONT_DISPLAY: &str = "Belgiano Serif";
pub const FONT_LABEL: &str = "Bounded";
#[cfg(not(target_family = "wasm"))]
pub const FONT_BODY: &str = "Iosevka Extended";
/// fontdb on the web registers the typographic family name ("Iosevka") rather
/// than DirectWrite's WWS family name ("Iosevka Extended").
#[cfg(target_family = "wasm")]
pub const FONT_BODY: &str = "Iosevka";
pub const FONT_NUM: &str = "UAV OSD Sans Mono";

pub const ICON_MARK: &[u8] = include_bytes!("../assets/icons/armory_mark.svg");
pub const CREDIT_ICON: &[u8] = include_bytes!("../assets/icons/credits.svg");

pub fn archive_code(id: &str) -> String {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    id.hash(&mut hasher);
    format!("{:016X}", hasher.finish())
}

pub fn rarity_color(rarity: &str) -> Rgba {
    match rarity.to_ascii_lowercase().as_str() {
        "standard" | "common" => rgb(0xc5c5cb),
        "enhanced" => rgb(0x01df83),
        "deluxe" => rgb(0x479ce8),
        "superior" => rgb(0xae2aea),
        "prestige" => rgb(0xefd806),
        "contraband" => rgb(0xfc2d2a),
        "priority" => rgb(0xd0ff0b),
        _ => rgb(0xc5c5cb),
    }
}

/// Rarity tiers shown by a card: schema weapons and attachment mods use their
/// schema tiers; chips and every other item use their single base rarity.
pub fn display_tiers(item: &Item) -> SmallVec<[&str; 4]> {
    if matches!(item.kind.as_str(), "weapon" | "mod") && !item.schema_tiers.is_empty() {
        item.schema_tiers.iter().map(|tier| tier.as_str()).collect()
    } else {
        let mut tiers = SmallVec::new();
        tiers.push(item.rarity.as_str());
        tiers
    }
}

/// Rarity labels that get their own checkbox/button: one per schema tier for
/// multi-tier items, otherwise the single display rarity.
pub fn unlock_tiers(item: &Item) -> SmallVec<[&str; 4]> {
    if item.schema_tiers.len() > 1 {
        item.schema_tiers.iter().map(|tier| tier.as_str()).collect()
    } else {
        display_tiers(item)
    }
}

/// Lowest/representative rarity used for gradients, badges and sorting.
pub fn primary_rarity(item: &Item) -> &str {
    if matches!(item.kind.as_str(), "weapon" | "mod") {
        if let Some(first) = item.schema_tiers.first() {
            return first.as_str();
        }
    }
    item.rarity.as_str()
}

pub fn status_badge(unlocked: bool, rarity: &str, size: f32) -> AnyElement {
    // Unlocked checks sit on the tier's bright rarity colour; missing X badges
    // dim the same rarity down so they read as inactive.
    let base = rarity_color(rarity);
    let (icon, bg, fg) = if unlocked {
        (IconName::Check, base, rgb(0x0b0d07))
    } else {
        let dark = Rgba {
            r: base.r * 0.45,
            g: base.g * 0.45,
            b: base.b * 0.45,
            a: base.a,
        };
        (IconName::Close, dark, rgb(0xf1eee7))
    };
    let badge = div()
        .flex()
        .items_center()
        .justify_center()
        .size(px(size))
        .rounded(px(2.))
        .bg(bg)
        .child(Icon::new(icon).size(px(size * 0.70)).text_color(fg));
    if unlocked {
        badge.into_any_element()
    } else {
        badge
            .border_1()
            .border_color(rgba(0xffffff4d))
            .into_any_element()
    }
}

pub fn progress_bar(fraction: f32) -> AnyElement {
    let clamped = fraction.clamp(0.0, 1.0);
    div()
        .h(px(4.))
        .w_full()
        .rounded_full()
        .bg(rgb(0x24272d))
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .w(relative(clamped))
                .bg(rgb(C_LIME))
                .rounded_full(),
        )
        .into_any_element()
}

pub fn kbd(text: &str) -> AnyElement {
    div()
        .px(px(5.))
        .py(px(2.))
        .rounded(px(2.))
        .border_1()
        .border_color(rgb(0x2b2f36))
        .bg(rgb(0x111317))
        .font_family(FONT_BODY)
        .text_size(px(10.))
        .text_color(rgb(0xaeb2ba))
        .child(text.to_string())
        .into_any_element()
}

pub fn section_title(text: &str, size: f32) -> AnyElement {
    div()
        .font_family(FONT_LABEL)
        .text_size(px(size))
        .line_height(px(size * 1.35))
        .text_color(rgb(C_TEXT_SOFT))
        .child(text.to_string())
        .into_any_element()
}

pub fn configure_theme(cx: &mut App) {
    Theme::change(ThemeMode::Dark, None, cx);
    Theme::update(cx, |theme| {
        theme.colors.background = rgb(0x14161a).into();
        theme.colors.foreground = rgb(C_TEXT).into();
        theme.colors.input = rgb(0x2b2e35).into();
        theme.colors.border = rgb(0x2b2e35).into();
        theme.colors.ring = rgb(C_LIME).into();
        theme.colors.caret = rgb(C_LIME).into();
        theme.colors.muted_foreground = rgb(0x7d828c).into();
        theme.colors.secondary = rgb(0x17191d).into();
        theme.colors.secondary_foreground = rgb(C_TEXT).into();
        theme.colors.danger = rgb(C_RED).into();
        theme.radius = px(2.);
        theme.radius_lg = px(2.);
        theme.font_family = FONT_BODY.into();
    });
}

pub fn load_fonts(cx: &mut App) {
    let fonts: Vec<std::borrow::Cow<'static, [u8]>> = vec![
        std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/BelgianoSerif.ttf")),
        std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/Bounded.ttf")),
        std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/IosevkaExtended.ttf")),
        std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/UavOsdMono.ttf")),
    ];
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        #[cfg(target_family = "wasm")]
        web_sys::console::error_1(&format!("Could not load bundled fonts: {error:#}").into());
        #[cfg(not(target_family = "wasm"))]
        eprintln!("Could not load bundled fonts: {error:#}");
    }
}
