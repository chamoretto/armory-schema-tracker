#[cfg(target_family = "wasm")]
use wasm_bindgen::JsCast;
#[cfg(target_family = "wasm")]
use wasm_bindgen::closure::Closure;

use super::*;
#[cfg(not(target_family = "wasm"))]
use crate::model::write_file_atomic;
use crate::model::{STATE_EXPORT_FILE_NAME, decode_state_json, export_state_json, state_import_size_error};

#[derive(Clone, Debug)]
pub(super) enum StateNotice {
    Imported,
    Exported,
    ImportFailed(String),
    ExportFailed(String),
}

impl AppView {
    pub(super) fn state_notice(&self) -> Option<(String, u32)> {
        self.state_notice.as_ref().map(|notice| match notice {
            StateNotice::Imported => (self.t("settings-state-imported"), C_LIME),
            StateNotice::Exported => (self.t("settings-state-exported"), C_LIME),
            StateNotice::ImportFailed(reason) => {
                (self.t_args("settings-state-import-failed", vec![("reason", reason.clone().into())]), C_ORANGE)
            },
            StateNotice::ExportFailed(reason) => {
                (self.t_args("settings-state-export-failed", vec![("reason", reason.clone().into())]), C_ORANGE)
            },
        })
    }

    fn set_state_notice(&mut self, notice: StateNotice, cx: &mut Context<Self>) {
        self.state_notice = Some(notice);
        cx.notify();
    }

    fn export_state(&self) -> TrackerState {
        TrackerState {
            unlocked: self.unlocked.clone(),
            tracked: self.tracked.clone(),
            language: self.locale,
            no_update: false,
        }
    }

    pub(super) fn apply_imported_state(&mut self, json: &str, window: &mut Window, cx: &mut Context<Self>) {
        match decode_state_json(json, &self.items) {
            Ok(imported) => {
                self.unlocked = imported.unlocked;
                self.tracked = imported.tracked;
                self.strip_shortcut_char = None;
                if self.locale != imported.language {
                    self.set_language(imported.language, window, cx);
                } else {
                    self.persist();
                }
                self.state_notice = Some(StateNotice::Imported);
                self.scroll_generation += 1;
                self.reset_scroll(ScrollArea::Content);
                cx.notify();
            },
            Err(reason) => {
                self.state_notice = Some(StateNotice::ImportFailed(reason));
                cx.notify();
            },
        }
    }

