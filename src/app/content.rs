use std::collections::BTreeSet;

use gpui_kit::component::Icon;
use gpui_kit::component::IconName;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::*;

use super::ScrollArea;
use super::cards::{CARD_H, CARD_W, COMPACT_WEAPON_W, WEAPON_BIG_W, WEAPON_H};
use crate::model::*;
use crate::ui::*;

const CARD_GAP: f32 = 8.0;
const WEAPON_GAP: f32 = 10.0;
const GROUP_HEADER_H: f32 = 18.0;
const GROUP_HEADER_GAP: f32 = 10.0;
const GROUP_GAP: f32 = 22.0;
const VIRTUAL_OVERSCAN: f32 = 160.0;
/// Topbar 40, header 102, footer 46, root bottom padding 16, content heading 36.
const CONTENT_CHROME_H: f32 = 40.0 + 102.0 + 46.0 + 16.0 + 36.0;
/// Fixed horizontal chrome around the content column: root px(28) twice,
/// sidebar 252, featured panel, two 24 px gaps, and the scroll body's right padding.
const CONTENT_CHROME_W: f32 = 28.0 * 2.0 + 24.0 * 2.0 + 252.0 + super::FEATURED_W + 10.0;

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

struct VisibleGroup {
    section: String,
    category: Option<Category>,
    indices: Vec<usize>,
    all_indices: Vec<usize>,
}

