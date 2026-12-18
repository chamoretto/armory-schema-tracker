#![cfg(target_family = "wasm")]

use std::cell::RefCell;

use gpui_kit::*;
use wasm_bindgen::prelude::*;

use crate::app::{AppView, Cli};
use crate::assets::AppAssets;
use crate::ui::{configure_theme, load_fonts};

thread_local! {
    static APPLICATION: RefCell<Option<ApplicationHandle>> = const { RefCell::new(None) };
}

#[wasm_bindgen]
pub fn run() -> Result<(), JsValue> {
    console_error_panic_hook::set_once();
    gpui_kit::platform::web_init();
    let app = gpui_kit::platform::single_threaded_web().with_assets(AppAssets);
    let launch = move |cx: &mut App| {
        gpui_kit::init(cx);
        load_fonts(cx);
        configure_theme(cx);
        gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
            cx.new(|cx| AppView::new(window, cx, Cli::default()))
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    };
    APPLICATION.with(|application| {
        *application.borrow_mut() = Some(app.run_embedded(launch));
    });
    Ok(())
}
