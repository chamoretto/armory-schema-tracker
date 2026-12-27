use gpui_kit::base::{Popover, PopoverState};
use gpui_kit::component::Icon;
use gpui_kit::component::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use super::refresh;
use crate::i18n::Locale;
use crate::ui::*;

impl super::AppView {
    fn language_dropdown(&self, cx: &mut Context<Self>) -> AnyElement {
        let open = self.language_menu_open;
        let current_locale = self.locale;
        let current_label = match current_locale {
            Locale::En => "EN",
            Locale::Ru => "RU",
        };
        let tooltip = self.t("language-toggle-tooltip");
        let tooltip_label = tooltip.clone();
        let view = cx.entity().downgrade();
        let view_for_key = view.clone();
        let trigger = div()
            .id("language-select")
            .role(Role::Button)
            .aria_label(tooltip_label)
            .aria_expanded(open)
            .tab_index(0)
            .h(px(22.))
            .w(px(52.))
            .px(px(7.))
            .flex()
            .items_center()
            .justify_between()
            .rounded(px(2.))
            .border_1()
            .border_color(rgb(if open { 0x4b5a1c } else { 0x22252b }))
            .bg(rgb(if open { 0x1a240d } else { 0x0d0e11 }))
            .cursor_pointer()
            .hover(|style| style.border_color(rgb(0x5b6433)))
            .font_family(FONT_NUM)
            .text_size(px(9.5))
            .text_color(rgb(if open { C_LIME } else { C_TEXT }))
            .tooltip(move |window, cx| Tooltip::new(tooltip.clone()).build(window, cx))
            .on_key_down(move |event, _, cx| {
                if !is_activation_key(event) {
                    return;
                }
                let Some(view) = view_for_key.upgrade() else {
                    return;
                };
                view.update(cx, |this, cx| {
                    this.language_menu_open = !this.language_menu_open;
                    cx.notify();
                });
                cx.stop_propagation();
            })
            .child(current_label)
            .child(Icon::new(IconName::ChevronDown).size(px(12.)).text_color(rgb(C_DIM)));
        let view_for_open = view.clone();
        Popover::new("language-menu")
            .anchor(Anchor::TopRight)
            .offset(px(6.))
            .open(open)
            .on_open_change(move |open, _, cx| {
                let Some(view) = view_for_open.upgrade() else {
                    return;
                };
                view.update(cx, |this, cx| {
                    this.language_menu_open = *open;
                    cx.notify();
                });
            })
            .trigger_with(move |_, _, _| trigger.into_any_element())
            .content(move |_: &mut PopoverState, _, _| {
                let mut menu = div()
                    .w(px(126.))
                    .p(px(4.))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .rounded(px(2.))
                    .border_1()
                    .border_color(rgb(0x30343b))
                    .bg(rgb(0x111317));
                for locale in Locale::ALL {
                    let active = locale == current_locale;
                    let entity = view.clone();
                    let entity_for_key = entity.clone();
                    let label = match locale {
                        Locale::En => "EN - English",
                        Locale::Ru => "RU - Русский",
                    };
                    let select = move |window: &mut Window, cx: &mut App| {
                        let Some(view) = entity.upgrade() else {
                            return;
                        };
                        view.update(cx, |this, cx| {
                            this.language_menu_open = false;
                            this.set_language(locale, window, cx);
                            window.focus(&this.focus_handle, cx);
                            cx.notify();
                        });
                    };
                    let select_for_key = move |window: &mut Window, cx: &mut App| {
                        let Some(view) = entity_for_key.upgrade() else {
                            return;
                        };
                        view.update(cx, |this, cx| {
                            this.language_menu_open = false;
                            this.set_language(locale, window, cx);
                            window.focus(&this.focus_handle, cx);
                            cx.notify();
                        });
                    };
                    menu = menu.child(
                        div()
                            .id(format!("language-option-{}", locale.code()))
                            .role(Role::MenuItem)
                            .aria_label(label)
                            .aria_selected(active)
                            .tab_index(0)
                            .h(px(26.))
                            .px(px(7.))
                            .flex()
                            .items_center()
                            .rounded(px(2.))
                            .cursor_pointer()
                            .bg(rgb(if active { 0x1a240d } else { 0x111317 }))
                            .hover(|style| style.bg(rgb(0x1c2026)))
                            .font_family(FONT_BODY)
                            .text_size(px(10.))
                            .text_color(rgb(if active { C_LIME } else { C_TEXT }))
                            .child(label)
                            .on_click(move |_, window, cx| select(window, cx))
                            .on_key_down(move |event, window, cx| {
                                if !is_activation_key(event) {
                                    return;
                                }
                                cx.stop_propagation();
                                select_for_key(window, cx);
                            }),
                    );
                }
                menu
            })
            .into_any_element()
    }