impl super::AppView {
    pub(super) fn group_header(
        &self,
        section: &str,
        label: &str,
        indices: &[usize],
        group_key: &str,
        collapsed: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let stats = stats_for(indices.iter().map(|&i| &self.items[i]), &self.unlocked);
        let count_text = if section == "STANDARD IMPLANTS" && indices.is_empty() {
            self.t("group-in-rotation")
        } else if section == "UNIQUE WEAPONS" {
            self.t_args("group-unique-meta", vec![("count", stats.total.into())])
        } else if stats.trackable == 0 {
            self.t_args("group-all-default", vec![("count", stats.total.into())])
        } else {
            self.t_args(
                "group-unlocked-meta",
                vec![
                    ("unlocked", stats.unlocked.into()),
                    ("trackable", stats.trackable.into()),
                    ("total", stats.total.into()),
                ],
            )
        };
        let click_key = group_key.to_owned();
        let key_key = group_key.to_owned();
        let aria_label = label.to_owned();
        let label_element = if section == "UNIQUE WEAPONS" {
            div()
                .font_family(FONT_LABEL)
                .text_size(px(13.))
                .line_height(px(13. * 1.35))
                .text_color(rgb(C_TEXT_SOFT))
                .underline()
                .child(label.to_string())
                .into_any_element()
        } else {
            section_title(label, 13.)
        };
        div()
            .id(format!("section-toggle-{group_key}"))
            .role(Role::Button)
            .aria_label(aria_label)
            .aria_expanded(!collapsed)
            .tab_index(0)
            .flex()
            .items_end()
            .justify_between()
            .w_full()
            .h(px(GROUP_HEADER_H))
            .mb(px(GROUP_HEADER_GAP))
            .cursor_pointer()
            .hover(|style| style.opacity(0.82))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.toggle_section(click_key.clone(), window, cx);
            }))
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                if is_activation_key(event) {
                    cx.stop_propagation();
                    this.toggle_section(key_key.clone(), window, cx);
                }
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .child(
                        Icon::new(if collapsed {
                            IconName::ChevronRight
                        } else {
                            IconName::ChevronDown
                        })
                        .size(px(13.))
                        .text_color(rgb(C_DIM)),
                    )
                    .child(label_element),
            )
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
        let all_results = if searching {
            filter_haystacks(&self.search_haystacks, &self.query)
        } else {
            Vec::new()
        };
        let results: Vec<usize> = if searching {
            all_results
                .iter()
                .copied()
                .filter(|&index| self.item_visible(&self.items[index]))
                .collect()
        } else {
            Vec::new()
        };
        let active_category = self.active_category;

        // Group visible items by section while preserving dataset order.
        let mut groups: Vec<VisibleGroup> = Vec::new();
        let source: Vec<(usize, bool)> = if searching {
            all_results
                .iter()
                .map(|&index| (index, self.item_visible(&self.items[index])))
                .collect()
        } else {
            self.items
                .iter()
                .enumerate()
                .filter(|(_, item)| category_of(item) == active_category)
                .map(|(index, item)| (index, self.item_visible(item)))
                .collect()
        };
        for &(index, visible) in &source {
            let item = &self.items[index];
            let section = item.section.to_string();
            let category = searching.then(|| category_of(item));
            let group = match groups.last_mut() {
                Some(group) if group.section == section && group.category == category => group,
                _ => {
                    groups.push(VisibleGroup {
                        section,
                        category,
                        indices: Vec::new(),
                        all_indices: Vec::new(),
                    });
                    groups.last_mut().expect("group was just pushed")
                },
            };
            group.all_indices.push(index);
            if visible {
                group.indices.push(index);
            }
        }
        if self.hide_missing {
            groups.retain(|group| !group.indices.is_empty());
        }

        if !searching && active_category == Category::Implants && !self.hide_missing {
            // The Armory rotates a common-quality implant pool; the section
            // itself is three placeholder slots, not fixed items.
            groups.insert(
                0,
                VisibleGroup {
                    section: "STANDARD IMPLANTS".to_string(),
                    category: None,
                    indices: Vec::new(),
                    all_indices: Vec::new(),
                },
            );
        }

        let group_label = |group: &VisibleGroup| -> String {
            let section = self.locale.section(&group.section);
            match group.category {
                Some(category) => format!("{}  /  {}", self.locale.category(category), section),
                None => section,
            }
        };

        let (title, meta_text) = if searching {
            let categories: BTreeSet<&str> = results.iter().map(|&i| category_of(&self.items[i]).slug()).collect();
            (
                self.t("content-search-results"),
                self.t_args(
                    "content-search-meta",
                    vec![
                        ("matches", results.len().into()),
                        ("categories", categories.len().into()),
                    ],
                ),
            )
        } else {
            let stats = self.category_stats(active_category);
            let meta = if active_category.is_empty_category() {
                self.t("content-no-schemas-tracked")
            } else {
                self.t_args(
                    "content-category-progress",
                    vec![
                        ("unlocked", stats.unlocked.into()),
                        ("trackable", stats.trackable.into()),
                    ],
                )
            };
            (self.locale.category(active_category), meta)
        };

        let scroll_handle = self.scrolls[ScrollArea::Content as usize].handle.clone();
        let viewport = window.viewport_size();
        let grid_width = (f32::from(viewport.width) - CONTENT_CHROME_W).max(1.0);
        let scroll_top = -f32::from(scroll_handle.offset().y);
        let visible_top = scroll_top - VIRTUAL_OVERSCAN;
        let viewport_height = (f32::from(viewport.height) - CONTENT_CHROME_H).max(1.0);
        let visible_bottom = scroll_top + viewport_height + VIRTUAL_OVERSCAN;
        let mut cursor = 0.0_f32;
        let mut scroll_body = div().w_full().flex().flex_col().flex_none().pr(px(10.)).pb(px(18.));

        if searching && results.is_empty() {
            if all_results.is_empty() {
                let heading = self.t("content-no-results-title");
                let copy = self.t_args("content-no-results-copy", vec![("query", self.query.trim().to_owned().into())]);
                let action = self.t("content-clear-search");
                scroll_body = scroll_body.child(self.empty_state(&heading, &copy, Some(action.as_str()), cx));
            } else {
                let heading = self.t("content-hide-missing-search-title");
                let copy = self
                    .t_args("content-hide-missing-search-copy", vec![("query", self.query.trim().to_owned().into())]);
                scroll_body = scroll_body.child(self.empty_state(&heading, &copy, None, cx));
            }
        } else if !searching && active_category.is_empty_category() {
            let (heading, copy) = match active_category {
                Category::Salvage => (self.t("content-empty-salvage-title"), self.t("content-empty-salvage-copy")),
                _ => (self.t("content-empty-carri-title"), self.t("content-empty-carri-copy")),
            };
            scroll_body = scroll_body.child(self.empty_state(&heading, &copy, None, cx));
        } else if self.hide_missing && groups.is_empty() {
            let heading = self.t("content-hide-missing-empty-title");
            let copy = self.t("content-hide-missing-empty-copy");
            scroll_body = scroll_body.child(self.empty_state(&heading, &copy, None, cx));
        } else {
            for (group_index, group) in groups.iter().enumerate() {
                let label = group_label(group);
                let indices = &group.indices;
                let show_header = !(!searching && group_index == 0 && group.section == active_category.label());
                let base_key = format!("{}::{}", group.category.unwrap_or(active_category).slug(), group.section);
                let group_key = if searching {
                    format!("search::{base_key}")
                } else {
                    base_key
                };
                let collapsed = show_header && self.collapsed_sections.contains(&group_key);
                if collapsed {
                    scroll_body = scroll_body.child(div().w_full().mb(px(GROUP_GAP)).child(self.group_header(
                        &group.section,
                        &label,
                        &group.all_indices,
                        &group_key,
                        true,
                        cx,
                    )));
                    cursor += GROUP_HEADER_H + GROUP_HEADER_GAP + GROUP_GAP;
                    continue;
                }
                let weapon_group = !searching
                    && indices
                        .iter()
                        .any(|&index| matches!(self.items[index].kind.as_str(), "weapon" | "unique_weapon"));
                let sections: Vec<PlannedSection> = if group.section == "STANDARD IMPLANTS" && indices.is_empty() {
                    vec![plan_rows(vec![Tile::Placeholder; 3], grid_width, CARD_GAP)]
                } else if weapon_group {
                    // Armory weapon grid: big tiles first, then compact weapons
                    // (and standard chips) start on a fresh row below.
                    let mut big = Vec::new();
                    let mut small = Vec::new();
                    for &index in indices {
                        let item = &self.items[index];
                        let is_weapon = matches!(item.kind.as_str(), "weapon" | "unique_weapon");
                        let compact = is_weapon && is_compact_item(item);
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
                let mut group_el = div().w_full().mb(px(GROUP_GAP));
                if show_header {
                    group_el = group_el.child(self.group_header(
                        &group.section,
                        &label,
                        &group.all_indices,
                        &group_key,
                        false,
                        cx,
                    ));
                }
                scroll_body = scroll_body.child(group_el.child(card_grid));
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
                    .child(self.t("content-rotation-item")),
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
                    .role(Role::Button)
                    .aria_label(label.to_string())
                    .tab_index(0)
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
                    .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                        if is_activation_key(event) {
                            cx.stop_propagation();
                            this.clear_search(window, cx);
                        }
                    }))
                    .child(label.to_string()),
            );
        }
        panel.into_any_element()
    }
}
