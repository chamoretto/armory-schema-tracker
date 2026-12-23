use gpui_kit::component::Icon;
use gpui_kit::component::IconName;
use gpui_kit::*;

use crate::model::*;
use crate::ui::*;

pub(super) const CARD_W: f32 = 118.0;
pub(super) const CARD_H: f32 = 114.0;
pub(super) const WEAPON_BIG_W: f32 = 300.0;
pub(super) const COMPACT_WEAPON_W: f32 = 145.0;
pub(super) const WEAPON_H: f32 = 154.0;

impl super::AppView {
    pub(super) fn card(
        &self,
        index: usize,
        full_weapon: bool,
        compact_weapon: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let item = &self.items[index];
        let name = self.locale.item_name(item);
        let is_default = item.default;
        let is_unique = item.unique_weapon;
        let unlocked = any_tier_unlocked(item, &self.unlocked);
        let is_tracked = self.tracked.iter().any(|id| id == item.id.as_str());
        let selected = self.selected == Some(index);
        let weapon_card = full_weapon || compact_weapon;
        let w = if full_weapon {
            WEAPON_BIG_W
        } else if compact_weapon {
            COMPACT_WEAPON_W
        } else {
            CARD_W
        };
        let h = if weapon_card { WEAPON_H } else { CARD_H };
        let image_opacity = if is_default {
            0.38
        } else if unlocked || is_unique {
            1.0
        } else {
            0.70
        };
        let checkbox_tiers = unlock_tiers(item);
        let rcolor = rarity_color(primary_rarity(item));
        let border = if selected {
            if is_default { C_BEIGE } else { C_LIME }
        } else if is_default {
            0x23262b
        } else if unlocked || is_unique {
            0x2c3037
        } else {
            0x21242a
        };

        let (image_w, image_h) = if full_weapon {
            (264.0, 94.0)
        } else if compact_weapon {
            (127.0, 80.0)
        } else {
            // GPUI sizes an `img` from its natural aspect ratio unless one is
            // set explicitly, which lets tall art overflow its box. Mods and
            // shields read a little heavy in the 118x114 tile, so shrink them.
            let scale = match item.kind.as_str() {
                "mod" => 0.8,
                "shield" => 0.75,
                _ => 1.0,
            };
            (98.0 * scale, 68.0 * scale)
        };
        // Reserve the bottom strip for the label: the image box is centred in
        // the space above it, so icons never sit low or slide under the label.
        let bottom_pad = if weapon_card { 12.0 } else { 28.0 };

        let mut card = div()
            .id(format!("item-card-{}", item.id))
            .role(Role::Button)
            .aria_label(name.clone())
            .aria_selected(selected)
            .tab_index(0)
            .relative()
            .w(px(w))
            .h(px(h))
            .flex_shrink_0()
            .rounded(px(2.))
            .border_1()
            .border_color(rgb(border))
            .overflow_hidden()
            .cursor_pointer()
            .hover(move |style| {
                style.border_color(if selected {
                    rgb(border)
                } else if is_default {
                    rgb(0x8f8876)
                } else {
                    rcolor
                })
            });
        card = if is_default {
            card.bg(rgb(0x0e0f11))
        } else {
            // rhea.sarl card wash: `linear-gradient(150deg in oklab,
            // rarity/20 0%, surface 75%)`. CSS interpolates stops with
            // premultiplied alpha while GPUI interpolates straight alpha, so
            // precompose the translucent start onto the page backdrop to avoid
            // a much stronger mid-gradient tint.
            let alpha = if unlocked || is_unique { 0.20 } else { 0.15 };
            let (angle, stop) = css_linear_gradient(w, h, 150.);
            card.bg(linear_gradient(
                angle,
                linear_color_stop(rgb(C_BG).blend(rcolor.opacity(alpha)), stop(0.0)),
                linear_color_stop(rgb(0x1c1b20), stop(0.75)),
            )
            .color_space(ColorSpace::Oklab))
        };
        if is_unique {
            let size = if full_weapon {
                22.0
            } else if compact_weapon {
                15.0
            } else {
                13.0
            };
            card = card.child(unique_watermark(
                &self.t("unique-watermark"),
                rgb(C_UNIQUE_WATERMARK).opacity(0.22),
                size,
                size * 1.35,
                h,
            ));
        }
        card = card.child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .pb(px(bottom_pad))
                .child(
                    div().w(px(image_w)).h(px(image_h)).child(
                        img(self.asset_image(&item.image))
                            .size_full()
                            .aspect_ratio(image_w / image_h)
                            .object_fit(ObjectFit::Contain)
                            .opacity(image_opacity),
                    ),
                ),
        );

        if is_default {
            card = card.child(div().absolute().inset_0().bg(rgba(0x06070847))).child(
                div().absolute().inset_0().child(
                    img(self.pattern_image(if full_weapon {
                        "hatch_wide.png"
                    } else if compact_weapon {
                        "hatch_compact.png"
                    } else {
                        "hatch_small.png"
                    }))
                    .size_full()
                    .object_fit(ObjectFit::Fill),
                ),
            );
        }

        if !is_default && checkbox_tiers.len() > 1 {
            // Multi-tier items get a segmented strip so each rarity has its own
            // equal-width segment.
            card = card.child(
                div().absolute().top_0().left_0().right_0().h(px(3.)).flex().children(
                    checkbox_tiers
                        .iter()
                        .map(|tier| div().h_full().flex_1().bg(rarity_color(tier)).into_any_element()),
                ),
            );
        }

