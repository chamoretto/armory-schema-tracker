use super::ScrollArea;
use crate::model::*;
use crate::ui::*;
use gpui_kit::component::Icon;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::*;
use std::collections::BTreeSet;

const CARD_W: f32 = 118.0;
const CARD_H: f32 = 114.0;
const CARD_GAP: f32 = 8.0;
const WEAPON_BIG_W: f32 = 300.0;
const COMPACT_WEAPON_W: f32 = 145.0;
const WEAPON_H: f32 = 154.0;
const WEAPON_GAP: f32 = 10.0;
const GROUP_HEADER_H: f32 = 18.0;
const GROUP_HEADER_GAP: f32 = 10.0;
const GROUP_GAP: f32 = 22.0;
const VIRTUAL_OVERSCAN: f32 = 160.0;
/// Fixed horizontal chrome around the content column: root px(28) twice,
/// sidebar 252, featured 316, two 24 px gaps, and the scroll body's right padding.
const CONTENT_CHROME_W: f32 = 28.0 * 2.0 + 24.0 * 2.0 + 252.0 + 316.0 + 10.0;

#[derive(Clone, Copy)]
enum Tile {
    Card { index: usize, full: bool, compact: bool },
    Placeholder,
}

impl Tile {
    fn size(self) -> (f32, f32) {
        match self {
            Tile::Card { full: true, .. } => (WEAPON_BIG_W, WEAPON_H),
            Tile::Card { compact: true, .. } => (COMPACT_WEAPON_W, WEAPON_H),
            _ => (CARD_W, CARD_H),
        }
    }
}

struct PlannedSection {
    rows: Vec<(Vec<Tile>, f32)>,
    gap: f32,
}