    fn settings_menu(&self, cx: &mut Context<Self>) -> AnyElement {
        let open = self.settings_menu_open;
        let tooltip = self.t("topbar-settings-tooltip");
        let tooltip_label = tooltip.clone();
        #[cfg(not(target_family = "wasm"))]
        let (checked, clickable, label) = (
            self.update.no_update || self.update.forced_disabled,
            !self.update.forced_disabled,
            self.t("settings-do-not-check-updates"),
        );
        let import_label = self.t("settings-import-state");
        let export_label = self.t("settings-export-state");
        let notice = self.state_notice();
        let view = cx.entity().downgrade();
        let view_for_key = view.clone();
        let trigger = div()
            .id("settings-menu-trigger")
            .role(Role::Button)
            .aria_label(tooltip_label)
            .aria_expanded(open)
            .tab_index(0)
            .size(px(22.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(2.))
            .border_1()
            .border_color(rgb(if open { 0x4b5a1c } else { 0x22252b }))
            .bg(rgb(if open { 0x1a240d } else { 0x0d0e11 }))
            .cursor_pointer()
            .hover(|style| style.border_color(rgb(0x5b6433)))
            .when(!open, |this| this.tooltip(move |window, cx| Tooltip::new(tooltip.clone()).build(window, cx)))
            .on_key_down(move |event, _, cx| {
                if !is_activation_key(event) {
                    return;
                }
                let Some(view) = view_for_key.upgrade() else {
                    return;
                };
                view.update(cx, |this, cx| {
                    this.settings_menu_open = !this.settings_menu_open;
                    cx.notify();
                });
                cx.stop_propagation();
            })
            .child(
                Icon::default()
                    .data(ICON_SETTINGS)
                    .size(px(13.))
                    .text_color(rgb(if open { C_LIME } else { C_MUTED })),
            );
        let view_for_open = view.clone();
        Popover::new("settings-menu")
            .anchor(Anchor::TopLeft)
            .offset(px(6.))
            .open(open)
            .on_open_change(move |open, _, cx| {
                let Some(view) = view_for_open.upgrade() else {
                    return;
                };
                view.update(cx, |this, cx| {
                    this.settings_menu_open = *open;
                    if !*open {
                        this.state_notice = None;
                    }
                    cx.notify();
                });
            })
            .trigger_with(move |_, _, _| trigger.into_any_element())
            .content(move |_: &mut PopoverState, _, _| {
                let mut menu = div()
                    .w(px(240.))
                    .p(px(4.))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .rounded(px(2.))
                    .border_1()
                    .border_color(rgb(0x30343b))
                    .bg(rgb(0x111317));
                #[cfg(not(target_family = "wasm"))]
                {
                    let entity = view.clone();
                    let entity_for_key = view.clone();
                    let label_for_aria = label.clone();
                    let select = move |window: &mut Window, cx: &mut App| {
                        let Some(view) = entity.upgrade() else {
                            return;
                        };
                        view.update(cx, |this, cx| {
                            this.settings_menu_open = false;
                            this.set_no_update(!checked, cx);
                            window.focus(&this.focus_handle, cx);
                            cx.notify();
                        });
                    };
                    let select_for_key = move |window: &mut Window, cx: &mut App| {
                        let Some(view) = entity_for_key.upgrade() else {
                            return;
                        };
                        view.update(cx, |this, cx| {
                            this.settings_menu_open = false;
                            this.set_no_update(!checked, cx);
                            window.focus(&this.focus_handle, cx);
                            cx.notify();
                        });
                    };
                    let mut item = div()
                        .id("settings-do-not-check-updates")
                        .role(Role::CheckBox)
                        .aria_label(label_for_aria)
                        .aria_toggled(if checked { Toggled::True } else { Toggled::False })
                        .tab_index(if clickable { 0 } else { -1 })
                        .h(px(28.))
                        .px(px(7.))
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .rounded(px(2.))
                        .font_family(FONT_BODY)
                        .text_size(px(10.))
                        .text_color(rgb(if checked { C_TEXT } else { C_TEXT_SOFT }))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(px(13.))
                                .rounded(px(1.))
                                .border_1()
                                .border_color(if checked { rgb(C_LIME) } else { rgb(0x4a4f5a) })
                                .bg(if checked { rgb(C_LIME) } else { rgb(0x0e1013) })
                                .when(checked, |this| {
                                    this.child(Icon::new(IconName::Check).size(px(10.)).text_color(rgb(0x0c0d0f)))
                                }),
                        )
                        .child(label);
                    if clickable {
                        item = item
                            .cursor_pointer()
                            .hover(|style| style.bg(rgb(0x1c2026)))
                            .on_click(move |_, window, cx| select(window, cx))
                            .on_key_down(move |event, window, cx| {
                                if !is_activation_key(event) {
                                    return;
                                }
                                cx.stop_propagation();
                                select_for_key(window, cx);
                            });
                    }
                    menu = menu
                        .child(item)
                        .child(div().h(px(1.)).mx(px(4.)).my(px(2.)).bg(rgb(0x30343b)));
                }
                let import_entity = view.clone();
                let import_entity_for_key = view.clone();
                let import_label_for_aria = import_label.clone();
                let import = move |cx: &mut App| {
                    let Some(view) = import_entity.upgrade() else {
                        return;
                    };
                    view.update(cx, |this, cx| this.start_import_state(cx));
                };
                let import_for_key = move |cx: &mut App| {
                    let Some(view) = import_entity_for_key.upgrade() else {
                        return;
                    };
                    view.update(cx, |this, cx| this.start_import_state(cx));
                };
                menu = menu.child(
                    div()
                        .id("settings-import-state")
                        .role(Role::MenuItem)
                        .aria_label(import_label_for_aria)
                        .tab_index(0)
                        .h(px(28.))
                        .px(px(7.))
                        .flex()
                        .items_center()
                        .rounded(px(2.))
                        .font_family(FONT_BODY)
                        .text_size(px(10.))
                        .text_color(rgb(C_TEXT_SOFT))
                        .cursor_pointer()
                        .hover(|style| style.bg(rgb(0x1c2026)))
                        .child(import_label)
                        .on_click(move |_, _, cx| import(cx))
                        .on_key_down(move |event, _, cx| {
                            if !is_activation_key(event) {
                                return;
                            }
                            cx.stop_propagation();
                            import_for_key(cx);
                        }),
                );
                let export_entity = view.clone();
                let export_entity_for_key = view.clone();
                let export_label_for_aria = export_label.clone();
                let export = move |cx: &mut App| {
                    let Some(view) = export_entity.upgrade() else {
                        return;
                    };
                    view.update(cx, |this, cx| this.start_export_state(cx));
                };
                let export_for_key = move |cx: &mut App| {
                    let Some(view) = export_entity_for_key.upgrade() else {
                        return;
                    };
                    view.update(cx, |this, cx| this.start_export_state(cx));
                };
                menu = menu.child(
                    div()
                        .id("settings-export-state")
                        .role(Role::MenuItem)
                        .aria_label(export_label_for_aria)
                        .tab_index(0)
                        .h(px(28.))
                        .px(px(7.))
                        .flex()
                        .items_center()
                        .rounded(px(2.))
                        .font_family(FONT_BODY)
                        .text_size(px(10.))
                        .text_color(rgb(C_TEXT_SOFT))
                        .cursor_pointer()
                        .hover(|style| style.bg(rgb(0x1c2026)))
                        .child(export_label)
                        .on_click(move |_, _, cx| export(cx))
                        .on_key_down(move |event, _, cx| {
                            if !is_activation_key(event) {
                                return;
                            }
                            cx.stop_propagation();
                            export_for_key(cx);
                        }),
                );
                if let Some((notice_text, color)) = notice {
                    menu = menu.child(
                        div()
                            .w_full()
                            .px(px(7.))
                            .pt(px(4.))
                            .font_family(FONT_BODY)
                            .text_size(px(9.))
                            .line_height(px(12.))
                            .text_color(rgb(color))
                            .child(notice_text),
                    );
                }
                menu
            })
            .into_any_element()
    }