    #[cfg(not(target_family = "wasm"))]
    pub(super) fn start_import_state(&mut self, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(self.t("settings-import-state").into()),
        });
        cx.spawn(async move |this, cx| {
            let outcome = receiver.await;
            let _ = this.update_in(cx, |view, window, cx| match outcome {
                Ok(Ok(Some(paths))) => {
                    if let Some(path) = paths.into_iter().next() {
                        let result = std::fs::metadata(&path)
                            .map_err(|error| error.to_string())
                            .and_then(|metadata| {
                                if let Some(reason) = state_import_size_error(metadata.len()) {
                                    return Err(reason);
                                }
                                std::fs::read_to_string(&path).map_err(|error| error.to_string())
                            });
                        match result {
                            Ok(text) => view.apply_imported_state(&text, window, cx),
                            Err(reason) => view.set_state_notice(StateNotice::ImportFailed(reason), cx),
                        }
                    }
                },
                Ok(Ok(None)) => {},
                Ok(Err(error)) => view.set_state_notice(StateNotice::ImportFailed(error.to_string()), cx),
                Err(_) => view.set_state_notice(StateNotice::ImportFailed("file dialog closed".to_owned()), cx),
            });
        })
        .detach();
    }

    #[cfg(not(target_family = "wasm"))]
    pub(super) fn start_export_state(&mut self, cx: &mut Context<Self>) {
        let json = match export_state_json(&self.export_state()) {
            Ok(json) => json,
            Err(reason) => {
                self.set_state_notice(StateNotice::ExportFailed(reason), cx);
                return;
            },
        };
        let directory = std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .map(PathBuf::from)
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| PathBuf::from("."));
        let receiver = cx.prompt_for_new_path(&directory, Some(STATE_EXPORT_FILE_NAME));
        cx.spawn(async move |this, cx| {
            let outcome = receiver.await;
            let _ = this.update(cx, |view, cx| match outcome {
                Ok(Ok(Some(path))) => match write_file_atomic(&path, json.as_bytes()) {
                    Ok(()) => view.set_state_notice(StateNotice::Exported, cx),
                    Err(error) => view.set_state_notice(StateNotice::ExportFailed(error.to_string()), cx),
                },
                Ok(Ok(None)) => {},
                Ok(Err(error)) => view.set_state_notice(StateNotice::ExportFailed(error.to_string()), cx),
                Err(_) => view.set_state_notice(StateNotice::ExportFailed("file dialog closed".to_owned()), cx),
            });
        })
        .detach();
    }

    #[cfg(target_family = "wasm")]
    pub(super) fn start_import_state(&mut self, cx: &mut Context<Self>) {
        let run = (|| -> Result<(), String> {
            let window = web_sys::window().ok_or_else(|| "browser window unavailable".to_owned())?;
            let document = window
                .document()
                .ok_or_else(|| "browser document unavailable".to_owned())?;
            let element = document
                .create_element("input")
                .map_err(|_| "could not create file picker".to_owned())?;
            let input: web_sys::HtmlInputElement = element
                .dyn_into()
                .map_err(|_| "file picker has wrong type".to_owned())?;
            input.set_type("file");
            input.set_accept(".json,application/json");
            let input_element: &web_sys::Element = input.unchecked_ref();
            let _ = input_element.set_attribute("hidden", "");
            let body = document.body().ok_or_else(|| "document body unavailable".to_owned())?;
            let body_node: &web_sys::Node = body.unchecked_ref();
            body_node
                .append_child(input.unchecked_ref())
                .map_err(|_| "could not attach file picker".to_owned())?;
            let async_cx = cx.to_async();
            let view = cx.entity().downgrade();
            let input_for_change = input.clone();
            let on_change = Closure::once_into_js(move |_event: web_sys::Event| {
                let picker_element: &web_sys::Element = input_for_change.unchecked_ref();
                picker_element.remove();
                let Some(file) = web_sys::HtmlInputElement::files(&input_for_change).and_then(|files| files.get(0))
                else {
                    return;
                };
                let mut async_cx = async_cx;
                let blob: &web_sys::Blob = file.unchecked_ref();
                if let Some(reason) = state_import_size_error(blob.size() as u64) {
                    let _ = view.update_in(&mut async_cx, |this, _window, cx| {
                        this.set_state_notice(StateNotice::ImportFailed(reason), cx);
                    });
                    return;
                }
                let fail = |async_cx: &mut AsyncApp, view: &WeakEntity<AppView>, reason: String| {
                    let _ = view.update_in(async_cx, |this, _window, cx| {
                        this.set_state_notice(StateNotice::ImportFailed(reason), cx);
                    });
                };
                let Ok(reader) = web_sys::FileReader::new() else {
                    fail(&mut async_cx, &view, "could not read file".to_owned());
                    return;
                };
                let mut fail_cx = async_cx.clone();
                let fail_view = view.clone();
                let reader_for_load = reader.clone();
                let on_load = Closure::once_into_js(move || {
                    match reader_for_load.result().ok().and_then(|value| value.as_string()) {
                        Some(text) => {
                            let _ = view.update_in(&mut async_cx, |this, window, cx| {
                                this.apply_imported_state(&text, window, cx);
                            });
                        },
                        None => fail(&mut async_cx, &view, "could not read file".to_owned()),
                    }
                });
                reader.set_onloadend(Some(on_load.unchecked_ref::<js_sys::Function>()));
                if reader.read_as_text(&file).is_err() {
                    fail(&mut fail_cx, &fail_view, "could not read file".to_owned());
                }
            });
            let input_for_cancel = input.clone();
            let on_cancel = Closure::once_into_js(move || {
                let picker_element: &web_sys::Element = input_for_cancel.unchecked_ref();
                picker_element.remove();
            });
            let input_html: &web_sys::HtmlElement = input.unchecked_ref();
            input_html.set_onchange(Some(on_change.unchecked_ref::<js_sys::Function>()));
            input_html.set_oncancel(Some(on_cancel.unchecked_ref::<js_sys::Function>()));
            input_html.click();
            Ok(())
        })();
        if let Err(reason) = run {
            self.state_notice = Some(StateNotice::ImportFailed(reason));
            cx.notify();
        }
    }

    #[cfg(target_family = "wasm")]
    pub(super) fn start_export_state(&mut self, cx: &mut Context<Self>) {
        let run = (|| -> Result<(), String> {
            let json = export_state_json(&self.export_state())?;
            let window = web_sys::window().ok_or_else(|| "browser window unavailable".to_owned())?;
            let document = window
                .document()
                .ok_or_else(|| "browser document unavailable".to_owned())?;
            let parts = js_sys::Array::of1(&wasm_bindgen::JsValue::from_str(&json));
            let bag = web_sys::BlobPropertyBag::new();
            bag.set_type("application/json");
            let blob = web_sys::Blob::new_with_str_sequence_and_options(parts.as_ref(), &bag)
                .map_err(|_| "could not create download".to_owned())?;
            let url = web_sys::Url::create_object_url_with_blob(&blob)
                .map_err(|_| "could not create download link".to_owned())?;
            let element = document
                .create_element("a")
                .map_err(|_| "could not create download link".to_owned())?;
            let anchor: web_sys::HtmlAnchorElement = element
                .dyn_into()
                .map_err(|_| "download link has wrong type".to_owned())?;
            anchor.set_href(&url);
            anchor.set_download(STATE_EXPORT_FILE_NAME);
            let body = document.body().ok_or_else(|| "document body unavailable".to_owned())?;
            let body_node: &web_sys::Node = body.unchecked_ref();
            body_node
                .append_child(anchor.unchecked_ref())
                .map_err(|_| "could not attach download link".to_owned())?;
            let anchor_html: &web_sys::HtmlElement = anchor.unchecked_ref();
            anchor_html.click();
            let anchor_element: &web_sys::Element = anchor.unchecked_ref();
            anchor_element.remove();
            let url_for_revoke = url.clone();
            let revoke = Closure::once_into_js(move || {
                let _ = web_sys::Url::revoke_object_url(&url_for_revoke);
            });
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                revoke.unchecked_ref::<js_sys::Function>(),
                1000,
            );
            Ok(())
        })();
        match run {
            Ok(()) => self.set_state_notice(StateNotice::Exported, cx),
            Err(reason) => self.set_state_notice(StateNotice::ExportFailed(reason), cx),
        }
    }
}
