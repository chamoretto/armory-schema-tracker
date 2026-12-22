use gpui_kit::component::Icon;
use gpui_kit::component::IconName;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use super::ScrollArea;
use crate::model::*;
use crate::ui::*;

impl super::AppView {
    pub(super) fn nav_button(&self, category: Category, cx: &mut Context<Self>) -> AnyElement {
        let active = !self.searching() && self.active_category == category;
        let stats = self.category_stats(category);
        let count = if category.is_empty_category() {
            "—".to_string()
        } else {
            format!("{}/{}", stats.unlocked, stats.trackable)
        };
        let fg = if active { rgb(0x0c0d0f) } else { rgb(C_TEXT_SOFT) };
        let count_fg = if active { rgb(0x4b4c4a) } else { rgb(C_DIM) };
        let label = self.locale.category(category);
        let aria_label = format!("{label} {count}");
        let mut button = div()
            .id(format!("category-nav-{}", category.slug()))
            .role(Role::Button)
            .aria_label(aria_label)
            .aria_selected(active)
            .tab_index(0)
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
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                if is_activation_key(event) {
                    cx.stop_propagation();
                    this.select_category(category, window, cx);
                }
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(Icon::default().data(category.icon()).size(px(19.)).text_color(fg))
                    .child(
                        div()
                            .font_family(FONT_LABEL)
                            .text_size(px(10.))
                            .line_height(px(13.))
                            .text_color(fg)
                            .child(self.locale.category(category)),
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

    pub(super) fn hide_missing_toggle(&self, cx: &mut Context<Self>) -> AnyElement {
        let active = self.hide_missing;
        let mut button = div()
            .id("hide-missing-toggle")
            .role(Role::CheckBox)
            .aria_label(self.t("content-hide-missing"))
            .aria_toggled(if active { Toggled::True } else { Toggled::False })
            .tab_index(0)
            .mt(px(8.))
            .h(px(32.))
            .w_full()
            .px(px(10.))
            .flex()
            .items_center()
            .gap(px(9.))
            .rounded(px(2.))
            .border_1()
            .border_color(if active { rgb(0x5c8121) } else { rgb(0x24272c) })
            .bg(if active { rgb(0x141c0c) } else { rgb(0x111317) })
            .cursor_pointer();
        if !active {
            button = button.hover(|style| style.bg(rgb(0x1b1e23)).border_color(rgb(0x3a3f47)));
        }
        button
            .on_click(cx.listener(|this, _, window, cx| {
                this.toggle_hide_missing(window, cx);
            }))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if is_activation_key(event) {
                    cx.stop_propagation();
                    this.toggle_hide_missing(window, cx);
                }
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(13.))
                    .rounded(px(1.))
                    .border_1()
                    .border_color(if active { rgb(C_LIME) } else { rgb(0x4a4f5a) })
                    .bg(if active { rgb(C_LIME) } else { rgb(0x0e1013) })
                    .when(active, |this| {
                        this.child(Icon::new(IconName::Check).size(px(10.)).text_color(rgb(0x0c0d0f)))
                    }),
            )
            .child(
                div()
                    .font_family(FONT_LABEL)
                    .text_size(px(9.))
                    .line_height(px(12.))
                    .text_color(if active { rgb(C_TEXT) } else { rgb(C_TEXT_SOFT) })
                    .child(self.t("content-hide-missing")),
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
        let row_id_key = item.id.clone();
        let remove_id = item.id.clone();
        let remove_id_key = item.id.clone();
        let item_label = self.locale.item_name(item);
        let remove_label = format!("{} {}", self.t("track-button-tracked"), item_label);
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
                .role(Role::Button)
                .aria_label(item_label.clone())
                .aria_selected(selected)
                .tab_index(0)
                .h(px(42.))
                .w_full()
                .px(px(6.))
                .flex()
                .items_center()
                .gap(px(7.))
                .rounded(px(2.))
                .border_1()
                .border_color(if selected { rgb(C_LIME) } else { rgb(0x22252a) })
                .bg(if selected { rgb(0x1a1d21) } else { rgb(0x111317) })
                .cursor_pointer()
                .hover(|style| style.bg(rgb(0x1b1e23)).border_color(rgb(0x3a3f47)))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_tracked(&row_id, window, cx);
                }))
                .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                    if is_activation_key(event) {
                        cx.stop_propagation();
                        this.open_tracked(&row_id_key, window, cx);
                    }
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
                                .text_color(if selected { rgb(C_TEXT) } else { rgb(C_TEXT_SOFT) })
                                .truncate()
                                .child(item_label.to_uppercase()),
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
                                    self.locale.rarity(primary_rarity(item)).to_uppercase(),
                                    self.locale.section(item.section.as_str())
                                )),
                        ),
                )
                .child(indicator)
                .child(
                    div()
                        .id(format!("tracked-remove-{}", item.id))
                        .role(Role::Button)
                        .aria_label(remove_label)
                        .tab_index(0)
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
                        .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                            if is_activation_key(event) {
                                cx.stop_propagation();
                                this.remove_tracked(&remove_id_key, cx);
                                window.focus(&this.focus_handle, cx);
                            }
                        }))
                        .child(Icon::new(IconName::Close).size(px(11.)).text_color(rgb(C_MUTED))),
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
        let tracked_rows: Vec<AnyElement> = self.tracked.iter().filter_map(|id| self.tracked_row(id, cx)).collect();
        let tracked_empty = tracked_rows.is_empty();
        let tracked_count = tracked_rows.len();
        let scroll_handle = self.scrolls[ScrollArea::Sidebar as usize].handle.clone();
        let sidebar_content = div()
            .w_full()
            .pr(px(4.))
            .flex_none()
            .flex()
            .flex_col()
            .child(
                div()
                    .font_family(FONT_LABEL)
                    .text_size(px(12.5))
                    .text_color(rgb(C_TEXT))
                    .mb(px(10.))
                    .child(self.t("sidebar-items")),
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
            .child(self.hide_missing_toggle(cx))
            .child(
                div()
                    .font_family(FONT_LABEL)
                    .text_size(px(12.5))
                    .text_color(rgb(C_TEXT))
                    .mt(px(20.))
                    .mb(px(10.))
                    .child(self.t("sidebar-events")),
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
                                    .child(self.t("sidebar-tracked")),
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
                                .child(self.t("sidebar-tracked-empty")),
                        )
                    })
                    .when(!tracked_empty, |this| {
                        this.child(div().flex().flex_col().gap(px(5.)).w_full().children(tracked_rows))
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
                                    .child(self.t("sidebar-progress")),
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
                            .child(self.t_args(
                                "sidebar-progress-copy",
                                vec![
                                    ("unlocked", total.unlocked.into()),
                                    ("trackable", total.trackable.into()),
                                ],
                            )),
                    ),
            );
        div()
            .relative()
            .w(px(252.))
            .h_full()
            .flex_shrink_0()
            .child(
                div()
                    .id("sidebar-scroll")
                    .size_full()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .track_scroll(&scroll_handle)
                    .on_scroll(cx.listener(move |this, event: &ScrollEvent, window, cx| {
                        this.smooth_scroll(ScrollArea::Sidebar, event, window, cx);
                    }))
                    .child(sidebar_content),
            )
            .vertical_scrollbar(&scroll_handle)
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
                .child(self.t("track-select-item"))
                .into_any_element();
        };
        let item = &self.items[index];
        let tracked = self.tracked.iter().any(|id| id.as_str() == item.id.as_str());
        let id = item.id.clone();
        let id_key = item.id.clone();
        let (label, icon, bg, border, fg, hover_bg) = if tracked {
            (self.t("track-button-tracked"), IconName::Check, 0x121a0c, 0x3d5a16, C_LIME, 0x1a270e)
        } else {
            (self.t("track-button"), IconName::Plus, 0x17191d, 0x343842, C_TEXT, 0x202329)
        };
        let label_for_accessibility = label.clone();
        div()
            .id("tracked-toggle")
            .role(Role::Button)
            .aria_label(label_for_accessibility)
            .aria_toggled(if tracked { Toggled::True } else { Toggled::False })
            .tab_index(0)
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
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                if is_activation_key(event) {
                    cx.stop_propagation();
                    window.focus(&this.focus_handle, cx);
                    this.toggle_tracked(&id_key, cx);
                }
            }))
            .child(Icon::new(icon).size(px(13.)).text_color(rgb(fg)))
            .child(label)
            .into_any_element()
    }
}
