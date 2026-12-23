use gpui_kit::component::Icon;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use super::ScrollArea;
use crate::model::*;
use crate::ui::*;

impl super::AppView {
    pub(super) fn render_featured(&self, cx: &mut Context<Self>) -> AnyElement {
        let total = self.total_stats();
        let overall = if total.trackable == 0 {
            0.0
        } else {
            total.unlocked as f32 / total.trackable as f32
        };

        let selected_unique = self.selected.is_some_and(|index| self.items[index].unique_weapon);
        let scroll_handle = self.scrolls[ScrollArea::Featured as usize].handle.clone();
        let scroll_id = self
            .selected
            .map(|i| format!("featured-scroll-{}", self.items[i].id))
            .unwrap_or_else(|| "featured-scroll-none".to_string());
        let mut body_content = div().w_full().flex().flex_col().flex_none().pr(px(6.));

        body_content = if let Some(index) = self.selected {
            body_content.child(self.detail_view(&self.items[index], cx))
        } else {
            body_content.child(self.idle_view(total, cx))
        };

        let body = div()
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .child(
                div()
                    .id(scroll_id)
                    .size_full()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .track_scroll(&scroll_handle)
                    .on_scroll(cx.listener(move |this, event: &ScrollEvent, window, cx| {
                        this.smooth_scroll(ScrollArea::Featured, event, window, cx);
                    }))
                    .child(body_content),
            )
            .vertical_scrollbar(&scroll_handle);

        div()
            .w(px(super::FEATURED_W))
            .h_full()
            .flex_shrink_0()
            .rounded(px(2.))
            .border_1()
            .border_color(rgb(0x1f2227))
            .bg(rgb(C_PANEL))
            .p(px(18.))
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .font_family(FONT_LABEL)
                            .text_size(px(13.))
                            .line_height(px(18.))
                            .text_color(rgb(C_TEXT))
                            .child(self.t("featured-title")),
                    )
                    .child(
                        div()
                            .font_family(FONT_NUM)
                            .text_size(px(11.))
                            .text_color(rgb(C_DIM))
                            .child(format!("{:.0}%", overall * 100.)),
                    ),
            )
            .child(div().mt(px(10.)).child(progress_bar(overall)))
            .child(
                div()
                    .mt(px(8.))
                    .mb(px(0.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .font_family(FONT_BODY)
                    .text_size(px(10.5))
                    .text_color(rgb(C_DIM))
                    .child(self.t_args(
                        "featured-progress",
                        vec![
                            ("unlocked", total.unlocked.into()),
                            ("trackable", total.trackable.into()),
                        ],
                    ))
                    .child(self.t_args("featured-defaults", vec![("count", total.defaults.into())])),
            )
            .when(!selected_unique, |this| this.child(self.track_button(cx)))
            .child(div().mt(px(12.)).h(px(1.)).w_full().bg(rgb(0x1e2126)).mb(px(12.)))
            .child(body)
            .when_some(self.selected, |this, index| {
                let item = &self.items[index];
                this.child(
                    div()
                        .mt(px(8.))
                        .pt(px(9.))
                        .w_full()
                        .flex()
                        .items_center()
                        .justify_between()
                        .font_family(FONT_BODY)
                        .text_size(px(9.5))
                        .text_color(rgb(0x535862))
                        .child(self.t_args("featured-archive", vec![("code", archive_code(&item.id).into())]))
                        .child(self.t("featured-source")),
                )
            })
            .into_any_element()
    }

    pub(super) fn idle_view(&self, total: Stats, _cx: &mut Context<Self>) -> AnyElement {
        let legend_row = |badge: AnyElement, title: &str, copy: &str| -> AnyElement {
            div()
                .flex()
                .items_start()
                .gap(px(10.))
                .child(div().mt(px(1.)).w(px(22.)).flex().justify_center().child(badge))
                .child(
                    div()
                        .w(px(214.))
                        .flex_shrink_0()
                        .child(
                            div()
                                .font_family(FONT_LABEL)
                                .text_size(px(9.5))
                                .line_height(px(13.))
                                .text_color(rgb(C_TEXT_SOFT))
                                .child(title.to_string()),
                        )
                        .child(
                            div()
                                .mt(px(3.))
                                .font_family(FONT_BODY)
                                .text_size(px(11.))
                                .line_height(px(16.))
                                .text_color(rgb(C_MUTED))
                                .child(copy.to_string()),
                        ),
                )
                .into_any_element()
        };

        div()
            .w_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .mt(px(8.))
                    .w_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .py(px(10.))
                    .child(Icon::default().data(ICON_MARK).size(px(104.)).text_color(rgb(0x2b2f36)))
                    .child(
                        div()
                            .mt(px(12.))
                            .font_family(FONT_NUM)
                            .text_size(px(10.))
                            .text_color(rgb(0x555a64))
                            .child("08252CD40C301E0B"),
                    )
                    .child(
                        div()
                            .mt(px(16.))
                            .font_family(FONT_LABEL)
                            .text_size(px(11.5))
                            .line_height(px(16.))
                            .text_color(rgb(C_TEXT_SOFT))
                            .child(self.t("featured-select-item")),
                    )
                    .child(
                        div()
                            .mt(px(6.))
                            .text_center()
                            .font_family(FONT_BODY)
                            .text_size(px(11.5))
                            .line_height(px(17.))
                            .text_color(rgb(C_MUTED))
                            .child(self.t("featured-idle-copy")),
                    ),
            )
            .child(div().mt(px(18.)).h(px(1.)).w_full().bg(rgb(0x1e2126)))
            .child(
                div()
                    .mt(px(16.))
                    .font_family(FONT_LABEL)
                    .text_size(px(10.))
                    .text_color(rgb(C_DIM))
                    .mb(px(12.))
                    .child(self.t("featured-card-states")),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(legend_row(
                        status_badge(true, "Enhanced", 22.),
                        &self.t("featured-legend-unlocked-title"),
                        &self.t("featured-legend-unlocked-copy"),
                    ))
                    .child(legend_row(
                        status_badge(false, "Superior", 22.),
                        &self.t("featured-legend-missing-title"),
                        &self.t("featured-legend-missing-copy"),
                    ))
                    .child(legend_row(
                        div()
                            .w(px(22.))
                            .h(px(22.))
                            .rounded(px(2.))
                            .border_1()
                            .border_color(rgb(0x2a2d33))
                            .overflow_hidden()
                            .child(
                                img(self.pattern_image("hatch_small.png"))
                                    .size_full()
                                    .object_fit(ObjectFit::Fill),
                            )
                            .into_any_element(),
                        &self.t("featured-legend-default-title"),
                        &self.t("featured-legend-default-copy"),
                    )),
            )
            .child(
                div()
                    .mt(px(18.))
                    .p(px(11.))
                    .w_full()
                    .rounded(px(2.))
                    .border_1()
                    .border_color(rgb(0x1f2227))
                    .bg(rgb(0x111317))
                    .font_family(FONT_BODY)
                    .text_size(px(10.5))
                    .line_height(px(16.))
                    .text_color(rgb(C_DIM))
                    .child(self.t_args(
                        "featured-summary",
                        vec![
                            ("trackable", total.trackable.into()),
                            ("defaults", total.defaults.into()),
                        ],
                    )),
            )
            .into_any_element()
    }
}