/// Greedy flex-wrap row layout matching GPUI's wrap behavior for fixed tiles.
fn plan_rows(tiles: Vec<Tile>, width: f32, gap: f32) -> PlannedSection {
    let mut rows: Vec<(Vec<Tile>, f32)> = Vec::new();
    let mut row: Vec<Tile> = Vec::new();
    let mut row_width = 0.0_f32;
    let mut row_height = 0.0_f32;
    for tile in tiles {
        let (w, h) = tile.size();
        if !row.is_empty() && row_width + gap + w > width + 0.01 {
            rows.push((std::mem::take(&mut row), row_height));
            row_width = 0.0;
            row_height = 0.0;
        }
        row_width = if row.is_empty() { w } else { row_width + gap + w };
        row_height = row_height.max(h);
        row.push(tile);
    }
    if !row.is_empty() {
        rows.push((row, row_height));
    }
    PlannedSection { rows, gap }
}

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
            .h(px(GROUP_HEADER_H))
            .mb(px(GROUP_HEADER_GAP))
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

    pub(super) fn render_content(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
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
            let categories: BTreeSet<&str> = results.iter().map(|&i| category_of(&self.items[i]).slug()).collect();
            (
                "SEARCH RESULTS".to_string(),
                format!(
                    "{} {} ACROSS {} {}",
                    results.len(),
                    if results.len() == 1 { "MATCH" } else { "MATCHES" },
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

        let scroll_handle = self.scrolls[ScrollArea::Content as usize].handle.clone();
        let viewport = window.viewport_size();
        let grid_width = (f32::from(viewport.width) - CONTENT_CHROME_W).max(1.0);
        let scroll_top = -f32::from(scroll_handle.offset().y);
        let visible_top = scroll_top - VIRTUAL_OVERSCAN;
        let visible_bottom = scroll_top + f32::from(viewport.height) + VIRTUAL_OVERSCAN;
        let mut cursor = 0.0_f32;
        let mut scroll_body = div().w_full().flex().flex_col().flex_none().pr(px(10.)).pb(px(18.));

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
                let show_header = !(!searching && group_index == 0 && label == &title);
                let weapon_group =
                    !searching && indices.iter().any(|&index| self.items[index].kind.as_str() == "weapon");
                let sections: Vec<PlannedSection> = if label == "STANDARD IMPLANTS" && indices.is_empty() {
                    vec![plan_rows(vec![Tile::Placeholder; 3], grid_width, CARD_GAP)]
                } else if weapon_group {
                    // Armory weapon grid: big tiles first, then compact weapons
                    // (and standard chips) start on a fresh row below.
                    let mut big = Vec::new();
                    let mut small = Vec::new();
                    for &index in indices {
                        let item = &self.items[index];
                        let is_weapon = item.kind.as_str() == "weapon";
                        let compact = is_weapon && is_compact_weapon(&item.name);
                        if is_weapon && !compact {
                            big.push(Tile::Card {
                                index,
                                full: true,
                                compact: false,
                            });
                        } else {
                            small.push(Tile::Card {
                                index,
                                full: false,
                                compact,
                            });
                        }
                    }
                    let mut sections = Vec::new();
                    if !big.is_empty() {
                        sections.push(plan_rows(big, grid_width, WEAPON_GAP));
                    }
                    if !small.is_empty() {
                        sections.push(plan_rows(small, grid_width, WEAPON_GAP));
                    }
                    sections
                } else {
                    let tiles = indices
                        .iter()
                        .map(|&index| Tile::Card {
                            index,
                            full: false,
                            compact: false,
                        })
                        .collect();
                    vec![plan_rows(tiles, grid_width, CARD_GAP)]
                };
                let section_gap = if sections.len() > 1 { WEAPON_GAP } else { 0.0 };
                let mut y = cursor
                    + if show_header {
                        GROUP_HEADER_H + GROUP_HEADER_GAP
                    } else {
                        0.0
                    };
                let mut section_elements = Vec::with_capacity(sections.len());
                for (section_ix, section) in sections.iter().enumerate() {
                    if section_ix > 0 {
                        y += section_gap;
                    }
                    let mut row_elements = Vec::with_capacity(section.rows.len());
                    let mut row_offset = 0.0_f32;
                    for (row, row_height) in &section.rows {
                        let row_top = y + row_offset;
                        let row_bottom = row_top + row_height;
                        if row_bottom >= visible_top && row_top <= visible_bottom {
                            let cards = row.iter().map(|tile| self.tile_element(*tile, cx));
                            row_elements.push(
                                div()
                                    .flex()
                                    .gap(px(section.gap))
                                    .h(px(*row_height))
                                    .w_full()
                                    .children(cards)
                                    .into_any_element(),
                            );
                        } else {
                            row_elements.push(div().w_full().h(px(*row_height)).into_any_element());
                        }
                        row_offset += row_height + section.gap;
                    }
                    let section_height = if section.rows.is_empty() {
                        0.0
                    } else {
                        row_offset - section.gap
                    };
                    section_elements.push(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(section.gap))
                            .w_full()
                            .children(row_elements)
                            .into_any_element(),
                    );
                    y += section_height;
                }
                let card_grid = div()
                    .flex()
                    .flex_col()
                    .gap(px(section_gap))
                    .w_full()
                    .children(section_elements);
                let mut group = div().w_full().mb(px(GROUP_GAP));
                if show_header {
                    group = group.child(self.group_header(label, indices));
                }
                scroll_body = scroll_body.child(group.child(card_grid));
                cursor = y + GROUP_GAP;
            }
        }

        let scroll_frame = div()
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .child(
                div()
                    .id(format!("armory-scroll-{}", self.scroll_generation))
                    .size_full()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .track_scroll(&scroll_handle)
                    .on_scroll(cx.listener(move |this, event: &ScrollEvent, window, cx| {
                        this.smooth_scroll(ScrollArea::Content, event, window, cx);
                    }))
                    .child(scroll_body),
            )
            .vertical_scrollbar(&scroll_handle);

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
            .child(scroll_frame)
            .into_any_element()
    }

    fn tile_element(&self, tile: Tile, cx: &mut Context<Self>) -> AnyElement {
        match tile {
            Tile::Card { index, full, compact } => self.card(index, full, compact, cx),
            Tile::Placeholder => self.placeholder_card(),
        }
    }

    fn placeholder_card(&self) -> AnyElement {
        div()
            .relative()
            .w(px(CARD_W))
            .h(px(CARD_H))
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
            .child(Icon::default().data(ICON_MARK).size(px(84.)).text_color(rgb(0x2d3138)))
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
