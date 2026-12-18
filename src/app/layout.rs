use crate::ui::*;
use gpui_kit::component::Icon;
use gpui_kit::component::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::*;

impl super::AppView {
    pub(super) fn render_topbar(&self) -> AnyElement {
        let tab = |label: &str, active: bool| -> AnyElement {
            div()
                .h(px(22.))
                .px(px(10.))
                .flex()
                .items_center()
                .rounded(px(2.))
                .bg(if active { rgb(0xe9e6df) } else { rgba(0x00000000) })
                .font_family(FONT_LABEL)
                .text_size(px(9.5))
                .text_color(if active { rgb(0x0c0d0f) } else { rgb(0x636873) })
                .child(label.to_string())
                .into_any_element()
        };
        div()
            .h(px(40.))
            .w_full()
            .flex_shrink_0()
            .bg(rgb(C_TOPBAR))
            .px(px(20.))
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(Icon::default().data(ICON_APP).size(px(16.)).text_color(rgb(C_LIME)))
                    .child(
                        div()
                            .font_family(FONT_LABEL)
                            .text_size(px(11.5))
                            .text_color(rgb(C_TEXT))
                            .child("ARMORY"),
                    )
                    .child(div().w(px(1.)).h(px(14.)).bg(rgb(0x2a2d33)))
                    .child(
                        div()
                            .font_family(FONT_BODY)
                            .text_size(px(11.5))
                            .text_color(rgb(C_MUTED))
                            .child("SCHEMA TRACKER"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(3.))
                    .child(tab("SHELLS", false))
                    .child(tab("VAULT", false))
                    .child(tab("ARMORY", true))
                    .child(tab("CRADLE", false))
                    .child(tab("UPGRADES", false))
                    .child(tab("CONTRACTS", false)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(9.))
                    .child(
                        div()
                            .size(px(6.))
                            .rounded_full()
                            .bg(rgb(if self.save_failed { C_RED } else { C_LIME })),
                    )
                    .child(
                        div()
                            .font_family(FONT_BODY)
                            .text_size(px(11.))
                            .text_color(rgb(if self.save_failed { C_RED } else { C_MUTED }))
                            .child(if self.save_failed { "SAVE ERROR" } else { "LOCAL SAVE" }),
                    )
                    .child(div().w(px(1.)).h(px(14.)).bg(rgb(0x2a2d33)))
                    .child(
                        div()
                            .font_family(FONT_BODY)
                            .text_size(px(11.))
                            .text_color(rgb(C_DIM))
                            .child("SEASON 4 // SYMBIOSIS"),
                    ),
            )
            .into_any_element()
    }

    pub(super) fn render_header(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let search_focused = self.search.read(cx).focus_handle(cx).is_focused(window);
        let search_border = if search_focused || self.searching() {
            rgb(C_LIME)
        } else {
            rgb(0x2b2e35)
        };
        let total = self.total_stats();
        div()
            .w_full()
            .flex_shrink_0()
            .px(px(28.))
            .pt(px(18.))
            .pb(px(14.))
            .flex()
            .items_end()
            .justify_between()
            .gap(px(24.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(14.))
                            .child(
                                div()
                                    .font_family(FONT_DISPLAY)
                                    .text_size(px(44.))
                                    .line_height(px(48.))
                                    .text_color(rgb(C_TEXT))
                                    .child("THE ARMORY"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(7.))
                                    .px(px(10.))
                                    .h(px(26.))
                                    .rounded(px(13.))
                                    .border_1()
                                    .border_color(rgb(0x2a2d33))
                                    .bg(rgb(0x131519))
                                    .child(div().size(px(6.)).rounded_full().bg(rgb(C_LIME)))
                                    .child(
                                        div()
                                            .font_family(FONT_BODY)
                                            .text_size(px(10.5))
                                            .text_color(rgb(C_MUTED))
                                            .child(format!(
                                                "SCHEMA TRACKER  //  SHEET V1.3  //  {} ITEMS",
                                                total.total
                                            )),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .mt(px(4.))
                            .flex()
                            .items_center()
                            .font_family(FONT_BODY)
                            .text_size(px(13.))
                            .line_height(px(18.))
                            .text_color(rgb(0x989ca5))
                            .child(
                                "Track extracted schemas and default stock for your custom loadout, only for use in ",
                            )
                            .child(div().text_color(rgb(C_ORANGE)).child("Extraction mode.")),
                    ),
            )
            .child(
                div()
                    .w(px(360.))
                    .h(px(38.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .rounded(px(2.))
                    .border_1()
                    .border_color(search_border)
                    .bg(rgb(0x14161a))
                    .overflow_hidden()
                    .id("search-box")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.focus_search(window, cx);
                    }))
                    .child(
                        div().pl(px(10.)).pr(px(5.)).flex().items_center().child(
                            Icon::new(IconName::Search)
                                .size(px(15.))
                                .text_color(rgb(if search_focused { C_LIME } else { C_MUTED })),
                        ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .child(Input::new(&self.search).appearance(false).cleanable(true)),
                    )
                    .child(
                        div()
                            .mr(px(8.))
                            .px(px(6.))
                            .py(px(2.))
                            .rounded(px(2.))
                            .border_1()
                            .border_color(rgb(0x30343b))
                            .font_family(FONT_BODY)
                            .text_size(px(10.))
                            .text_color(rgb(C_DIM))
                            .cursor_pointer()
                            .hover(|style| style.bg(rgba(0xffffff1a)))
                            .child("CTRL+F"),
                    ),
            )
            .into_any_element()
    }

    pub(super) fn render_footer(&self) -> AnyElement {
        let legal = "\u{00a9} Bungie, Inc. All rights reserved. Marathon, the Marathon logo, Bungie and the Bungie logo are among the trademarks of Bungie, Inc. This is an unofficial, non-commercial community tool and is not affiliated with or endorsed by Bungie.";
        div()
            .h(px(46.))
            .w_full()
            .flex_shrink_0()
            .bg(rgb(C_TOPBAR))
            .px(px(20.))
            .py(px(5.))
            .flex()
            .flex_col()
            .justify_center()
            .gap(px(3.))
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .font_family(FONT_BODY)
                            .text_size(px(10.5))
                            .text_color(rgb(C_MUTED))
                            .child(kbd("CLICK"))
                            .child("select item")
                            .child(div().mx(px(3.)).text_color(rgb(0x3a3e46)).child("/"))
                            .child(kbd("CHECK / X"))
                            .child("toggle schema")
                            .child(div().mx(px(3.)).text_color(rgb(0x3a3e46)).child("/"))
                            .child(kbd("CTRL+F"))
                            .child("search all categories")
                            .child(div().mx(px(3.)).text_color(rgb(0x3a3e46)).child("/"))
                            .child(kbd("ESC"))
                            .child("clear search"),
                    )
                    .child(
                        div()
                            .font_family(FONT_BODY)
                            .text_size(px(10.5))
                            .text_color(rgb(0x555a64))
                            .child("DATA: BEM'S SCHEMA CHECKLIST V1.3 + RHEA.SARL  -  UNOFFICIAL FAN TOOL"),
                    ),
            )
            .child(
                div()
                    .font_family(FONT_BODY)
                    .text_size(px(8.4))
                    .line_height(px(11.))
                    .text_color(rgb(0x555a64))
                    .child(legal.to_string()),
            )
            .into_any_element()
    }
}
