use crate::model::*;
use crate::ui::*;
use gpui_kit::component::Icon;
use gpui_kit::component::IconName;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

impl super::AppView {
    pub(super) fn nav_button(&self, category: Category, cx: &mut Context<Self>) -> AnyElement {
        let active = !self.searching() && self.active_category == category;
        let stats = self.category_stats(category);
        let count = if category.is_empty_category() {
            "—".to_string()
        } else {
            format!("{}/{}", stats.unlocked, stats.trackable)
        };
        let fg = if active {
            rgb(0x0c0d0f)
        } else {
            rgb(C_TEXT_SOFT)
        };
        let count_fg = if active { rgb(0x4b4c4a) } else { rgb(C_DIM) };
        let mut button = div()
            .id(format!("category-nav-{}", category.slug()))
            .h(px(46.))
            .w_full()
            .px(px(12.))
            .flex()
            .items_center()
            .justify_between()
            .rounded(px(2.))
            .border_1()
            .border_color(if active { rgb(0xf1eee7) } else { rgb(0x24272c) })
            .bg(if active { rgb(0xe9e6df) } else { rgb(0x17191d) })
            .cursor_pointer();
        if !active {
            button = button.hover(|style| style.bg(rgb(0x202329)).border_color(rgb(0x3a3e46)));
        }
        button
            .on_click(cx.listener(move |this, _, window, cx| {
                this.select_category(category, window, cx);
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(
                        Icon::default()
                            .data(category.icon())
                            .size(px(19.))
                            .text_color(fg),
                    )
                    .child(
                        div()
                            .font_family(FONT_LABEL)
                            .text_size(px(10.))
                            .line_height(px(13.))
                            .text_color(fg)
                            .child(category.label()),
                    ),
            )
            .child(
                div()
                    .font_family(FONT_NUM)
                    .text_size(px(10.))
                    .line_height(px(13.))
                    .text_color(count_fg)
                    .child(count),
            )
            .into_any_element()
    }

    pub(super) fn tracked_row(&self, id: &str, cx: &mut Context<Self>) -> Option<AnyElement> {
        let index = self.item_index(id)?;
        let item = &self.items[index];
        let is_default = item.default;
        let unlocked = any_tier_unlocked(item, &self.unlocked);
        let selected = self.selected == Some(index);
        let row_id = item.id.clone();
        let remove_id = item.id.clone();
        let indicator = if is_default {
            div()
                .w(px(16.))
                .h(px(16.))
                .rounded(px(2.))
                .border_1()
                .border_color(rgb(0x3a372f))
                .overflow_hidden()
                .child(
                    img(self.pattern_image("hatch_small.png"))
                        .size_full()
                        .object_fit(ObjectFit::Fill),
                )
                .into_any_element()
        } else {
            status_badge(unlocked, primary_rarity(item), 16.)
        };
        Some(
            div()
                .id(format!("tracked-row-{}", item.id))
                .h(px(42.))
                .w_full()
                .px(px(6.))
                .flex()
                .items_center()
                .gap(px(7.))
                .rounded(px(2.))
                .border_1()
                .border_color(if selected { rgb(C_LIME) } else { rgb(0x22252a) })
                .bg(if selected {
                    rgb(0x1a1d21)
                } else {
                    rgb(0x111317)
                })
                .cursor_pointer()
                .hover(|style| style.bg(rgb(0x1b1e23)).border_color(rgb(0x3a3f47)))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_tracked(&row_id, window, cx);
                }))
                .child(
                    div()
                        .size(px(28.))
                        .flex_shrink_0()
                        .rounded(px(2.))
                        .bg(rgb(0x0b0c0f))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            img(self.asset_image(&item.image))
                                .size(px(24.))
                                .object_fit(ObjectFit::Contain)
                                .opacity(if is_default { 0.5 } else { 1.0 }),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(1.))
                        .child(
                            div()
                                .font_family(FONT_LABEL)
                                .text_size(px(8.2))
                                .line_height(px(11.))
                                .text_color(if selected {
                                    rgb(C_TEXT)
                                } else {
                                    rgb(C_TEXT_SOFT)
                                })
                                .truncate()
                                .child(item.name.as_str().to_uppercase()),
                        )
                        .child(
                            div()
                                .font_family(FONT_BODY)
                                .text_size(px(9.5))
                                .line_height(px(12.))
                                .text_color(rgb(C_DIM))
                                .truncate()
                                .child(format!(
                                    "{} / {}",
                                    primary_rarity(item).to_uppercase(),
                                    item.section
                                )),
                        ),
                )
                .child(indicator)
                .child(
                    div()
                        .id(format!("tracked-remove-{}", item.id))
                        .size(px(20.))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(2.))
                        .cursor_pointer()
                        .hover(|style| style.bg(rgba(0xffffff24)))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            cx.stop_propagation();
                            this.remove_tracked(&remove_id, cx);
                            window.focus(&this.focus_handle, cx);
                        }))
                        .child(
                            Icon::new(IconName::Close)
                                .size(px(11.))
                                .text_color(rgb(C_MUTED)),
                        ),
                )
                .into_any_element(),
        )
    }

    pub(super) fn render_sidebar(&self, cx: &mut Context<Self>) -> AnyElement {
        let total = self.total_stats();
        let percent = if total.trackable == 0 {
            0.0
        } else {
            total.unlocked as f32 / total.trackable as f32
        };
        let tracked_rows: Vec<AnyElement> = self
            .tracked
            .iter()
            .filter_map(|id| self.tracked_row(id, cx))
            .collect();
        let tracked_empty = tracked_rows.is_empty();
        let tracked_count = tracked_rows.len();
        div()
            .w(px(252.))
            .h_full()
            .flex_shrink_0()
            .overflow_y_scrollbar()
            .id("sidebar-scroll")
            .pr(px(4.))
            .flex()
            .flex_col()
            .child(
                div()
                    .font_family(FONT_LABEL)
                    .text_size(px(12.5))
                    .text_color(rgb(C_TEXT))
                    .mb(px(10.))
                    .child("ITEMS"),
            )
            .child(
                div().flex().flex_col().gap(px(6.)).children(
                    [
                        Category::Weapons,
                        Category::ShieldsBackpacks,
                        Category::Consumables,
                        Category::Implants,
                        Category::Cores,
                        Category::Salvage,
                    ]
                    .into_iter()
                    .map(|category| self.nav_button(category, cx)),
                ),
            )
            .child(
                div()
                    .font_family(FONT_LABEL)
                    .text_size(px(12.5))
                    .text_color(rgb(C_TEXT))
                    .mt(px(20.))
                    .mb(px(10.))
                    .child("EVENTS"),
            )
            .child(self.nav_button(Category::Carri, cx))
            .child(
                div()
                    .mt(px(18.))
                    .w_full()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .mb(px(8.))
                            .child(
                                div()
                                    .font_family(FONT_LABEL)
                                    .text_size(px(10.5))
                                    .line_height(px(14.))
                                    .text_color(rgb(C_TEXT))
                                    .child("TRACKED FOR SEARCH"),
                            )
                            .child(
                                div()
                                    .font_family(FONT_NUM)
                                    .text_size(px(11.))
                                    .line_height(px(14.))
                                    .text_color(rgb(if tracked_empty { C_DIM } else { C_LIME }))
                                    .child(format!("{tracked_count:02}")),
                            ),
                    )
                    .when(tracked_empty, |this| {
                        this.child(
                            div()
                                .p(px(10.))
                                .w_full()
                                .rounded(px(2.))
                                .border_1()
                                .border_color(rgb(0x1f2227))
                                .bg(rgb(0x0e0f12))
                                .font_family(FONT_BODY)
                                .text_size(px(10.))
                                .line_height(px(15.))
                                .text_color(rgb(C_DIM))
                                .child(
                                    "No active targets. Select an item, then press TRACK FOR SEARCH in the Featured panel.",
                                ),
                        )
                    })
                    .when(!tracked_empty, |this| {
                        this.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(5.))
                                .w_full()
                                .children(tracked_rows),
                        )
                    }),
            )
            .child(
                div()
                    .mt(px(16.))
                    .p(px(12.))
                    .w_full()
                    .rounded(px(2.))
                    .border_1()
                    .border_color(rgb(0x22252a))
                    .bg(rgb(0x111317))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .mb(px(7.))
                            .child(
                                div()
                                    .font_family(FONT_LABEL)
                                    .text_size(px(9.5))
                                    .text_color(rgb(C_TEXT_SOFT))
                                    .child("TRACKER PROGRESS"),
                            )
                            .child(
                                div()
                                    .font_family(FONT_NUM)
                                    .text_size(px(12.))
                                    .text_color(rgb(C_LIME))
                                    .child(format!("{:.0}%", percent * 100.)),
                            ),
                    )
                    .child(progress_bar(percent))
                    .child(
                        div()
                            .mt(px(7.))
                            .font_family(FONT_BODY)
                            .text_size(px(10.))
                            .text_color(rgb(C_DIM))
                            .child(format!(
                                "{} / {} schemas unlocked",
                                total.unlocked, total.trackable
                            )),
                    ),
            )
            .into_any_element()
    }

    pub(super) fn track_button(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(index) = self.selected else {
            return div()
                .mt(px(10.))
                .w_full()
                .h(px(32.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(2.))
                .border_1()
                .border_color(rgb(0x1f2227))
                .bg(rgb(0x111317))
                .font_family(FONT_LABEL)
                .text_size(px(8.6))
                .line_height(px(12.))
                .text_color(rgb(C_DIM))
                .child("SELECT AN ITEM TO TRACK FOR SEARCH")
                .into_any_element();
        };
        let item = &self.items[index];
        let tracked = self.tracked.iter().any(|id| id == &item.id);
        let id = item.id.clone();
        let (label, icon, bg, border, fg, hover_bg) = if tracked {
            (
                "TRACKED FOR SEARCH · CLICK TO REMOVE",
                IconName::Check,
                0x121a0c,
                0x3d5a16,
                C_LIME,
                0x1a270e,
            )
        } else {
            (
                "TRACK FOR SEARCH",
                IconName::Plus,
                0x17191d,
                0x343842,
                C_TEXT,
                0x202329,
            )
        };
        div()
            .id("tracked-toggle")
            .mt(px(10.))
            .w_full()
            .h(px(32.))
            .flex()
            .items_center()
            .justify_center()
            .gap(px(7.))
            .rounded(px(2.))
            .border_1()
            .border_color(rgb(border))
            .bg(rgb(bg))
            .cursor_pointer()
            .hover(move |style| {
                style
                    .bg(rgb(hover_bg))
                    .border_color(rgb(if tracked { 0x5c8121 } else { 0x555b66 }))
            })
            .font_family(FONT_LABEL)
            .text_size(px(9.2))
            .line_height(px(12.))
            .text_color(rgb(fg))
            .on_click(cx.listener(move |this, _, window, cx| {
                window.focus(&this.focus_handle, cx);
                this.toggle_tracked(&id, cx);
            }))
            .child(Icon::new(icon).size(px(13.)).text_color(rgb(fg)))
            .child(label)
            .into_any_element()
    }
}
