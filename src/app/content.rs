use crate::model::*;
use crate::ui::*;
use gpui_kit::component::Icon;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use std::collections::BTreeSet;

impl super::AppView {
    pub(super) fn group_header(&self, label: &str, indices: &[usize]) -> AnyElement {
        let stats = stats_for(indices.iter().map(|&i| &self.items[i]), &self.unlocked);
        let count_text = if label == "STANDARD IMPLANTS" && indices.is_empty() {
            "IN ARMOURY ROTATION".to_string()
        } else if stats.trackable == 0 {
            format!("{} ITEMS · ALL DEFAULT", stats.total)
        } else {
            format!(
                "{} / {} UNLOCKED · {} {}",
                stats.unlocked,
                stats.trackable,
                stats.total,
                if stats.total == 1 { "ITEM" } else { "ITEMS" }
            )
        };
        div()
            .flex()
            .items_end()
            .justify_between()
            .w_full()
            .mb(px(10.))
            .child(section_title(label, 13.))
            .child(
                div()
                    .font_family(FONT_BODY)
                    .text_size(px(10.5))
                    .line_height(px(14.))
                    .text_color(rgb(C_DIM))
                    .child(count_text),
            )
            .into_any_element()
    }

    pub(super) fn render_content(&self, cx: &mut Context<Self>) -> AnyElement {
        let searching = self.searching();
        let results = if searching {
            filter_items(&self.items, &self.query)
        } else {
            Vec::new()
        };
        let active_category = self.active_category;

        // Group visible items by section while preserving dataset order.
        let mut groups: Vec<(String, Vec<usize>)> = Vec::new();
        let visible: Vec<usize> = if searching {
            results.clone()
        } else {
            self.items
                .iter()
                .enumerate()
                .filter(|(_, item)| category_of(item) == active_category)
                .map(|(index, _)| index)
                .collect()
        };
        for index in &visible {
            let item = &self.items[*index];
            let label = if searching {
                format!("{}  /  {}", category_of(item).label(), item.section)
            } else {
                item.section.to_string()
            };
            match groups.last_mut() {
                Some((last_label, indices)) if *last_label == label => indices.push(*index),
                _ => groups.push((label, vec![*index])),
            }
        }

        if !searching && active_category == Category::Implants {
            // The Armory rotates a common-quality implant pool; the section
            // itself is three placeholder slots, not fixed items.
            groups.insert(0, ("STANDARD IMPLANTS".to_string(), Vec::new()));
        }

        let (title, meta_text) = if searching {
            let categories: BTreeSet<&str> = results
                .iter()
                .map(|&i| category_of(&self.items[i]).slug())
                .collect();
            (
                "SEARCH RESULTS".to_string(),
                format!(
                    "{} {} ACROSS {} {}",
                    results.len(),
                    if results.len() == 1 {
                        "MATCH"
                    } else {
                        "MATCHES"
                    },
                    categories.len(),
                    if categories.len() == 1 {
                        "CATEGORY"
                    } else {
                        "CATEGORIES"
                    }
                ),
            )
        } else {
            let stats = self.category_stats(active_category);
            let meta = if active_category.is_empty_category() {
                "NO SCHEMAS TRACKED".to_string()
            } else {
                format!("{} / {} UNLOCKED", stats.unlocked, stats.trackable)
            };
            (active_category.label().to_string(), meta)
        };

        let mut scroll_body = div()
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_y_scrollbar()
            .id(format!("armory-scroll-{}", self.scroll_generation))
            .pr(px(10.))
            .pb(px(18.));

        if searching && results.is_empty() {
            scroll_body = scroll_body.child(self.empty_state(
                "NO ITEMS FOUND",
                &format!(
                    "Nothing in the Armory matches “{}”. Try an item name, slot, rarity, category or key region.",
                    self.query.trim()
                ),
                Some("CLEAR SEARCH"),
                cx,
            ));
        } else if !searching && active_category.is_empty_category() {
            let (heading, copy) = match active_category {
                Category::Salvage => (
                    "NO SCHEMAS IN SALVAGE",
                    "Salvage is not unlocked through schemas, so there is nothing to check off here. The Armory keeps Salvage under its own tab for upgrades and bartering.",
                ),
                _ => (
                    "NO SCHEMAS IN C.A.R.R.I.",
                    "C.A.R.R.I. event rewards are not tracked by schemas. This tab mirrors the Armory navigation and stays empty until event unlocks exist.",
                ),
            };
            scroll_body = scroll_body.child(self.empty_state(heading, copy, None, cx));
        } else {
            for (group_index, (label, indices)) in groups.iter().enumerate() {
                let weapon_group = !searching
                    && indices
                        .iter()
                        .any(|&index| self.items[index].kind.as_str() == "weapon");
                let card_grid = if label == "STANDARD IMPLANTS" && indices.is_empty() {
                    let placeholders = (0..3).map(|_| {
                        div()
                            .relative()
                            .w(px(118.))
                            .h(px(114.))
                            .flex_shrink_0()
                            .rounded(px(2.))
                            .border_1()
                            .border_color(rgb(0x23262b))
                            .bg(rgb(0x0e0f11))
                            .overflow_hidden()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                div().absolute().inset_0().child(
                                    img(self.pattern_image("hatch_small.png"))
                                        .size_full()
                                        .object_fit(ObjectFit::Fill),
                                ),
                            )
                            .child(
                                div()
                                    .px(px(6.))
                                    .py(px(3.))
                                    .rounded(px(1.))
                                    .bg(rgba(0x08090bf2))
                                    .border_1()
                                    .border_color(rgba(0xffffff12))
                                    .font_family(FONT_LABEL)
                                    .text_size(px(8.))
                                    .line_height(px(10.))
                                    .text_color(rgb(C_MUTED))
                                    .child("ROTATION ITEM"),
                            )
                            .into_any_element()
                    });
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(8.))
                        .w_full()
                        .children(placeholders)
                        .into_any_element()
                } else if weapon_group {
                    // Armory weapon grid: big tiles first, then compact weapons
                    // (and standard chips) start on a fresh row below.
                    let mut big = Vec::new();
                    let mut small = Vec::new();
                    for &index in indices {
                        let is_weapon = self.items[index].kind.as_str() == "weapon";
                        let compact = is_weapon && is_compact_weapon(&self.items[index].name);
                        if is_weapon && !compact {
                            big.push(self.card(index, true, false, cx));
                        } else {
                            small.push(self.card(index, false, compact, cx));
                        }
                    }
                    let mut column = div().w_full().flex().flex_col().gap(px(10.));
                    if !big.is_empty() {
                        column = column
                            .child(div().flex().flex_wrap().gap(px(10.)).w_full().children(big));
                    }
                    if !small.is_empty() {
                        column = column.child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap(px(10.))
                                .w_full()
                                .children(small),
                        );
                    }
                    column.into_any_element()
                } else {
                    let cards = indices
                        .iter()
                        .map(|&index| self.card(index, false, false, cx));
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(8.))
                        .w_full()
                        .children(cards)
                        .into_any_element()
                };
                scroll_body = scroll_body.child(
                    div()
                        .w_full()
                        .mb(px(22.))
                        .when(
                            !(!searching && group_index == 0 && label == &title),
                            |this| this.child(self.group_header(label, indices)),
                        )
                        .child(card_grid),
                );
            }
        }

        div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .h_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_end()
                    .justify_between()
                    .w_full()
                    .mb(px(16.))
                    .child(
                        div()
                            .font_family(FONT_LABEL)
                            .text_size(px(16.))
                            .line_height(px(20.))
                            .text_color(rgb(C_TEXT))
                            .child(title),
                    )
                    .child(
                        div()
                            .font_family(FONT_NUM)
                            .text_size(px(11.5))
                            .line_height(px(16.))
                            .text_color(rgb(C_DIM))
                            .child(meta_text),
                    ),
            )
            .child(scroll_body)
            .into_any_element()
    }

    pub(super) fn empty_state(
        &self,
        heading: &str,
        copy: &str,
        action: Option<&str>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut panel = div()
            .mt(px(22.))
            .w_full()
            .min_h(px(300.))
            .rounded(px(2.))
            .border_1()
            .border_color(rgb(C_BORDER_SOFT))
            .bg(rgb(0x0f1013))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .px(px(34.))
            .py(px(40.))
            .child(
                Icon::default()
                    .data(ICON_MARK)
                    .size(px(84.))
                    .text_color(rgb(0x2d3138)),
            )
            .child(
                div()
                    .mt(px(16.))
                    .font_family(FONT_LABEL)
                    .text_size(px(15.))
                    .line_height(px(20.))
                    .text_color(rgb(C_TEXT))
                    .child(heading.to_string()),
            )
            .child(
                div()
                    .mt(px(10.))
                    .max_w(px(470.))
                    .text_center()
                    .font_family(FONT_BODY)
                    .text_size(px(12.5))
                    .line_height(px(19.))
                    .text_color(rgb(C_MUTED))
                    .child(copy.to_string()),
            );
        if let Some(label) = action {
            panel = panel.child(
                div()
                    .id("empty-action")
                    .mt(px(18.))
                    .px(px(16.))
                    .h(px(36.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(2.))
                    .bg(rgb(C_LIME))
                    .cursor_pointer()
                    .font_family(FONT_LABEL)
                    .text_size(px(10.5))
                    .text_color(rgb(0x0b0d07))
                    .hover(|style| style.bg(rgb(0xd4ff3f)))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.clear_search(window, cx);
                    }))
                    .child(label.to_string()),
            );
        }
        panel.into_any_element()
    }
}