    fn github_button(&self, cx: &mut Context<Self>) -> AnyElement {
        let tooltip = self.t("topbar-github-tooltip");
        let label = tooltip.clone();
        div()
            .id("github-link")
            .role(Role::Button)
            .aria_label(label)
            .tab_index(0)
            .size(px(22.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(2.))
            .border_1()
            .border_color(rgb(0x22252b))
            .bg(rgb(0x0d0e11))
            .cursor_pointer()
            .hover(|style| style.bg(rgb(0x1b1e23)).border_color(rgb(0x5b6433)))
            .tooltip(move |window, cx| Tooltip::new(tooltip.clone()).build(window, cx))
            .on_click(cx.listener(|_, _, _, cx| {
                cx.open_url(crate::REPO_URL);
            }))
            .on_key_down(cx.listener(|_, event: &KeyDownEvent, _, cx| {
                if is_activation_key(event) {
                    cx.stop_propagation();
                    cx.open_url(crate::REPO_URL);
                }
            }))
            .child(Icon::default().data(ICON_GITHUB).size(px(13.)).text_color(rgb(C_MUTED)))
            .into_any_element()
    }

    pub(super) fn render_topbar(&self, cx: &mut Context<Self>) -> AnyElement {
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
        let mut left = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .child(Icon::default().data(ICON_APP).size(px(16.)).text_color(rgb(C_LIME)))
            .child(
                div()
                    .font_family(FONT_LABEL)
                    .text_size(px(11.5))
                    .text_color(rgb(C_TEXT))
                    .child(self.t("brand-armory")),
            )
            .child(div().w(px(1.)).h(px(14.)).bg(rgb(0x2a2d33)))
            .child(
                div()
                    .font_family(FONT_BODY)
                    .text_size(px(11.5))
                    .text_color(rgb(C_MUTED))
                    .child(self.t("brand-tracker")),
            );
        left = left.child(self.settings_menu(cx));
        left = left.child(self.github_button(cx));
        #[cfg(not(target_family = "wasm"))]
        if let Some(update_button) = self.update_button(cx) {
            left = left.child(update_button);
        }
        div()
            .h(px(40.))
            .w_full()
            .flex_shrink_0()
            .bg(rgb(C_TOPBAR))
            .px(px(20.))
            .flex()
            .items_center()
            .justify_between()
            .child(left)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(3.))
                    .child(tab(&self.t("topbar-shells"), false))
                    .child(tab(&self.t("topbar-vault"), false))
                    .child(tab(&self.t("topbar-armory"), true))
                    .child(tab(&self.t("topbar-cradle"), false))
                    .child(tab(&self.t("topbar-upgrades"), false))
                    .child(tab(&self.t("topbar-contracts"), false)),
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
                            .child(if self.save_failed {
                                self.t("topbar-save-error")
                            } else {
                                self.t("topbar-local-save")
                            }),
                    )
                    .child(div().w(px(1.)).h(px(14.)).bg(rgb(0x2a2d33)))
                    .child(
                        div()
                            .font_family(FONT_BODY)
                            .text_size(px(11.))
                            .text_color(rgb(C_DIM))
                            .child(self.t("topbar-season")),
                    )
                    .child(div().w(px(1.)).h(px(14.)).bg(rgb(0x2a2d33)))
                    .child(self.language_dropdown(cx)),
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
                                    .child(self.t("header-title")),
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
                                    .child(Icon::default().data(ICON_CLOCK).size(px(12.)).text_color(rgb(C_MUTED)))
                                    .child(
                                        div()
                                            .font_family(FONT_BODY)
                                            .text_size(px(10.5))
                                            .text_color(rgb(C_TEXT_SOFT))
                                            .child(self.t_args(
                                                "header-refresh",
                                                vec![(
                                                    "time",
                                                    refresh::format_countdown(self.refresh_remaining).into(),
                                                )],
                                            )),
                                    ),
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
                                            .child(self.t_args("header-meta", vec![("count", total.total.into())])),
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
                            .child(self.t("header-subtitle-prefix"))
                            .child(
                                div()
                                    .text_color(rgb(C_ORANGE))
                                    .child(format!(" {}", self.t("header-subtitle-mode"))),
                            ),
                    ),
            )
            .child(
                div()
                    .w(px(420.))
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
                            .id("search-shortcut")
                            .role(Role::Button)
                            .aria_label(self.t("search-shortcut"))
                            .tab_index(0)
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
                            .on_click(cx.listener(|this, _, window, cx| {
                                cx.stop_propagation();
                                this.focus_search(window, cx);
                            }))
                            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                                if is_activation_key(event) {
                                    cx.stop_propagation();
                                    this.focus_search(window, cx);
                                }
                            }))
                            .child(self.t("search-shortcut")),
                    ),
            )
            .into_any_element()
    }

    pub(super) fn render_footer(&self) -> AnyElement {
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
                            .child(kbd(&self.t("kbd-click")))
                            .child(self.t("footer-select-item"))
                            .child(div().mx(px(3.)).text_color(rgb(0x3a3e46)).child("/"))
                            .child(kbd(&self.t("kbd-check-x")))
                            .child(self.t("footer-toggle-schema"))
                            .child(div().mx(px(3.)).text_color(rgb(0x3a3e46)).child("/"))
                            .child(kbd(&self.t("search-shortcut")))
                            .child(self.t("footer-search-all"))
                            .child(div().mx(px(3.)).text_color(rgb(0x3a3e46)).child("/"))
                            .child(kbd(&self.t("kbd-esc")))
                            .child(self.t("footer-clear-search")),
                    )
                    .child(
                        div()
                            .font_family(FONT_BODY)
                            .text_size(px(10.5))
                            .text_color(rgb(0x555a64))
                            .child(self.t("footer-data-credit")),
                    ),
            )
            .child(
                div()
                    .font_family(FONT_BODY)
                    .text_size(px(8.4))
                    .line_height(px(11.))
                    .text_color(rgb(0x555a64))
                    .child(self.t("footer-legal")),
            )
            .into_any_element()
    }
}
