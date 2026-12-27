pub mod cards;
pub mod content;
pub mod detail;
pub mod featured;
pub mod layout;
mod refresh;
pub mod sidebar;
mod state_io;
#[cfg(not(target_family = "wasm"))]
mod update_ui;

use std::collections::BTreeSet;
use std::path::PathBuf;
#[cfg(not(target_family = "wasm"))]
use std::time::Instant;

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::*;
#[cfg(target_family = "wasm")]
use web_time::Instant;

use crate::i18n::{Locale, search_haystack};
use crate::model::*;
use crate::ui::*;

pub(super) const FEATURED_W: f32 = 316.0;
pub(super) const DETAIL_INNER_W: f32 = FEATURED_W - 36.0 - 6.0;

#[derive(Clone, Default)]
pub struct Cli {
    pub category: Option<Category>,
    pub select: Option<String>,
    pub query: String,
    #[cfg(not(target_family = "wasm"))]
    pub update_repo: Option<crate::update::RepoRef>,
    #[cfg(not(target_family = "wasm"))]
    pub no_update: bool,
}

#[derive(Clone, Copy)]
pub(super) enum ScrollArea {
    Content,
    Sidebar,
    Featured,
}

struct SmoothScroll {
    handle: ScrollHandle,
    target_y: f32,
    last_offset: f32,
    last_tick: Option<Instant>,
    generation: u64,
}

impl SmoothScroll {
    fn new() -> Self {
        Self {
            handle: ScrollHandle::new(),
            target_y: 0.0,
            last_offset: 0.0,
            last_tick: None,
            generation: 0,
        }
    }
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
    stats: StatsMap,
    search: Entity<InputState>,
    query: String,
    focus_handle: FocusHandle,
    scroll_generation: usize,
    scrolls: [SmoothScroll; 3],
    strip_shortcut_char: Option<char>,
    hide_missing: bool,
    collapsed_sections: BTreeSet<String>,
    locale: Locale,
    refresh_remaining: u64,
    language_menu_open: bool,
    settings_menu_open: bool,
    state_notice: Option<state_io::StateNotice>,
    search_haystacks: Vec<String>,
    #[cfg(not(target_family = "wasm"))]
    update: update_ui::UpdateUi,
    _subscriptions: Vec<Subscription>,
}