        if !is_default {
            // Each check / X badge is its own hit target: clicking a tier badge
            // toggles that schema without selecting the card. Multi-tier badges
            // sit in an equal-width column under their matching top stripe.
            let multi = checkbox_tiers.len() > 1;
            let mut badges = if multi {
                div().absolute().top(px(3.)).left_0().right_0().flex()
            } else {
                div().absolute().top(px(2.)).right(px(2.)).flex()
            };
            for tier in checkbox_tiers.iter() {
                let badge_id = item.id.clone();
                let badge_id_key = item.id.clone();
                let tier_owned = tier.to_string();
                let tier_owned_key = tier.to_string();
                let tier_label = format!("{} {}", name, self.locale.rarity(tier));
                let tier_is_unlocked = tier_unlocked(item, tier, &self.unlocked);
                let badge_size = if multi {
                    if weapon_card { 20. } else { 18. }
                } else if weapon_card {
                    24.
                } else {
                    22.
                };
                let badge = div()
                    .id(format!("status-toggle-{}-{}", item.id, tier))
                    .role(Role::CheckBox)
                    .aria_label(tier_label)
                    .aria_toggled(if tier_is_unlocked {
                        Toggled::True
                    } else {
                        Toggled::False
                    })
                    .tab_index(0)
                    .p(px(if multi { 2. } else { 4. }))
                    .rounded(px(3.))
                    .cursor_pointer()
                    .hover(|style| style.bg(rgba(0xffffff24)))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        cx.stop_propagation();
                        let tier = multi.then_some(tier_owned.as_str());
                        this.toggle_item_tier(&badge_id, tier, cx);
                        window.focus(&this.focus_handle, cx);
                    }))
                    .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                        if !is_activation_key(event) {
                            return;
                        }
                        cx.stop_propagation();
                        let tier = multi.then_some(tier_owned_key.as_str());
                        this.toggle_item_tier(&badge_id_key, tier, cx);
                        window.focus(&this.focus_handle, cx);
                    }))
                    .child(status_badge(tier_is_unlocked, tier, badge_size));
                if multi {
                    badges = badges.child(div().flex_1().flex().justify_center().child(badge));
                } else {
                    badges = badges.child(badge);
                }
            }
            card = card.child(badges);
        }

        // Keep long single words such as COUNTERATTACK on one line.
        let longest_word = name
            .split_whitespace()
            .map(|word| word.chars().count())
            .max()
            .unwrap_or(0);
        let name_size = if full_weapon {
            15.0
        } else if compact_weapon {
            11.0
        } else if longest_word >= 16 {
            6.2
        } else if longest_word >= 14 {
            6.8
        } else if longest_word >= 12 {
            7.3
        } else if longest_word >= 11 {
            7.9
        } else {
            8.6
        };
        let name_line = if full_weapon {
            18.0
        } else if compact_weapon {
            14.0
        } else {
            11.0
        };
        let (label_left, label_bottom, label_inset, label_px, label_py) = if full_weapon {
            (8.0, 8.0, 16.0, 9.0, 5.0)
        } else if compact_weapon {
            // Wide enough for FLAMETHROWER on one line at 11px, so names only
            // soft-wrap at spaces.
            (4.0, 6.0, 8.0, 4.0, 5.0)
        } else {
            (4.0, 5.0, 8.0, 5.0, 4.0)
        };
        let name_color = if is_default {
            0xa8a294
        } else if unlocked || is_unique {
            0xefeee9
        } else {
            0xa9adb6
        };
        let eye_size = if full_weapon {
            22.0
        } else if compact_weapon {
            16.0
        } else {
            18.0
        };
        let label_max_w = if is_tracked {
            (w - label_inset - eye_size - 5.0).max(40.0)
        } else {
            w - label_inset
        };
        let mut label = div().absolute().bottom(px(label_bottom)).max_w(px(label_max_w));
        label = if is_tracked {
            label.right(px(label_left))
        } else {
            label.left(px(label_left))
        };
        let mut label = label
            .px(px(label_px))
            .py(px(label_py))
            .rounded(px(1.))
            .bg(rgba(0x08090bf2))
            .border_1()
            .border_color(rgba(0xffffff12))
            .font_family(FONT_LABEL)
            .text_size(px(name_size))
            .line_height(px(name_line))
            .text_color(rgb(name_color))
            .child(name.to_uppercase());
        if is_default {
            label = label.child(
                div()
                    .mt(px(2.))
                    .font_family(FONT_LABEL)
                    .text_size(px(if full_weapon {
                        8.5
                    } else if compact_weapon {
                        7.0
                    } else {
                        6.6
                    }))
                    .line_height(px(if full_weapon {
                        10.0
                    } else if compact_weapon {
                        9.0
                    } else {
                        8.5
                    }))
                    .text_color(rgb(C_BEIGE))
                    .child(self.t("card-available-by-default")),
            );
        }
        card = card.child(label);
        if is_tracked {
            card = card.child(
                div()
                    .absolute()
                    .left(px(label_left))
                    .bottom(px(label_bottom))
                    .size(px(eye_size))
                    .rounded(px(1.))
                    .bg(rgb(C_LIME))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        Icon::new(IconName::Eye)
                            .size(px(eye_size * 0.72))
                            .text_color(rgb(0x0b0d07)),
                    ),
            );
        }

        let id = item.id.clone();
        let id_key = item.id.clone();
        card.on_click(cx.listener(move |this, _, window, cx| {
            window.focus(&this.focus_handle, cx);
            this.select_item(&id, cx);
        }))
        .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
            if is_activation_key(event) {
                cx.stop_propagation();
                window.focus(&this.focus_handle, cx);
                this.select_item(&id_key, cx);
            }
        }))
        .into_any_element()
    }
}
