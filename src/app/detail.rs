use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Icon, IconName};
use gpui_kit::*;
use smallvec::SmallVec;

use crate::model::*;
use crate::ui::*;

impl super::AppView {
    fn stat_arrow(&self, up: bool) -> AnyElement {
        img(self.asset_image(if up {
            "assets/arrows/stat-up.png"
        } else {
            "assets/arrows/stat-down.png"
        }))
        .size(px(16.))
        .aspect_ratio(1.)
        .object_fit(ObjectFit::Contain)
        .into_any_element()
    }

    fn inline_marker(&self, marker: &str, size: f32) -> Option<AnyElement> {
        let asset = match marker {
            "arrow_up" => "assets/arrows/stat-up.png",
            "arrow_down" => "assets/arrows/stat-down.png",
            "status_toxin" => "assets/icons/status_toxin.png",
            "status_overheat" => "assets/icons/status_overheat.png",
            "status_frost" => "assets/icons/status_frost.png",
            _ => return None,
        };
        Some(
            div()
                .flex_shrink_0()
                .size(px(size))
                .child(
                    img(self.asset_image(asset))
                        .size_full()
                        .aspect_ratio(1.)
                        .object_fit(ObjectFit::Contain),
                )
                .into_any_element(),
        )
    }

    fn rich_text_block(&self, text: &str, size: f32, line_height: f32, color: Rgba) -> AnyElement {
        let mut block = div().w_full().flex().flex_col().gap(px(3.));
        for line in text.split('\n') {
            if line.trim().is_empty() {
                block = block.child(div().h(px(line_height * 0.55)));
                continue;
            }
            let mut row = div()
                .w_full()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(4.))
                .font_family(FONT_BODY)
                .text_size(px(size))
                .line_height(px(line_height))
                .text_color(color);
            let mut rest = line;
            while !rest.is_empty() {
                let Some(open) = rest.find('{') else {
                    for word in rest.split_whitespace() {
                        row = row.child(word.to_string());
                    }
                    break;
                };
                let Some(close) = rest[open..].find('}').map(|offset| open + offset) else {
                    for word in rest.split_whitespace() {
                        row = row.child(word.to_string());
                    }
                    break;
                };
                for word in rest[..open].split_whitespace() {
                    row = row.child(word.to_string());
                }
                let marker = &rest[open + 1..close];
                if let Some(icon) = self.inline_marker(marker, size * 1.3) {
                    row = row.child(icon);
                } else {
                    row = row.child(rest[open..=close].to_string());
                }
                rest = &rest[close + 1..];
            }
            block = block.child(row);
        }
        block.into_any_element()
    }

    fn spawns_section(&self, item: &Item) -> AnyElement {
        let spawns: &[Spawn] = self.spawns.get(item.id.as_str()).map(SmallVec::as_slice).unwrap_or(&[]);
        let spawns_heading = if spawns.is_empty() {
            self.t("detail-spawns-heading")
        } else {
            self.t_args("detail-spawns-heading-count", vec![("count", spawns.len().into())])
        };
        let mut spawns_block = div().mt(px(15.)).pt(px(12.)).w_full().child(
            div()
                .font_family(FONT_LABEL)
                .text_size(px(10.))
                .line_height(px(14.))
                .text_color(rgb(C_DIM))
                .child(spawns_heading),
        );
        if spawns.is_empty() {
            spawns_block = spawns_block.child(
                div()
                    .mt(px(8.))
                    .w_full()
                    .px(px(10.))
                    .py(px(8.))
                    .rounded(px(2.))
                    .border_1()
                    .border_color(rgb(0x24272d))
                    .bg(rgb(0x111317))
                    .child(
                        div()
                            .font_family(FONT_LABEL)
                            .text_size(px(8.6))
                            .line_height(px(12.))
                            .text_color(rgb(C_MUTED))
                            .child(self.t("detail-no-spawn-data")),
                    )
                    .child(
                        div()
                            .mt(px(4.))
                            .font_family(FONT_BODY)
                            .text_size(px(11.))
                            .line_height(px(16.5))
                            .text_color(rgb(C_DIM))
                            .child(self.t("detail-no-spawn-copy")),
                    ),
            );
        } else {
            let rows = spawns.iter().map(|spawn| {
                let mut chips = div().flex().items_center().flex_wrap().gap(px(5.)).child(
                    div()
                        .px(px(6.))
                        .py(px(3.))
                        .rounded(px(2.))
                        .border_1()
                        .border_color(rgb(0x3d5a16))
                        .bg(rgb(0x18220d))
                        .font_family(FONT_LABEL)
                        .text_size(px(8.))
                        .line_height(px(11.))
                        .text_color(rgb(C_LIME))
                        .child(self.locale.spawn_map(spawn.map.as_str()).to_uppercase()),
                );
                if let Some(event) = &spawn.event {
                    chips = chips.child(
                        div()
                            .px(px(6.))
                            .py(px(3.))
                            .rounded(px(2.))
                            .border_1()
                            .border_color(rgb(0x5a3222))
                            .bg(rgb(0x241611))
                            .font_family(FONT_LABEL)
                            .text_size(px(8.))
                            .line_height(px(11.))
                            .text_color(rgb(C_ORANGE))
                            .child(self.locale.spawn_event(event.as_str()).to_uppercase()),
                    );
                }
                if let Some(tier) = &spawn.tier {
                    let color = rarity_color(tier);
                    chips = chips.child(
                        div()
                            .px(px(6.))
                            .py(px(3.))
                            .rounded(px(2.))
                            .border_1()
                            .border_color(color.opacity(0.5))
                            .bg(color.opacity(0.13))
                            .font_family(FONT_LABEL)
                            .text_size(px(8.))
                            .line_height(px(11.))
                            .text_color(color)
                            .child(self.locale.rarity(tier.as_str()).to_uppercase()),
                    );
                }
                let mut row = div()
                    .w_full()
                    .px(px(8.))
                    .py(px(7.))
                    .rounded(px(2.))
                    .border_1()
                    .border_color(rgb(0x24272d))
                    .bg(rgb(0x111317))
                    .flex()
                    .flex_col()
                    .gap(px(5.))
                    .child(chips);
                if let Some(note) = spawn.note.as_ref().filter(|note| !note.trim().is_empty()) {
                    row = row.child(
                        div()
                            .font_family(FONT_BODY)
                            .text_size(px(10.5))
                            .line_height(px(15.5))
                            .text_color(rgb(C_MUTED))
                            .child(self.locale.spawn_note(note.as_str())),
                    );
                }
                row.into_any_element()
            });
            spawns_block = spawns_block.child(div().mt(px(8.)).w_full().flex().flex_col().gap(px(6.)).children(rows));
        }
        spawns_block.into_any_element()
    }

    fn unique_weapon_detail(&self, item: &Item) -> AnyElement {
        let rcolor = rarity_color(item.rarity.as_str());
        let display_name = self.locale.item_name(item);
        let display_description = self.locale.item_description(item);
        let display_type = self.locale.item_type(item);
        let rarity_label = self.locale.rarity(item.rarity.as_str()).to_uppercase();
        let type_line = if display_type.is_empty() {
            rarity_label
        } else {
            format!("{}  -  {}", display_type.to_uppercase(), rarity_label)
        };
        let description = display_description.trim();
        let desc_text = if description.is_empty() {
            self.t("detail-fallback-not-indexed")
        } else {
            description.to_owned()
        };
        let (angle, stop) = css_linear_gradient(super::DETAIL_INNER_W, 152., 125.);
        let surface_dark = rgb(0x08080a);
        let tail = linear_gradient(
            angle,
            linear_color_stop(rcolor.opacity(0.05), stop(0.30)),
            linear_color_stop(rcolor.opacity(0.0), stop(1.0)),
        )
        .color_space(ColorSpace::Oklab);
        let head = linear_gradient(
            angle,
            linear_color_stop(rcolor.opacity(0.10 / 0.95), stop(0.0)),
            linear_color_stop(rcolor.opacity(0.0), stop(0.30)),
        )
        .color_space(ColorSpace::Oklab);
        let preview = div()
            .relative()
            .w_full()
            .h(px(152.))
            .rounded(px(2.))
            .border_1()
            .border_color(rcolor.opacity(0.45))
            .overflow_hidden()
            .bg(surface_dark)
            .flex()
            .items_center()
            .justify_center()
            .child(div().absolute().inset_0().bg(tail))
            .child(div().absolute().inset_0().bg(head))
            .child(unique_watermark(&self.t("unique-watermark"), rgb(C_UNIQUE_WATERMARK).opacity(0.22), 20., 27., 152.))
            .child(
                div().w(px(220.)).h(px(92.)).child(
                    img(self.asset_image(&item.image))
                        .size_full()
                        .aspect_ratio(220. / 92.)
                        .object_fit(ObjectFit::Contain),
                ),
            )
            .child(
                div()
                    .absolute()
                    .top(px(10.))
                    .left(px(10.))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .px(px(7.))
                    .py(px(4.))
                    .rounded(px(2.))
                    .bg(rgba(0x0b0c0ee6))
                    .border_1()
                    .border_color(rcolor.opacity(0.45))
                    .child(div().size(px(7.)).rounded_full().bg(rcolor))
                    .child(
                        div()
                            .font_family(FONT_LABEL)
                            .text_size(px(9.))
                            .line_height(px(11.))
                            .text_color(rcolor)
                            .child(self.locale.rarity(item.rarity.as_str()).to_uppercase()),
                    ),
            );
        let mut view = div()
            .w_full()
            .flex()
            .flex_col()
            .child(preview)
            .child(
                div()
                    .mt(px(12.))
                    .font_family(FONT_LABEL)
                    .text_size(px(18.))
                    .line_height(px(23.))
                    .text_color(rgb(C_TEXT))
                    .child(display_name.to_uppercase()),
            )
            .child(
                div()
                    .mt(px(6.))
                    .font_family(FONT_BODY)
                    .text_size(px(11.5))
                    .line_height(px(17.))
                    .text_color(rgb(C_MUTED))
                    .child(type_line),
            )
            .child(
                div()
                    .mt(px(4.))
                    .font_family(FONT_BODY)
                    .text_size(px(11.))
                    .line_height(px(16.))
                    .text_color(rgb(C_DIM))
                    .child(format!("{}: {}", self.t("detail-base-weapon"), item.base_weapon)),
            )
            .child(
                div()
                    .mt(px(15.))
                    .font_family(FONT_LABEL)
                    .text_size(px(10.))
                    .line_height(px(14.))
                    .text_color(rgb(C_DIM))
                    .child(self.t("detail-description")),
            )
            .child(
                div()
                    .mt(px(7.))
                    .w_full()
                    .font_family(FONT_BODY)
                    .text_size(px(12.5))
                    .line_height(px(18.5))
                    .text_color(rgb(0xc4c7cd))
                    .child(desc_text),
            );
        if !item.installed_mods.is_empty() {
            view = view.child(
                div()
                    .mt(px(15.))
                    .font_family(FONT_LABEL)
                    .text_size(px(10.))
                    .line_height(px(14.))
                    .text_color(rgb(C_DIM))
                    .child(self.t("detail-installed-mods")),
            );
            let mut panel = div()
                .mt(px(7.))
                .w_full()
                .px(px(8.))
                .py(px(8.))
                .rounded(px(2.))
                .border_1()
                .border_color(rgb(0x24272d))
                .bg(rgb(0x111317))
                .flex()
                .flex_col()
                .gap(px(8.));
            for (mod_index, installed) in item.installed_mods.iter().enumerate() {
                let mod_color = rarity_color(installed.rarity.as_str());
                let slot = self.locale.slot(installed.slot.as_str());
                let mod_name = self.locale.unique_mod_name(item.id.as_str(), mod_index, installed);
                let mod_description = self
                    .locale
                    .unique_mod_description(item.id.as_str(), mod_index, installed);
                let trait_name = self
                    .locale
                    .unique_mod_trait_name(item.id.as_str(), mod_index, installed);
                let trait_description =
                    self.locale
                        .unique_mod_trait_description(item.id.as_str(), mod_index, installed);
                let mut content = div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(
                        div()
                            .w_full()
                            .font_family(FONT_BODY)
                            .text_size(px(11.))
                            .line_height(px(15.))
                            .text_color(rgb(0xc4c7cd))
                            .child(mod_name),
                    )
                    .child(
                        div().w_full().flex().items_center().child(
                            div()
                                .flex_shrink_0()
                                .px(px(5.))
                                .py(px(2.))
                                .rounded(px(2.))
                                .border_1()
                                .border_color(mod_color.opacity(0.4))
                                .bg(mod_color.opacity(0.12))
                                .font_family(FONT_LABEL)
                                .text_size(px(8.))
                                .line_height(px(10.))
                                .text_color(mod_color)
                                .child(format!(
                                    "{} // {}",
                                    slot.to_uppercase(),
                                    self.locale.rarity(installed.rarity.as_str()).to_uppercase()
                                )),
                        ),
                    );
                if !mod_description.trim().is_empty() {
                    content = content.child(self.rich_text_block(&mod_description, 10.5, 15., rgb(C_MUTED)));
                }
                if !trait_name.trim().is_empty() {
                    let mut trait_block = div().mt(px(2.)).w_full().flex().flex_col().gap(px(2.)).child(
                        div()
                            .font_family(FONT_BODY)
                            .text_size(px(10.5))
                            .line_height(px(15.))
                            .text_color(rgb(0xb286ff))
                            .child(trait_name),
                    );
                    if !trait_description.trim().is_empty() {
                        trait_block =
                            trait_block.child(self.rich_text_block(&trait_description, 10.5, 15., rgb(0xc4c7cd)));
                    }
                    content = content.child(trait_block);
                }
                let mut row = div().w_full().flex().items_start().gap(px(8.));
                if !installed.image.is_empty() {
                    row = row.child(
                        div()
                            .w(px(38.))
                            .h(px(38.))
                            .flex_shrink_0()
                            .p(px(2.))
                            .rounded(px(2.))
                            .border_1()
                            .border_color(rgb(0x2a2e35))
                            .bg(rgb(0x0c0e11))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                img(self.asset_image(installed.image.as_str()))
                                    .size_full()
                                    .aspect_ratio(1.)
                                    .object_fit(ObjectFit::Contain),
                            ),
                    );
                }
                row = row.child(content);
                panel = panel.child(row);
            }
            view = view.child(panel);
        }
        view = view.child(
            div()
                .mt(px(15.))
                .font_family(FONT_LABEL)
                .text_size(px(10.))
                .line_height(px(14.))
                .text_color(rgb(C_DIM))
                .child(self.t("detail-stat-diff")),
        );
        let mut stat_panel = div()
            .mt(px(7.))
            .w_full()
            .px(px(8.))
            .py(px(8.))
            .rounded(px(2.))
            .border_1()
            .border_color(rgb(0x24272d))
            .bg(rgb(0x111317))
            .flex()
            .flex_col()
            .gap(px(6.));
        if item.stat_diff.is_empty() {
            stat_panel = stat_panel.child(
                div()
                    .font_family(FONT_BODY)
                    .text_size(px(11.))
                    .line_height(px(15.))
                    .text_color(rgb(C_MUTED))
                    .child(self.t("detail-stat-same")),
            );
        } else {
            for stat in &item.stat_diff {
                let diff_color = if stat.up { C_STAT_UP } else { C_STAT_DOWN };
                stat_panel = stat_panel.child(
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .font_family(FONT_BODY)
                                .text_size(px(11.))
                                .line_height(px(15.))
                                .text_color(rgb(0xc4c7cd))
                                .child(self.locale.stat(stat.name.as_str())),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(4.))
                                .child(
                                    div()
                                        .font_family(FONT_NUM)
                                        .text_size(px(11.))
                                        .text_color(rgb(C_DIM))
                                        .child(stat.base.to_string()),
                                )
                                .child(
                                    div()
                                        .font_family(FONT_BODY)
                                        .text_size(px(10.))
                                        .text_color(rgb(C_DIM))
                                        .child("→"),
                                )
                                .child(
                                    div()
                                        .font_family(FONT_NUM)
                                        .text_size(px(12.))
                                        .text_color(rgb(C_TEXT))
                                        .child(stat.value.to_string()),
                                )
                                .child(self.stat_arrow(stat.up))
                                .child(
                                    div()
                                        .font_family(FONT_NUM)
                                        .text_size(px(11.))
                                        .text_color(rgb(diff_color))
                                        .child(stat.diff.to_string()),
                                ),
                        ),
                );
            }
        }
        view = view.child(stat_panel);
        view = view.child(self.spawns_section(item));
        view.into_any_element()
    }

    pub(super) fn detail_view(&self, item: &Item, cx: &mut Context<Self>) -> AnyElement {
        if item.unique_weapon {
            return self.unique_weapon_detail(item);
        }
        let is_default = item.default;
        let unlocked = any_tier_unlocked(item, &self.unlocked);
        let checkbox_tiers = unlock_tiers(item);
        let has_indexed_tiers = !item.schema_tiers.is_empty();
        let mut tier_labels: SmallVec<[&str; 4]> = SmallVec::new();
        if item.kind.as_str() == "implant"
            && item.rarity.as_str() == "Standard"
            && !item.schema_tiers.iter().any(|tier| tier.as_str() == "Standard")
        {
            tier_labels.push(item.rarity.as_str());
        }
        if has_indexed_tiers {
            tier_labels.extend(item.schema_tiers.iter().map(|tier| tier.as_str()));
        } else if tier_labels.is_empty() {
            tier_labels.push(item.rarity.as_str());
        }
        let primary = primary_rarity(item).to_string();
        let primary_label = self.locale.rarity(&primary);
        let rcolor = rarity_color(&primary);
        let display_name = self.locale.item_name(item);
        let display_description = self.locale.item_description(item);
        let display_type = self.locale.item_type(item);
        let display_section = self.locale.section(item.section.as_str());
        let display_kind = self.locale.kind(item.kind.as_str());
        let description = display_description.trim().to_string();
        let fallback_description = if item.schema_indexed {
            self.t("detail-fallback-indexed")
        } else {
            self.t("detail-fallback-not-indexed")
        };
        let desc_text = if description.is_empty() {
            fallback_description
        } else {
            description
        };
        let type_line = if item.type_text.trim().is_empty() {
            format!("{}  ·  {}", display_section, display_kind.to_uppercase())
        } else if item.section == item.type_text.to_uppercase() {
            display_type.to_uppercase()
        } else {
            format!("{}  ·  {}", display_type.to_uppercase(), display_section)
        };

        // Preview card.
        let mut preview = div()
            .relative()
            .w_full()
            .h(px(152.))
            .rounded(px(2.))
            .border_1()
            .border_color(if is_default {
                rgb(0x4a463b)
            } else {
                rcolor.opacity(0.45)
            })
            .overflow_hidden()
            .flex()
            .items_center()
            .justify_center();
        preview = if is_default {
            preview.bg(rgb(0x15140f))
        } else {
            // rhea.sarl detail wash: `linear-gradient(125deg in oklab,
            // rarity/15 0%, rarity/5 30%, transparent 100%)` over surface-dark.
            // GPUI has 2-stop gradients, so layer two: a 5% -> 0 tail over
            // 30-100%, and a head over 0-30% that compositing over the 5% tail
            // turns into rarity/15 at the start.
            let (angle, stop) = css_linear_gradient(super::DETAIL_INNER_W, 152., 125.);
            let surface_dark = rgb(0x08080a);
            let tail = linear_gradient(
                angle,
                linear_color_stop(rcolor.opacity(0.05), stop(0.30)),
                linear_color_stop(rcolor.opacity(0.0), stop(1.0)),
            )
            .color_space(ColorSpace::Oklab);
            let head = linear_gradient(
                angle,
                linear_color_stop(rcolor.opacity(0.10 / 0.95), stop(0.0)),
                linear_color_stop(rcolor.opacity(0.0), stop(0.30)),
            )
            .color_space(ColorSpace::Oklab);
            preview
                .bg(surface_dark)
                .child(div().absolute().inset_0().bg(tail))
                .child(div().absolute().inset_0().bg(head))
        };
        let (preview_w, preview_h) = if item.kind.as_str() == "weapon" {
            (220.0, 92.0)
        } else {
            (150.0, 116.0)
        };
        preview = preview.child(
            div().w(px(preview_w)).h(px(preview_h)).child(
                img(self.asset_image(&item.image))
                    .size_full()
                    .aspect_ratio(preview_w / preview_h)
                    .object_fit(ObjectFit::Contain)
                    .opacity(if is_default {
                        0.36
                    } else if unlocked {
                        1.0
                    } else {
                        0.70
                    }),
            ),
        );
        if is_default {
            preview = preview.child(div().absolute().inset_0().bg(rgba(0x06070855))).child(
                div().absolute().inset_0().child(
                    img(self.pattern_image("hatch_detail.png"))
                        .size_full()
                        .object_fit(ObjectFit::Fill),
                ),
            );
        }
        if !is_default && checkbox_tiers.len() > 1 {
            preview = preview.child(
                div().absolute().top_0().left_0().right_0().h(px(3.)).flex().children(
                    checkbox_tiers
                        .iter()
                        .map(|tier| div().h_full().flex_1().bg(rarity_color(tier)).into_any_element()),
                ),
            );
        }
        preview = preview.child(
            div()
                .absolute()
                .top(px(10.))
                .left(px(10.))
                .flex()
                .items_center()
                .gap(px(6.))
                .px(px(7.))
                .py(px(4.))
                .rounded(px(2.))
                .bg(rgba(0x0b0c0ee6))
                .border_1()
                .border_color(rcolor.opacity(0.45))
                .child(div().size(px(7.)).rounded_full().bg(rcolor))
                .child(
                    div()
                        .font_family(FONT_LABEL)
                        .text_size(px(9.))
                        .line_height(px(11.))
                        .text_color(rcolor)
                        .child(primary_label.to_uppercase()),
                ),
        );
        if !is_default {
            let multi = checkbox_tiers.len() > 1;
            let mut preview_badges = div().absolute().top(px(10.)).right(px(10.)).flex().gap(px(4.));
            for tier in checkbox_tiers.iter() {
                let tier_is_unlocked = tier_unlocked(item, tier, &self.unlocked);
                preview_badges =
                    preview_badges.child(status_badge(tier_is_unlocked, tier, if multi { 20. } else { 24. }));
            }
            preview = preview.child(preview_badges);
        }

        // Status callout.
        let unlocked_tiers = checkbox_tiers
            .iter()
            .filter(|tier| tier_unlocked(item, tier, &self.unlocked))
            .count();
        let tier_count = checkbox_tiers.len();
        let (status_title, status_copy, status_bg, status_border, status_fg): (String, String, u32, u32, u32) =
            if is_default {
                (
                    self.t("detail-status-default-title"),
                    self.t("detail-status-default-copy"),
                    0x191710,
                    0x514a3a,
                    C_BEIGE,
                )
            } else if tier_count > 1 && unlocked_tiers == tier_count {
                (
                    self.t("detail-status-all-unlocked-title"),
                    self.t_args("detail-status-all-unlocked-copy", vec![("count", tier_count.into())]),
                    0x121a0c,
                    0x3d5a16,
                    C_LIME,
                )
            } else if tier_count > 1 && unlocked_tiers == 0 {
                (
                    self.t("detail-status-missing-title"),
                    self.t("detail-status-missing-multi-copy"),
                    0x1b1112,
                    0x5c2529,
                    0xff7a7c,
                )
            } else if tier_count > 1 {
                (
                    self.t_args(
                        "detail-status-partial-title",
                        vec![("unlocked", unlocked_tiers.into()), ("count", tier_count.into())],
                    ),
                    self.t("detail-status-partial-copy"),
                    0x141712,
                    0x3d4a1c,
                    C_LIME,
                )
            } else if unlocked {
                (
                    self.t("detail-status-unlocked-title"),
                    self.t("detail-status-unlocked-copy"),
                    0x121a0c,
                    0x3d5a16,
                    C_LIME,
                )
            } else {
                (
                    self.t("detail-status-missing-title"),
                    self.t("detail-status-missing-single-copy"),
                    0x1b1112,
                    0x5c2529,
                    0xff7a7c,
                )
            };
        let status_icon = if is_default {
            Icon::default()
                .data(ICON_MARK)
                .size(px(22.))
                .text_color(rgb(C_BEIGE))
                .into_any_element()
        } else {
            status_badge(unlocked, primary_rarity(item), 22.)
        };

        let mut view = div()
            .w_full()
            .flex()
            .flex_col()
            .child(preview)
            .child(
                div()
                    .mt(px(12.))
                    .font_family(FONT_LABEL)
                    .text_size(px(18.))
                    .line_height(px(23.))
                    .text_color(rgb(C_TEXT))
                    .child(display_name.to_uppercase()),
            )
            .child(
                div()
                    .mt(px(6.))
                    .font_family(FONT_BODY)
                    .text_size(px(11.5))
                    .line_height(px(17.))
                    .text_color(rgb(C_MUTED))
                    .child(type_line),
            )
            .child(
                div()
                    .mt(px(12.))
                    .p(px(12.))
                    .w_full()
                    .rounded(px(2.))
                    .border_1()
                    .border_color(rgb(status_border))
                    .bg(rgb(status_bg))
                    .flex()
                    .items_start()
                    .gap(px(10.))
                    .child(status_icon)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .font_family(FONT_LABEL)
                                    .text_size(px(10.5))
                                    .line_height(px(14.))
                                    .text_color(rgb(status_fg))
                                    .child(status_title),
                            )
                            .child(
                                div()
                                    .mt(px(4.))
                                    .font_family(FONT_BODY)
                                    .text_size(px(11.5))
                                    .line_height(px(17.))
                                    .text_color(rgb(C_MUTED))
                                    .child(status_copy),
                            ),
                    ),
            );

        if item.kind.as_str() == "implant" && item.rarity.as_str() == "Standard" {
            // Standard (common) implants rotate through the Armory pool, so
            // they stay markable while showing a disabled rotation notice.
            view = view.child(
                div()
                    .mt(px(10.))
                    .w_full()
                    .h(px(34.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(2.))
                    .border_1()
                    .border_color(rgb(0x2c3037))
                    .bg(rgb(0x14161a))
                    .font_family(FONT_LABEL)
                    .text_size(px(9.5))
                    .text_color(rgb(C_DIM))
                    .child(self.t("detail-rotation-notice")),
            );
        }

        if !is_default {
            if checkbox_tiers.len() > 1 {
                let mut buttons = div().mt(px(10.)).w_full().flex().flex_col().gap(px(6.));
                for tier in checkbox_tiers.iter() {
                    let id = item.id.clone();
                    let id_key = item.id.clone();
                    let tier_owned = tier.to_string();
                    let tier_owned_key = tier.to_string();
                    let tier_is_unlocked = tier_unlocked(item, tier, &self.unlocked);
                    let rcolor = rarity_color(tier);
                    let tier_label = self.locale.rarity(tier).to_uppercase();
                    let label = if tier_is_unlocked {
                        self.t_args("detail-mark-missing-tier", vec![("tier", tier_label.into())])
                    } else {
                        self.t_args("detail-mark-unlocked-tier", vec![("tier", tier_label.into())])
                    };
                    let accessible_label = label.clone();
                    let icon = if tier_is_unlocked {
                        IconName::Close
                    } else {
                        IconName::Check
                    };
                    let mut button = div()
                        .id(format!("featured-toggle-{}-{tier}", item.id))
                        .role(Role::Button)
                        .aria_label(accessible_label)
                        .aria_toggled(if tier_is_unlocked {
                            Toggled::True
                        } else {
                            Toggled::False
                        })
                        .tab_index(0)
                        .w_full()
                        .h(px(36.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(8.))
                        .rounded(px(2.))
                        .border_1()
                        .cursor_pointer();
                    button = if tier_is_unlocked {
                        button
                            .bg(rgb(0x17191d))
                            .border_color(rcolor)
                            .text_color(rgb(C_TEXT))
                            .hover(|style| style.bg(rgb(0x202329)).border_color(rgb(0x555a64)))
                    } else {
                        button
                            .bg(rcolor)
                            .border_color(rcolor)
                            .text_color(rgb(0x0b0d07))
                            .hover(|style| style.border_color(rgb(0xf1eee7)))
                    };
                    buttons = buttons.child(
                        button
                            .font_family(FONT_LABEL)
                            .text_size(px(9.2))
                            .child(Icon::new(icon).size(px(14.)).text_color(if tier_is_unlocked {
                                rgb(C_TEXT)
                            } else {
                                rgb(0x0b0d07)
                            }))
                            .child(label)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                window.focus(&this.focus_handle, cx);
                                this.toggle_selected(&id, Some(&tier_owned), cx);
                            }))
                            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                                if !is_activation_key(event) {
                                    return;
                                }
                                cx.stop_propagation();
                                window.focus(&this.focus_handle, cx);
                                this.toggle_selected(&id_key, Some(&tier_owned_key), cx);
                            })),
                    );
                }
                view = view.child(buttons);
            } else {
                let id = item.id.clone();
                let id_key = item.id.clone();
                let label = if unlocked {
                    self.t("detail-mark-missing")
                } else {
                    self.t("detail-mark-unlocked")
                };
                let accessible_label = label.clone();
                let icon = if unlocked { IconName::Close } else { IconName::Check };
                let mut button = div()
                    .id("featured-toggle")
                    .role(Role::Button)
                    .aria_label(accessible_label)
                    .aria_toggled(if unlocked { Toggled::True } else { Toggled::False })
                    .tab_index(0)
                    .mt(px(10.))
                    .w_full()
                    .h(px(40.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(8.))
                    .rounded(px(2.))
                    .border_1()
                    .cursor_pointer();
                button = if unlocked {
                    button
                        .bg(rgb(0x17191d))
                        .border_color(rgb(0x383c44))
                        .text_color(rgb(C_TEXT))
                        .hover(|style| style.bg(rgb(0x202329)).border_color(rgb(0x555a64)))
                } else {
                    button
                        .bg(rgb(C_LIME))
                        .border_color(rgb(C_LIME))
                        .text_color(rgb(0x0b0d07))
                        .hover(|style| style.bg(rgb(0xd5ff3f)).border_color(rgb(0xd5ff3f)))
                };
                view = view.child(
                    button
                        .font_family(FONT_LABEL)
                        .text_size(px(10.5))
                        .child(Icon::new(icon).size(px(15.)).text_color(if unlocked {
                            rgb(C_TEXT)
                        } else {
                            rgb(0x0b0d07)
                        }))
                        .child(label)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            window.focus(&this.focus_handle, cx);
                            this.toggle_selected(&id, None, cx);
                        }))
                        .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                            if is_activation_key(event) {
                                cx.stop_propagation();
                                window.focus(&this.focus_handle, cx);
                                this.toggle_selected(&id_key, None, cx);
                            }
                        })),
                );
            }
        } else {
            view = view.child(
                div()
                    .mt(px(10.))
                    .w_full()
                    .h(px(40.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(8.))
                    .rounded(px(2.))
                    .border_1()
                    .border_color(rgb(0x3b372d))
                    .bg(rgb(0x151410))
                    .font_family(FONT_LABEL)
                    .text_size(px(9.5))
                    .text_color(rgb(C_BEIGE))
                    .child(self.t("detail-no-schema-required")),
            );
        }

        // Description.
        view = view.child(
            div()
                .mt(px(15.))
                .font_family(FONT_LABEL)
                .text_size(px(10.))
                .line_height(px(14.))
                .text_color(rgb(C_DIM))
                .child(self.t("detail-description")),
        );
        let mut description_block = div()
            .mt(px(7.))
            .w_full()
            .flex()
            .flex_col()
            .gap(px(4.))
            .font_family(FONT_BODY)
            .text_size(px(12.5))
            .line_height(px(18.5))
            .text_color(rgb(0xc4c7cd));
        if item.description_arrows.is_empty() {
            description_block = description_block.child(desc_text);
        } else {
            for (index, line) in desc_text.lines().enumerate() {
                let arrow = item
                    .description_arrows
                    .get(index)
                    .map(|arrow| arrow.as_str())
                    .unwrap_or("");
                let mut row = div().w_full().flex().items_start().gap(px(6.));
                if matches!(arrow, "up" | "down") {
                    row = row.child(div().mt(px(1.)).child(self.stat_arrow(arrow == "up")));
                }
                row = row.child(div().flex_1().min_w_0().child(line.trim_start().to_string()));
                description_block = description_block.child(row);
            }
        }
        view = view.child(description_block);

        let trait_name = self.locale.item_trait_name(item);
        if !trait_name.is_empty() {
            let trait_description = self.locale.item_trait_description(item);
            view = view.child(
                div()
                    .mt(px(14.))
                    .w_full()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .font_family(FONT_LABEL)
                            .text_size(px(10.5))
                            .line_height(px(15.))
                            .text_color(rgb(0xb286ff))
                            .child(trait_name),
                    )
                    .child(
                        div()
                            .mt(px(4.))
                            .w_full()
                            .font_family(FONT_BODY)
                            .text_size(px(12.5))
                            .line_height(px(18.5))
                            .text_color(rgb(0xc4c7cd))
                            .child(trait_description),
                    ),
            );
        }

        // Stats: numeric values for implants, arrows for mod/chip ratings,
        // and effects with solid values or arrows (data/stats.json).
        if let Some(tiers) = self.stats.get(item.id.as_str()) {
            let rows = stat_rows(tiers);
            let effects = effect_rows(tiers);
            if !rows.is_empty() || !effects.is_empty() {
                view = view.child(
                    div()
                        .mt(px(15.))
                        .font_family(FONT_LABEL)
                        .text_size(px(10.))
                        .line_height(px(14.))
                        .text_color(rgb(C_DIM))
                        .child(self.t("detail-stats")),
                );
                let mut panel = div()
                    .mt(px(7.))
                    .w_full()
                    .px(px(8.))
                    .py(px(8.))
                    .rounded(px(2.))
                    .border_1()
                    .border_color(rgb(0x24272d))
                    .bg(rgb(0x111317))
                    .flex()
                    .flex_col()
                    .gap(px(6.));
                let arrows_only = item.kind.as_str() != "implant";
                for row in rows {
                    let mut values = div().flex().items_center().gap(px(3.));
                    if arrows_only {
                        let ups: SmallVec<[bool; 5]> = row.values.iter().map(|(_, value)| *value >= 0).collect();
                        let same = ups.iter().all(|up| *up == ups[0]);
                        if same {
                            values = values.child(self.stat_arrow(ups[0]));
                        } else {
                            for (index, up) in ups.into_iter().enumerate() {
                                if index > 0 {
                                    values = values.child(stat_separator());
                                }
                                values = values.child(self.stat_arrow(up));
                            }
                        }
                    } else {
                        for (index, (tier, value)) in row.values.iter().enumerate() {
                            if index > 0 {
                                values = values.child(stat_separator());
                            }
                            let text = if *value > 0 {
                                format!("+{value}")
                            } else {
                                value.to_string()
                            };
                            values = values.child(
                                div()
                                    .font_family(FONT_NUM)
                                    .text_size(px(12.))
                                    .line_height(px(16.))
                                    .text_color(rarity_color(tier.as_str()))
                                    .child(text),
                            );
                        }
                    }
                    panel = panel.child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(8.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .font_family(FONT_BODY)
                                    .text_size(px(11.))
                                    .line_height(px(15.))
                                    .text_color(rgb(0xc4c7cd))
                                    .child(self.locale.stat(row.name.as_str())),
                            )
                            .child(values),
                    );
                }
                for row in effects {
                    let mut values = div().flex().items_center().gap(px(3.));
                    for (index, effect) in row.values.iter().enumerate() {
                        if index > 0 {
                            values = values.child(stat_separator());
                        }
                        let amount = effect.amount.as_str();
                        if effect_is_solid(amount) {
                            let color = match effect.polarity.as_deref() {
                                Some("up") => rgb(C_STAT_UP),
                                Some("down") => rgb(C_STAT_DOWN),
                                _ => rgb(C_TEXT),
                            };
                            values = values.child(
                                div()
                                    .font_family(FONT_NUM)
                                    .text_size(px(12.))
                                    .line_height(px(16.))
                                    .text_color(color)
                                    .child(amount.to_string()),
                            );
                        } else {
                            values = values.child(self.stat_arrow(effect_is_up(effect.polarity.as_deref(), amount)));
                        }
                    }
                    panel = panel.child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(8.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .font_family(FONT_BODY)
                                    .text_size(px(11.))
                                    .line_height(px(15.))
                                    .text_color(rgb(0xc4c7cd))
                                    .child(self.locale.stat(row.label.as_str())),
                            )
                            .child(values),
                    );
                }
                view = view.child(panel);
            }
        }

        // Schema tiers with Armory prices.
        let tiers_heading = if is_default && !has_indexed_tiers {
            self.t("detail-tiers-none-default")
        } else if is_default {
            self.t("detail-tiers-indexed-default")
        } else if !has_indexed_tiers {
            self.t("detail-tiers-not-indexed")
        } else {
            self.t("detail-tiers-heading")
        };
        let tiers_copy = if is_default && !has_indexed_tiers {
            self.t("detail-tiers-copy-none-default")
        } else if is_default {
            self.t("detail-tiers-copy-indexed-default")
        } else if !has_indexed_tiers {
            self.t("detail-tiers-copy-not-indexed")
        } else {
            self.t("detail-tiers-copy-indexed")
        };
        view = view.child(
            div()
                .mt(px(15.))
                .pt(px(12.))
                .w_full()
                .child(
                    div()
                        .font_family(FONT_LABEL)
                        .text_size(px(10.))
                        .line_height(px(14.))
                        .text_color(rgb(C_DIM))
                        .child(tiers_heading),
                )
                .child(
                    div()
                        .mt(px(8.))
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .children(tier_labels.iter().map(|tier| {
                            let c = rarity_color(tier);
                            let mut price_row = div().flex().items_center().gap(px(5.));
                            price_row = match tier_price(item, tier) {
                                Some(Price::Credits(amount)) => price_row
                                    .child(
                                        div()
                                            .font_family(FONT_NUM)
                                            .text_size(px(13.))
                                            .text_color(rgb(C_TEXT))
                                            .child(format_credits(amount)),
                                    )
                                    .child({
                                        let credits_tooltip = self.t("detail-credits-tooltip");
                                        div()
                                            .id(format!("credit-price-{}-{tier}", item.id))
                                            .tooltip(move |window, cx| {
                                                Tooltip::new(credits_tooltip.clone()).build(window, cx)
                                            })
                                            .child(
                                                Icon::default()
                                                    .data(CREDIT_ICON)
                                                    .size(px(16.))
                                                    .text_color(rgb(C_TEXT_SOFT)),
                                            )
                                    }),
                                Some(Price::Salvage { qty, icon }) => price_row
                                    .child(
                                        div()
                                            .font_family(FONT_NUM)
                                            .text_size(px(13.))
                                            .text_color(rgb(C_TEXT))
                                            .child(qty.to_string()),
                                    )
                                    .child({
                                        let salvage_tooltip = self.locale.salvage(icon);
                                        div()
                                            .id(format!("salvage-price-{}-{tier}", item.id))
                                            .tooltip(move |window, cx| {
                                                Tooltip::new(salvage_tooltip.clone()).build(window, cx)
                                            })
                                            .w(px(40.))
                                            .h(px(40.))
                                            .p(px(4.))
                                            .rounded(px(2.))
                                            .border_1()
                                            .border_color(rgb(0x2f3431))
                                            .bg(rgb(0x111412))
                                            .child(
                                                img(self.asset_image(&format!("assets/salvage/{icon}.webp")))
                                                    .size_full()
                                                    .aspect_ratio(1.)
                                                    .object_fit(ObjectFit::Contain),
                                            )
                                    }),
                                None => price_row.child(
                                    div()
                                        .font_family(FONT_NUM)
                                        .text_size(px(11.))
                                        .text_color(rgb(C_DIM))
                                        .child("-"),
                                ),
                            };
                            div()
                                .w_full()
                                .flex()
                                .items_center()
                                .justify_between()
                                .px(px(8.))
                                .py(px(4.))
                                .rounded(px(2.))
                                .border_1()
                                .border_color(c.opacity(0.38))
                                .bg(c.opacity(0.10))
                                .child(
                                    div()
                                        .font_family(FONT_LABEL)
                                        .text_size(px(9.2))
                                        .line_height(px(12.))
                                        .text_color(c)
                                        .child(self.locale.rarity(tier).to_uppercase()),
                                )
                                .child(price_row)
                                .into_any_element()
                        })),
                )
                .child(
                    div()
                        .mt(px(9.))
                        .font_family(FONT_BODY)
                        .text_size(px(11.))
                        .line_height(px(16.5))
                        .text_color(rgb(C_DIM))
                        .child(tiers_copy),
                ),
        );

        view = view.child(self.spawns_section(item));

        view.into_any_element()
    }
}
