pub mod cards;
pub mod content;
pub mod detail;
pub mod featured;
pub mod layout;
pub mod sidebar;

use crate::model::*;
use crate::ui::*;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::*;
use std::collections::BTreeSet;
use std::path::PathBuf;

#[derive(Clone, Default)]
pub struct Cli {
    pub category: Option<Category>,
    pub select: Option<String>,
    pub query: String,
}

pub struct AppView {
    items: Vec<Item>,
    #[cfg_attr(target_family = "wasm", allow(dead_code))]
    assets: PathBuf,
    unlocked: BTreeSet<String>,
    state_file: PathBuf,
    save_failed: bool,
    active_category: Category,
    selected: Option<usize>,
    tracked: Vec<String>,
    spawns: SpawnMap,
    search: Entity<InputState>,
    query: String,
    focus_handle: FocusHandle,
    scroll_generation: usize,
    strip_shortcut_char: Option<char>,
    _subscriptions: Vec<Subscription>,
}

impl AppView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>, cli: Cli) -> Self {
        let data = load_data(DATA_JSON);
        let state_file = state_path();
        let saved = load_state(&state_file);
        let unlocked = saved.unlocked;
        let tracked = saved
            .tracked
            .into_iter()
            .filter(|id| data.items.iter().any(|item| item.id.as_str() == id))
            .collect();
        let selected = cli
            .select
            .and_then(|id| data.items.iter().position(|item| item.id == id));
        let active_category = cli
            .category
            .or_else(|| selected.map(|index| category_of(&data.items[index])))
            .unwrap_or(Category::Weapons);
        let query = cli.query;
        let initial_query = query.clone();
        let search = cx.new(|cx| {
            let input = InputState::new(window, cx)
                .placeholder("Search all items, mods, implants, keys...")
                .clean_on_escape();
            if initial_query.is_empty() {
                input
            } else {
                input.default_value(initial_query)
            }
        });
        let subscriptions = vec![cx.subscribe_in(&search, window, {
            move |this: &mut AppView, state, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Change) {
                    let mut value = state.read(cx).value().to_string();
                    // The shortcut that focused search must not become the first
                    // character of the query (F -> "f...", / -> "/...").
                    if let Some(shortcut) = this.strip_shortcut_char.take() {
                        if value.starts_with(shortcut) {
                            value = value[shortcut.len_utf8()..].to_string();
                            state.update(cx, |input, cx| {
                                input.set_value(value.clone(), window, cx);
                            });
                        }
                    }
                    if this.query != value {
                        this.query = value;
                        this.scroll_generation += 1;
                        cx.notify();
                    }
                }
            }
        })];

        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle, cx);
        Self {
            items: data.items,
            assets: asset_root(),
            unlocked,
            state_file,
            save_failed: false,
            active_category,
            selected,
            tracked,
            spawns: parse_spawns().spawns,
            search,
            query,
            focus_handle,
            scroll_generation: 0,
            strip_shortcut_char: None,
            _subscriptions: subscriptions,
        }
    }

    #[cfg_attr(target_family = "wasm", allow(dead_code))]
    pub(super) fn asset(&self, relative: &str) -> PathBuf {
        self.assets.join(relative.trim_start_matches("assets/"))
    }

    #[cfg_attr(target_family = "wasm", allow(dead_code))]
    pub(super) fn pattern(&self, name: &str) -> PathBuf {
        self.assets.join("patterns").join(name)
    }

    /// Resolve item/salvage art for the current platform: filesystem paths on
    /// desktop, embedded asset keys served by `AppAssets` on web.
    pub(super) fn asset_image(&self, relative: &str) -> ImageSource {
        #[cfg(target_family = "wasm")]
        {
            let _ = self;
            ImageSource::from(relative.trim_start_matches("assets/").to_string())
        }
        #[cfg(not(target_family = "wasm"))]
        {
            ImageSource::from(self.asset(relative))
        }
    }

    pub(super) fn pattern_image(&self, name: &str) -> ImageSource {
        #[cfg(target_family = "wasm")]
        {
            let _ = self;
            ImageSource::from(format!("patterns/{name}"))
        }
        #[cfg(not(target_family = "wasm"))]
        {
            ImageSource::from(self.pattern(name))
        }
    }

    pub(super) fn persist(&mut self) {
        let state = TrackerState {
            unlocked: self.unlocked.clone(),
            tracked: self.tracked.clone(),
        };
        self.save_failed = save_state(&self.state_file, &state).is_err();
    }

    pub(super) fn item_index(&self, id: &str) -> Option<usize> {
        self.items.iter().position(|item| item.id.as_str() == id)
    }

    /// Clicking the card body only selects the item. Schema state is toggled
    /// by the check / X badge on the card or the button in the Featured panel.

    pub(super) fn select_item(&mut self, id: &str, cx: &mut Context<Self>) {
        if let Some(index) = self.item_index(id) {
            self.selected = Some(index);
            cx.notify();
        }
    }

    pub(super) fn toggle_item_tier(
        &mut self,
        id: &str,
        tier: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        let Some(index) = self.item_index(id) else {
            return;
        };
        toggle_unlock(&mut self.unlocked, &self.items[index], tier);
        self.persist();
        cx.notify();
    }

    pub(super) fn toggle_selected(&mut self, id: &str, tier: Option<&str>, cx: &mut Context<Self>) {
        if let Some(index) = self.item_index(id) {
            self.selected = Some(index);
        }
        self.toggle_item_tier(id, tier, cx);
    }

    pub(super) fn toggle_tracked(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.item_index(id).is_none() {
            return;
        }
        toggle_tracked(&mut self.tracked, id);
        self.persist();
        cx.notify();
    }

    pub(super) fn remove_tracked(&mut self, id: &str, cx: &mut Context<Self>) {
        if let Some(position) = self.tracked.iter().position(|tracked| tracked == id) {
            self.tracked.remove(position);
            self.persist();
            cx.notify();
        }
    }

    /// Jumping from the tracked list opens the item's Armory tab and selects it.

    pub(super) fn open_tracked(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(index) = self.item_index(id) else {
            return;
        };
        self.active_category = category_of(&self.items[index]);
        self.selected = Some(index);
        self.query.clear();
        self.search
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.scroll_generation += 1;
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    pub(super) fn select_category(
        &mut self,
        category: Category,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.active_category = category;
        self.selected = None;
        self.query.clear();
        self.search
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.scroll_generation += 1;
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    pub(super) fn clear_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.query.clear();
        self.search
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.scroll_generation += 1;
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    pub(super) fn focus_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search.update(cx, |state, cx| state.focus(window, cx));
        cx.notify();
    }

    pub(super) fn searching(&self) -> bool {
        !self.query.trim().is_empty()
    }

    pub(super) fn category_stats(&self, category: Category) -> Stats {
        stats_for(
            self.items
                .iter()
                .filter(|item| category_of(item) == category),
            &self.unlocked,
        )
    }

    pub(super) fn total_stats(&self) -> Stats {
        stats_for(self.items.iter(), &self.unlocked)
    }
}

impl Render for AppView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("armory-root")
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                let key = event.keystroke.key.to_ascii_lowercase();
                let with_command =
                    event.keystroke.modifiers.control || event.keystroke.modifiers.platform;
                let search_shortcut = (key == "f" && with_command)
                    || (key == "/" && !with_command && !event.keystroke.modifiers.alt);
                if search_shortcut {
                    if key == "/" {
                        this.strip_shortcut_char = Some('/');
                    }
                    this.focus_search(window, cx);
                    cx.stop_propagation();
                } else if key == "escape" {
                    if this.searching() {
                        this.clear_search(window, cx);
                    } else if this.selected.is_some() {
                        this.selected = None;
                        cx.notify();
                    }
                    cx.stop_propagation();
                }
            }))
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(C_BG))
            .font_family(FONT_BODY)
            .text_color(rgb(C_TEXT))
            .child(self.render_topbar())
            .child(self.render_header(window, cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .px(px(28.))
                    .pb(px(16.))
                    .flex()
                    .gap(px(24.))
                    .child(self.render_sidebar(cx))
                    .child(self.render_content(cx))
                    .child(self.render_featured(cx)),
            )
            .child(self.render_footer())
    }
}