impl AppView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>, cli: Cli) -> Self {
        let data = load_data(DATA_JSON).expect("embedded item data is valid");
        let state_file = state_path();
        let saved = load_state(&state_file);
        #[cfg(not(target_family = "wasm"))]
        let update = update_ui::UpdateUi::new(cli.update_repo, cli.no_update, saved.no_update);
        let locale = saved.language;
        let unlocked = saved.unlocked;
        let mut collapsed_sections = BTreeSet::new();
        collapsed_sections.insert("weapons::UNIQUE WEAPONS".to_owned());
        let mut seen_tracked = BTreeSet::new();
        let tracked = saved
            .tracked
            .into_iter()
            .filter(|id| {
                data.items
                    .iter()
                    .any(|item| item.id.as_str() == id && !item.unique_weapon)
                    && seen_tracked.insert(id.clone())
            })
            .collect();
        let search_haystacks = data.items.iter().map(search_haystack).collect();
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
                .placeholder(locale.t("search-placeholder"))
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
                    // character of an empty query.
                    if let Some(shortcut) = this.strip_shortcut_char.take()
                        && this.query.is_empty()
                        && value == shortcut.to_string()
                    {
                        value.clear();
                        state.update(cx, |input, cx| {
                            input.set_value(value.clone(), window, cx);
                        });
                    }
                    if this.query != value {
                        this.query = value;
                        this.scroll_generation += 1;
                        this.reset_scroll(ScrollArea::Content);
                        cx.notify();
                    }
                }
            }
        })];

        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle, cx);
        let refresh_remaining = refresh::remaining_secs(refresh::now_unix_millis() / 1000);
        let mut view = Self {
            items: data.items,
            assets: asset_root(),
            unlocked,
            state_file,
            save_failed: false,
            active_category,
            selected,
            tracked,
            spawns: parse_spawns().spawns,
            stats: parse_stats(),
            search,
            query,
            focus_handle,
            scroll_generation: 0,
            scrolls: [SmoothScroll::new(), SmoothScroll::new(), SmoothScroll::new()],
            strip_shortcut_char: None,
            hide_missing: false,
            collapsed_sections,
            locale,
            refresh_remaining,
            language_menu_open: false,
            settings_menu_open: false,
            state_notice: None,
            search_haystacks,
            #[cfg(not(target_family = "wasm"))]
            update,
            _subscriptions: subscriptions,
        };
        window.set_window_title(&view.window_title());
        #[cfg(target_family = "wasm")]
        crate::i18n::sync_web_language(locale);
        view.start_refresh_timer(cx);
        #[cfg(not(target_family = "wasm"))]
        view.start_update_check(cx);
        view
    }

    fn start_refresh_timer(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                let now_ms = refresh::now_unix_millis();
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(refresh::millis_until_next_second(now_ms)))
                    .await;
                if this
                    .update(cx, |view, cx| {
                        let remaining = refresh::remaining_secs(refresh::now_unix_millis() / 1000);
                        if view.refresh_remaining != remaining {
                            view.refresh_remaining = remaining;
                            cx.notify();
                        }
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
    }

    pub(super) fn t(&self, key: &str) -> String {
        self.locale.t(key)
    }

    pub(super) fn t_args(
        &self,
        key: &str,
        args: Vec<(&'static str, fluent_bundle::types::FluentValue<'static>)>,
    ) -> String {
        self.locale.t_args(key, args)
    }

    pub(super) fn set_language(&mut self, locale: Locale, window: &mut Window, cx: &mut Context<Self>) {
        if self.locale == locale {
            return;
        }
        self.strip_shortcut_char = None;
        self.locale = locale;
        self.persist();
        let placeholder = self.locale.t("search-placeholder");
        self.search
            .update(cx, |state, cx| state.set_placeholder(placeholder, window, cx));
        window.set_window_title(&self.window_title());
        #[cfg(target_family = "wasm")]
        crate::i18n::sync_web_language(self.locale);
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    pub(super) fn window_title(&self) -> String {
        self.t("window-title")
    }

    pub(super) fn smooth_scroll(
        &mut self,
        area: ScrollArea,
        event: &ScrollEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let delta = event.delta.pixel_delta(window.line_height()).y;
        if delta.is_zero() {
            return;
        }
        let scroll = &mut self.scrolls[area as usize];
        let current = f32::from(scroll.handle.offset().y);
        let max = f32::from(scroll.handle.max_offset().y);
        if scroll.last_tick.is_none() {
            scroll.target_y = current;
        }
        scroll.target_y = (scroll.target_y + f32::from(delta)).clamp(-max, 0.0);
        if scroll.last_tick.is_some() {
            return;
        }
        if (scroll.target_y - current).abs() < 0.1 {
            return;
        }
        scroll.generation = scroll.generation.wrapping_add(1);
        scroll.last_offset = current;
        scroll.last_tick = Some(cx.background_executor().now());
        let generation = scroll.generation;
        cx.on_next_frame(window, move |this, window, cx| {
            this.tick_scroll(area, generation, window, cx);
        });
    }

    fn tick_scroll(&mut self, area: ScrollArea, generation: u64, window: &mut Window, cx: &mut Context<Self>) {
        let scroll = &mut self.scrolls[area as usize];
        if scroll.generation != generation {
            return;
        }
        let Some(last_tick) = scroll.last_tick else {
            return;
        };
        let now = cx.background_executor().now();
        let dt = now.duration_since(last_tick).as_secs_f32().clamp(0.0, 0.05);
        let current = f32::from(scroll.handle.offset().y);
        if (current - scroll.last_offset).abs() > 0.5 {
            // Scrollbar drag (or another writer) moved the view; let it own the offset.
            scroll.target_y = current;
            scroll.last_tick = None;
            return;
        }
        let max = f32::from(scroll.handle.max_offset().y);
        let target = scroll.target_y.clamp(-max, 0.0);
        let diff = target - current;
        let next = if diff.abs() < 0.35 {
            target
        } else {
            current + diff * (1.0 - (-dt / 0.05).exp())
        };
        scroll.handle.set_offset(point(px(0.0), px(next)));
        scroll.target_y = target;
        scroll.last_offset = next;
        let done = (target - next).abs() < 0.35;
        scroll.last_tick = if done { None } else { Some(now) };
        cx.notify();
        if !done {
            cx.on_next_frame(window, move |this, window, cx| {
                this.tick_scroll(area, generation, window, cx);
            });
        }
    }

    fn reset_scroll(&mut self, area: ScrollArea) {
        let scroll = &mut self.scrolls[area as usize];
        scroll.handle.set_offset(point(px(0.0), px(0.0)));
        scroll.target_y = 0.0;
        scroll.last_offset = 0.0;
        scroll.last_tick = None;
        scroll.generation = scroll.generation.wrapping_add(1);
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
            language: self.locale,
            #[cfg(not(target_family = "wasm"))]
            no_update: self.update.no_update,
            #[cfg(target_family = "wasm")]
            no_update: false,
        };
        self.save_failed = save_state(&self.state_file, &state).is_err();
    }

    pub(super) fn item_index(&self, id: &str) -> Option<usize> {
        self.items.iter().position(|item| item.id.as_str() == id)
    }

    /// Clicking the card body only selects the item. Schema state is toggled
    /// by the check / X badge on the card or the button in the Featured panel.
    pub(super) fn select_item(&mut self, id: &str, cx: &mut Context<Self>) {
        self.strip_shortcut_char = None;
        if let Some(index) = self.item_index(id) {
            if self.selected != Some(index) {
                self.selected = Some(index);
                self.reset_scroll(ScrollArea::Featured);
            }
            cx.notify();
        }
    }

    pub(super) fn toggle_item_tier(&mut self, id: &str, tier: Option<&str>, cx: &mut Context<Self>) {
        self.strip_shortcut_char = None;
        let Some(index) = self.item_index(id) else {
            return;
        };
        toggle_unlock(&mut self.unlocked, &self.items[index], tier);
        self.persist();
        cx.notify();
    }

    pub(super) fn toggle_selected(&mut self, id: &str, tier: Option<&str>, cx: &mut Context<Self>) {
        if let Some(index) = self.item_index(id)
            && self.selected != Some(index)
        {
            self.selected = Some(index);
            self.reset_scroll(ScrollArea::Featured);
        }
        self.toggle_item_tier(id, tier, cx);
    }

    pub(super) fn toggle_tracked(&mut self, id: &str, cx: &mut Context<Self>) {
        self.strip_shortcut_char = None;
        if self.item_index(id).is_none_or(|index| self.items[index].unique_weapon) {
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
        self.strip_shortcut_char = None;
        let Some(index) = self.item_index(id) else {
            return;
        };
        self.active_category = category_of(&self.items[index]);
        self.selected = Some(index);
        self.query.clear();
        self.search.update(cx, |state, cx| state.set_value("", window, cx));
        self.scroll_generation += 1;
        self.reset_scroll(ScrollArea::Content);
        self.reset_scroll(ScrollArea::Featured);
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    pub(super) fn select_category(&mut self, category: Category, window: &mut Window, cx: &mut Context<Self>) {
        self.strip_shortcut_char = None;
        self.active_category = category;
        self.selected = None;
        self.query.clear();
        self.search.update(cx, |state, cx| state.set_value("", window, cx));
        self.scroll_generation += 1;
        self.reset_scroll(ScrollArea::Content);
        self.reset_scroll(ScrollArea::Featured);
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    pub(super) fn clear_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.strip_shortcut_char = None;
        self.query.clear();
        self.search.update(cx, |state, cx| state.set_value("", window, cx));
        self.scroll_generation += 1;
        self.reset_scroll(ScrollArea::Content);
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    pub(super) fn focus_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.strip_shortcut_char = None;
        self.search.update(cx, |state, cx| state.focus(window, cx));
        cx.notify();
    }

    pub(super) fn item_visible(&self, item: &Item) -> bool {
        visible_with_hide_missing(item, &self.unlocked, self.hide_missing)
    }

    pub(super) fn toggle_hide_missing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.strip_shortcut_char = None;
        self.hide_missing = !self.hide_missing;
        self.scroll_generation += 1;
        self.reset_scroll(ScrollArea::Content);
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    pub(super) fn toggle_section(&mut self, group_key: String, window: &mut Window, cx: &mut Context<Self>) {
        self.strip_shortcut_char = None;
        if !self.collapsed_sections.remove(&group_key) {
            self.collapsed_sections.insert(group_key);
        }
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    pub(super) fn searching(&self) -> bool {
        !self.query.trim().is_empty()
    }

    pub(super) fn category_stats(&self, category: Category) -> Stats {
        stats_for(self.items.iter().filter(|item| category_of(item) == category), &self.unlocked)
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
                let with_command = event.keystroke.modifiers.control || event.keystroke.modifiers.platform;
                let search_shortcut =
                    (key == "f" && with_command) || (key == "/" && !with_command && !event.keystroke.modifiers.alt);
                if search_shortcut {
                    this.focus_search(window, cx);
                    if key == "/" && this.query.is_empty() {
                        this.strip_shortcut_char = Some('/');
                    }
                    cx.stop_propagation();
                } else if key == "escape" {
                    if this.searching() {
                        this.clear_search(window, cx);
                    } else if this.selected.is_some() {
                        this.selected = None;
                        this.reset_scroll(ScrollArea::Featured);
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
            .child(self.render_topbar(cx))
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
                    .child(self.render_content(window, cx))
                    .child(self.render_featured(cx)),
            )
            .child(self.render_footer())
    }
}
