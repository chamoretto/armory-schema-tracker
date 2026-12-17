#[cfg(test)]
#[global_allocator]
static ALLOC: model::alloc_counter::Counting = model::alloc_counter::Counting;

mod model;

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Icon, IconName};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use model::{
    Category, DATA_JSON, Item, Price, Spawn, SpawnMap, TrackerState, any_tier_unlocked, asset_root,
    category_of, filter_items, format_credits, is_compact_weapon, load_data, load_state,
    parse_spawns, salvage_name, save_state, state_path, stats_for, tier_price, tier_unlocked,
    toggle_tracked, toggle_unlock,
};
use smallvec::SmallVec;
use std::collections::BTreeSet;
use std::path::PathBuf;

// Armory palette (colours lifted from the in-game captures + rhea.sarl tokens).
const C_BG: u32 = 0x0b0c0e;
const C_TOPBAR: u32 = 0x070809;
const C_PANEL: u32 = 0x0e0f12;
const C_BORDER_SOFT: u32 = 0x1e2126;
const C_TEXT: u32 = 0xe9e7e1;
const C_TEXT_SOFT: u32 = 0xb9bcc3;
const C_MUTED: u32 = 0x8d919b;
const C_DIM: u32 = 0x646872;
const C_LIME: u32 = 0xc0fe04;
const C_ORANGE: u32 = 0xff5a36;
const C_RED: u32 = 0xff4a4d;
const C_BEIGE: u32 = 0xd8cfb8;

const FONT_DISPLAY: &str = "Belgiano Serif";
const FONT_LABEL: &str = "Bounded";
const FONT_BODY: &str = "Iosevka Extended";
const FONT_NUM: &str = "UAV OSD Sans Mono";

const ICON_MARK: &[u8] = include_bytes!("../assets/icons/armory_mark.svg");
const CREDIT_ICON: &[u8] = include_bytes!("../assets/icons/credits.svg");

struct Cli {
    category: Option<Category>,
    select: Option<String>,
    query: String,
}

fn parse_cli() -> Cli {
    let mut cli = Cli {
        category: None,
        select: None,
        query: String::new(),
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--category" => {
                if let Some(value) = args.next() {
                    cli.category = Category::from_slug(&value);
                }
            }
            "--select" => cli.select = args.next(),
            "--search" => cli.query = args.next().unwrap_or_default(),
            _ => {}
        }
    }
    cli
}

fn archive_code(id: &str) -> String {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    id.hash(&mut hasher);
    format!("{:016X}", hasher.finish())
}

fn rarity_color(rarity: &str) -> Rgba {
    match rarity.to_ascii_lowercase().as_str() {
        "standard" | "common" => rgb(0xc5c5cb),
        "enhanced" => rgb(0x01df83),
        "deluxe" => rgb(0x479ce8),
        "superior" => rgb(0xae2aea),
        "prestige" => rgb(0xefd806),
        "contraband" => rgb(0xfc2d2a),
        "priority" => rgb(0xd0ff0b),
        _ => rgb(0xc5c5cb),
    }
}

/// Rarity tiers shown by a card: schema weapons and attachment mods use their
/// schema tiers; chips and every other item use their single base rarity.
fn display_tiers(item: &Item) -> SmallVec<[&str; 4]> {
    if matches!(item.kind.as_str(), "weapon" | "mod") && !item.schema_tiers.is_empty() {
        item.schema_tiers.iter().map(|tier| tier.as_str()).collect()
    } else {
        let mut tiers = SmallVec::new();
        tiers.push(item.rarity.as_str());
        tiers
    }
}

/// Rarity labels that get their own checkbox/button: one per schema tier for
/// multi-tier items, otherwise the single display rarity.
fn unlock_tiers(item: &Item) -> SmallVec<[&str; 4]> {
    if item.schema_tiers.len() > 1 {
        item.schema_tiers.iter().map(|tier| tier.as_str()).collect()
    } else {
        display_tiers(item)
    }
}

/// Lowest/representative rarity used for gradients, badges and sorting.
fn primary_rarity(item: &Item) -> &str {
    if matches!(item.kind.as_str(), "weapon" | "mod") {
        if let Some(first) = item.schema_tiers.first() {
            return first.as_str();
        }
    }
    item.rarity.as_str()
}

fn status_badge(unlocked: bool, rarity: &str, size: f32) -> AnyElement {
    // Unlocked checks sit on the tier's bright rarity colour; missing X badges
    // dim the same rarity down so they read as inactive.
    let base = rarity_color(rarity);
    let (icon, bg, fg) = if unlocked {
        (IconName::Check, base, rgb(0x0b0d07))
    } else {
        let dark = Rgba {
            r: base.r * 0.45,
            g: base.g * 0.45,
            b: base.b * 0.45,
            a: base.a,
        };
        (IconName::Close, dark, rgb(0xf1eee7))
    };
    let badge = div()
        .flex()
        .items_center()
        .justify_center()
        .size(px(size))
        .rounded(px(2.))
        .bg(bg)
        .child(Icon::new(icon).size(px(size * 0.70)).text_color(fg));
    if unlocked {
        badge.into_any_element()
    } else {
        badge
            .border_1()
            .border_color(rgba(0xffffff4d))
            .into_any_element()
    }
}

fn progress_bar(fraction: f32) -> AnyElement {
    let clamped = fraction.clamp(0.0, 1.0);
    div()
        .h(px(4.))
        .w_full()
        .rounded_full()
        .bg(rgb(0x24272d))
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .w(relative(clamped))
                .bg(rgb(C_LIME))
                .rounded_full(),
        )
        .into_any_element()
}

fn kbd(text: &str) -> AnyElement {
    div()
        .px(px(5.))
        .py(px(2.))
        .rounded(px(2.))
        .border_1()
        .border_color(rgb(0x2b2f36))
        .bg(rgb(0x111317))
        .font_family(FONT_BODY)
        .text_size(px(10.))
        .text_color(rgb(0xaeb2ba))
        .child(text.to_string())
        .into_any_element()
}

fn section_title(text: &str, size: f32) -> AnyElement {
    div()
        .font_family(FONT_LABEL)
        .text_size(px(size))
        .line_height(px(size * 1.35))
        .text_color(rgb(C_TEXT_SOFT))
        .child(text.to_string())
        .into_any_element()
}

struct AppView {
    items: Vec<Item>,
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
    fn new(window: &mut Window, cx: &mut Context<Self>, cli: Cli) -> Self {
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

    fn asset(&self, relative: &str) -> PathBuf {
        self.assets.join(relative.trim_start_matches("assets/"))
    }

    fn pattern(&self, name: &str) -> PathBuf {
        self.assets.join("patterns").join(name)
    }

    fn persist(&mut self) {
        let state = TrackerState {
            unlocked: self.unlocked.clone(),
            tracked: self.tracked.clone(),
        };
        self.save_failed = save_state(&self.state_file, &state).is_err();
    }

    fn item_index(&self, id: &str) -> Option<usize> {
        self.items.iter().position(|item| item.id.as_str() == id)
    }

    /// Clicking the card body only selects the item. Schema state is toggled
    /// by the check / X badge on the card or the button in the Featured panel.
    fn select_item(&mut self, id: &str, cx: &mut Context<Self>) {
        if let Some(index) = self.item_index(id) {
            self.selected = Some(index);
            cx.notify();
        }
    }

    fn toggle_item_tier(&mut self, id: &str, tier: Option<&str>, cx: &mut Context<Self>) {
        let Some(index) = self.item_index(id) else {
            return;
        };
        toggle_unlock(&mut self.unlocked, &self.items[index], tier);
        self.persist();
        cx.notify();
    }

    fn toggle_selected(&mut self, id: &str, tier: Option<&str>, cx: &mut Context<Self>) {
        if let Some(index) = self.item_index(id) {
            self.selected = Some(index);
        }
        self.toggle_item_tier(id, tier, cx);
    }

    fn toggle_tracked(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.item_index(id).is_none() {
            return;
        }
        toggle_tracked(&mut self.tracked, id);
        self.persist();
        cx.notify();
    }

    fn remove_tracked(&mut self, id: &str, cx: &mut Context<Self>) {
        if let Some(position) = self.tracked.iter().position(|tracked| tracked == id) {
            self.tracked.remove(position);
            self.persist();
            cx.notify();
        }
    }

    /// Jumping from the tracked list opens the item's Armory tab and selects it.
    fn open_tracked(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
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

    fn select_category(&mut self, category: Category, window: &mut Window, cx: &mut Context<Self>) {
        self.active_category = category;
        self.selected = None;
        self.query.clear();
        self.search
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.scroll_generation += 1;
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    fn clear_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.query.clear();
        self.search
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.scroll_generation += 1;
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    fn focus_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search.update(cx, |state, cx| state.focus(window, cx));
        cx.notify();
    }

    fn searching(&self) -> bool {
        !self.query.trim().is_empty()
    }

    fn category_stats(&self, category: Category) -> model::Stats {
        stats_for(
            self.items
                .iter()
                .filter(|item| category_of(item) == category),
            &self.unlocked,
        )
    }

    fn total_stats(&self) -> model::Stats {
        stats_for(self.items.iter(), &self.unlocked)
    }

    fn nav_button(&self, category: Category, cx: &mut Context<Self>) -> AnyElement {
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

    fn tracked_row(&self, id: &str, cx: &mut Context<Self>) -> Option<AnyElement> {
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
                    img(self.pattern("hatch_small.png"))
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
                            img(self.asset(&item.image))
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

    fn render_sidebar(&self, cx: &mut Context<Self>) -> AnyElement {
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

    fn card(
        &self,
        index: usize,
        full_weapon: bool,
        compact_weapon: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let item = &self.items[index];
        let is_default = item.default;
        let unlocked = any_tier_unlocked(item, &self.unlocked);
        let is_tracked = self.tracked.iter().any(|id| id == item.id.as_str());
        let selected = self.selected == Some(index);
        let weapon_card = full_weapon || compact_weapon;
        let w = if full_weapon {
            300.0
        } else if compact_weapon {
            145.0
        } else {
            118.0
        };
        let h = if weapon_card { 154.0 } else { 114.0 };
        let image_opacity = if is_default {
            0.38
        } else if unlocked {
            1.0
        } else {
            0.70
        };
        let checkbox_tiers = unlock_tiers(item);
        let rcolor = rarity_color(primary_rarity(item));
        let border = if selected {
            if is_default { C_BEIGE } else { C_LIME }
        } else if is_default {
            0x23262b
        } else if unlocked {
            0x2c3037
        } else {
            0x21242a
        };

        let (image_w, image_h) = if full_weapon {
            (264.0, 94.0)
        } else if compact_weapon {
            (127.0, 80.0)
        } else {
            // GPUI sizes an `img` from its natural aspect ratio unless one is
            // set explicitly, which lets tall art overflow its box. Mods and
            // shields read a little heavy in the 118x114 tile, so shrink them.
            let scale = match item.kind.as_str() {
                "mod" => 0.8,
                "shield" => 0.75,
                _ => 1.0,
            };
            (98.0 * scale, 68.0 * scale)
        };
        // Reserve the bottom strip for the label: the image box is centred in
        // the space above it, so icons never sit low or slide under the label.
        let bottom_pad = if weapon_card { 12.0 } else { 28.0 };

        let mut card = div()
            .id(format!("item-card-{}", item.id))
            .relative()
            .w(px(w))
            .h(px(h))
            .flex_shrink_0()
            .rounded(px(2.))
            .border_1()
            .border_color(rgb(border))
            .overflow_hidden()
            .cursor_pointer()
            .hover(move |style| {
                style.border_color(if selected {
                    rgb(border)
                } else if is_default {
                    rgb(0x8f8876)
                } else {
                    rcolor
                })
            });
        card = if is_default {
            card.bg(rgb(0x0e0f11))
        } else {
            // Armory-style corner wash: brightest at the top-left corner,
            // falling into a dark neutral toward the bottom-right.
            card.bg(linear_gradient(
                135.,
                linear_color_stop(rcolor.opacity(if unlocked { 0.36 } else { 0.24 }), 0.0),
                linear_color_stop(rgb(0x14171b).opacity(0.98), 0.65),
            ))
        };
        card = card.child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .pb(px(bottom_pad))
                .child(
                    div().w(px(image_w)).h(px(image_h)).child(
                        img(self.asset(&item.image))
                            .size_full()
                            .aspect_ratio(image_w / image_h)
                            .object_fit(ObjectFit::Contain)
                            .opacity(image_opacity),
                    ),
                ),
        );

        if is_default {
            card = card
                .child(div().absolute().inset_0().bg(rgba(0x06070847)))
                .child(
                    div().absolute().inset_0().child(
                        img(self.pattern(if full_weapon {
                            "hatch_wide.png"
                        } else if compact_weapon {
                            "hatch_compact.png"
                        } else {
                            "hatch_small.png"
                        }))
                        .size_full()
                        .object_fit(ObjectFit::Fill),
                    ),
                );
        }

        if !is_default && checkbox_tiers.len() > 1 {
            // Multi-tier items get a segmented strip so each rarity has its own
            // equal-width segment.
            card = card.child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(px(3.))
                    .flex()
                    .children(checkbox_tiers.iter().map(|tier| {
                        div()
                            .h_full()
                            .flex_1()
                            .bg(rarity_color(tier))
                            .into_any_element()
                    })),
            );
        }

        if !is_default {
            // Each check / X badge is its own hit target: clicking a tier badge
            // toggles that schema without selecting the card. Multi-tier badges
            // sit in an equal-width column under their matching top stripe.
            let multi = checkbox_tiers.len() > 1;
            let mut badges = if multi {
                div().absolute().top(px(3.)).left_0().right_0().flex()
            } else {
                div().absolute().top(px(2.)).right(px(2.)).flex()
            };
            for tier in checkbox_tiers.iter() {
                let badge_id = item.id.clone();
                let tier_owned = tier.to_string();
                let tier_is_unlocked = tier_unlocked(item, tier, &self.unlocked);
                let badge_size = if multi {
                    if weapon_card { 20. } else { 18. }
                } else if weapon_card {
                    24.
                } else {
                    22.
                };
                let badge = div()
                    .id(format!("status-toggle-{}-{}", item.id, tier))
                    .p(px(if multi { 2. } else { 4. }))
                    .rounded(px(3.))
                    .cursor_pointer()
                    .hover(|style| style.bg(rgba(0xffffff24)))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        cx.stop_propagation();
                        let tier = multi.then_some(tier_owned.as_str());
                        this.toggle_item_tier(&badge_id, tier, cx);
                        window.focus(&this.focus_handle, cx);
                    }))
                    .child(status_badge(tier_is_unlocked, tier, badge_size));
                if multi {
                    badges = badges.child(div().flex_1().flex().justify_center().child(badge));
                } else {
                    badges = badges.child(badge);
                }
            }
            card = card.child(badges);
        }

        // Keep long single words such as COUNTERATTACK on one line.
        let longest_word = item
            .name
            .split_whitespace()
            .map(|word| word.chars().count())
            .max()
            .unwrap_or(0);
        let name_size = if full_weapon {
            15.0
        } else if compact_weapon {
            11.0
        } else if longest_word >= 12 {
            7.7
        } else if longest_word >= 11 {
            8.2
        } else {
            8.8
        };
        let name_line = if full_weapon {
            18.0
        } else if compact_weapon {
            14.0
        } else {
            11.0
        };
        let (label_left, label_bottom, label_inset, label_px, label_py) = if full_weapon {
            (8.0, 8.0, 16.0, 9.0, 5.0)
        } else if compact_weapon {
            // Wide enough for FLAMETHROWER on one line at 11px, so names only
            // soft-wrap at spaces.
            (4.0, 6.0, 8.0, 4.0, 5.0)
        } else {
            (4.0, 5.0, 8.0, 5.0, 4.0)
        };
        let name_color = if is_default {
            0xa8a294
        } else if unlocked {
            0xefeee9
        } else {
            0xa9adb6
        };
        let eye_size = if full_weapon {
            22.0
        } else if compact_weapon {
            16.0
        } else {
            18.0
        };
        let label_max_w = if is_tracked {
            (w - label_inset - eye_size - 5.0).max(40.0)
        } else {
            w - label_inset
        };
        let mut label = div()
            .absolute()
            .bottom(px(label_bottom))
            .max_w(px(label_max_w));
        label = if is_tracked {
            label.right(px(label_left))
        } else {
            label.left(px(label_left))
        };
        let mut label = label
            .px(px(label_px))
            .py(px(label_py))
            .rounded(px(1.))
            .bg(rgba(0x08090bf2))
            .border_1()
            .border_color(rgba(0xffffff12))
            .font_family(FONT_LABEL)
            .text_size(px(name_size))
            .line_height(px(name_line))
            .text_color(rgb(name_color))
            .child(item.name.as_str().to_uppercase());
        if is_default {
            label = label.child(
                div()
                    .mt(px(2.))
                    .font_family(FONT_LABEL)
                    .text_size(px(if full_weapon {
                        8.5
                    } else if compact_weapon {
                        7.0
                    } else {
                        6.6
                    }))
                    .line_height(px(if full_weapon {
                        10.0
                    } else if compact_weapon {
                        9.0
                    } else {
                        8.5
                    }))
                    .text_color(rgb(C_BEIGE))
                    .child("DEFAULT AVAILABLE"),
            );
        }
        card = card.child(label);
        if is_tracked {
            card = card.child(
                div()
                    .absolute()
                    .left(px(label_left))
                    .bottom(px(label_bottom))
                    .size(px(eye_size))
                    .rounded(px(1.))
                    .bg(rgb(C_LIME))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        Icon::new(IconName::Eye)
                            .size(px(eye_size * 0.72))
                            .text_color(rgb(0x0b0d07)),
                    ),
            );
        }

        let id = item.id.clone();
        card.on_click(cx.listener(move |this, _, window, cx| {
            window.focus(&this.focus_handle, cx);
            this.select_item(&id, cx);
        }))
        .into_any_element()
    }

    fn group_header(&self, label: &str, indices: &[usize]) -> AnyElement {
        let stats = stats_for(indices.iter().map(|&i| &self.items[i]), &self.unlocked);
        let count_text = if label == "STANDARD IMPLANTS" && indices.is_empty() {
            "IN ARMOURY ROTATION".to_string()
        } else if stats.trackable == 0 {
            format!("{} ITEMS · ALL DEFAULT", stats.total)
        } else {
            format!(
                "{} / {} UNLOCKED · {} {}",
                stats.unlocked,
                stats.trackable,
                stats.total,
                if stats.total == 1 { "ITEM" } else { "ITEMS" }
            )
        };
        div()
            .flex()
            .items_end()
            .justify_between()
            .w_full()
            .mb(px(10.))
            .child(section_title(label, 13.))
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

    fn render_content(&self, cx: &mut Context<Self>) -> AnyElement {
        let searching = self.searching();
        let results = if searching {
            filter_items(&self.items, &self.query)
        } else {
            Vec::new()
        };
        let active_category = self.active_category;

        // Group visible items by section while preserving dataset order.
        let mut groups: Vec<(String, Vec<usize>)> = Vec::new();
        let visible: Vec<usize> = if searching {
            results.clone()
        } else {
            self.items
                .iter()
                .enumerate()
                .filter(|(_, item)| category_of(item) == active_category)
                .map(|(index, _)| index)
                .collect()
        };
        for index in &visible {
            let item = &self.items[*index];
            let label = if searching {
                format!("{}  /  {}", category_of(item).label(), item.section)
            } else {
                item.section.to_string()
            };
            match groups.last_mut() {
                Some((last_label, indices)) if *last_label == label => indices.push(*index),
                _ => groups.push((label, vec![*index])),
            }
        }

        if !searching && active_category == Category::Implants {
            // The Armory rotates a common-quality implant pool; the section
            // itself is three placeholder slots, not fixed items.
            groups.insert(0, ("STANDARD IMPLANTS".to_string(), Vec::new()));
        }

        let (title, meta_text) = if searching {
            let categories: BTreeSet<&str> = results
                .iter()
                .map(|&i| category_of(&self.items[i]).slug())
                .collect();
            (
                "SEARCH RESULTS".to_string(),
                format!(
                    "{} {} ACROSS {} {}",
                    results.len(),
                    if results.len() == 1 {
                        "MATCH"
                    } else {
                        "MATCHES"
                    },
                    categories.len(),
                    if categories.len() == 1 {
                        "CATEGORY"
                    } else {
                        "CATEGORIES"
                    }
                ),
            )
        } else {
            let stats = self.category_stats(active_category);
            let meta = if active_category.is_empty_category() {
                "NO SCHEMAS TRACKED".to_string()
            } else {
                format!("{} / {} UNLOCKED", stats.unlocked, stats.trackable)
            };
            (active_category.label().to_string(), meta)
        };

        let mut scroll_body = div()
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_y_scrollbar()
            .id(format!("armory-scroll-{}", self.scroll_generation))
            .pr(px(10.))
            .pb(px(18.));

        if searching && results.is_empty() {
            scroll_body = scroll_body.child(self.empty_state(
                "NO ITEMS FOUND",
                &format!(
                    "Nothing in the Armory matches “{}”. Try an item name, slot, rarity, category or key region.",
                    self.query.trim()
                ),
                Some("CLEAR SEARCH"),
                cx,
            ));
        } else if !searching && active_category.is_empty_category() {
            let (heading, copy) = match active_category {
                Category::Salvage => (
                    "NO SCHEMAS IN SALVAGE",
                    "Salvage is not unlocked through schemas, so there is nothing to check off here. The Armory keeps Salvage under its own tab for upgrades and bartering.",
                ),
                _ => (
                    "NO SCHEMAS IN C.A.R.R.I.",
                    "C.A.R.R.I. event rewards are not tracked by schemas. This tab mirrors the Armory navigation and stays empty until event unlocks exist.",
                ),
            };
            scroll_body = scroll_body.child(self.empty_state(heading, copy, None, cx));
        } else {
            for (group_index, (label, indices)) in groups.iter().enumerate() {
                let weapon_group = !searching
                    && indices
                        .iter()
                        .any(|&index| self.items[index].kind.as_str() == "weapon");
                let card_grid = if label == "STANDARD IMPLANTS" && indices.is_empty() {
                    let placeholders = (0..3).map(|_| {
                        div()
                            .relative()
                            .w(px(118.))
                            .h(px(114.))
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
                                    img(self.pattern("hatch_small.png"))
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
                                    .child("ROTATION ITEM"),
                            )
                            .into_any_element()
                    });
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(8.))
                        .w_full()
                        .children(placeholders)
                        .into_any_element()
                } else if weapon_group {
                    // Armory weapon grid: big tiles first, then compact weapons
                    // (and standard chips) start on a fresh row below.
                    let mut big = Vec::new();
                    let mut small = Vec::new();
                    for &index in indices {
                        let is_weapon = self.items[index].kind.as_str() == "weapon";
                        let compact = is_weapon && is_compact_weapon(&self.items[index].name);
                        if is_weapon && !compact {
                            big.push(self.card(index, true, false, cx));
                        } else {
                            small.push(self.card(index, false, compact, cx));
                        }
                    }
                    let mut column = div().w_full().flex().flex_col().gap(px(10.));
                    if !big.is_empty() {
                        column = column
                            .child(div().flex().flex_wrap().gap(px(10.)).w_full().children(big));
                    }
                    if !small.is_empty() {
                        column = column.child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap(px(10.))
                                .w_full()
                                .children(small),
                        );
                    }
                    column.into_any_element()
                } else {
                    let cards = indices
                        .iter()
                        .map(|&index| self.card(index, false, false, cx));
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(8.))
                        .w_full()
                        .children(cards)
                        .into_any_element()
                };
                scroll_body = scroll_body.child(
                    div()
                        .w_full()
                        .mb(px(22.))
                        .when(
                            !(!searching && group_index == 0 && label == &title),
                            |this| this.child(self.group_header(label, indices)),
                        )
                        .child(card_grid),
                );
            }
        }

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
            .child(scroll_body)
            .into_any_element()
    }

    fn empty_state(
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
            .child(
                Icon::default()
                    .data(ICON_MARK)
                    .size(px(84.))
                    .text_color(rgb(0x2d3138)),
            )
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
                    .child(label.to_string()),
            );
        }
        panel.into_any_element()
    }

    fn track_button(&self, cx: &mut Context<Self>) -> AnyElement {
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

    fn render_featured(&self, cx: &mut Context<Self>) -> AnyElement {
        let total = self.total_stats();
        let overall = if total.trackable == 0 {
            0.0
        } else {
            total.unlocked as f32 / total.trackable as f32
        };

        let mut body = div()
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_y_scrollbar()
            .id(self
                .selected
                .map(|i| format!("featured-scroll-{}", self.items[i].id))
                .unwrap_or_else(|| "featured-scroll-none".to_string()))
            .pr(px(6.));

        body = if let Some(index) = self.selected {
            body.child(self.detail_view(&self.items[index], cx))
        } else {
            body.child(self.idle_view(total, cx))
        };

        div()
            .w(px(316.))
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
                            .child("FEATURED"),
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
                    .child(format!(
                        "{} / {} SCHEMAS UNLOCKED",
                        total.unlocked, total.trackable
                    ))
                    .child(format!("{} DEFAULT", total.defaults)),
            )
            .child(self.track_button(cx))
            .child(
                div()
                    .mt(px(12.))
                    .h(px(1.))
                    .w_full()
                    .bg(rgb(0x1e2126))
                    .mb(px(12.)),
            )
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
                        .child(format!("ARCHIVE // {}", archive_code(&item.id)))
                        .child("SOURCE: RHEA.SARL"),
                )
            })
            .into_any_element()
    }

    fn idle_view(&self, total: model::Stats, _cx: &mut Context<Self>) -> AnyElement {
        let legend_row = |badge: AnyElement, title: &str, copy: &str| -> AnyElement {
            div()
                .flex()
                .items_start()
                .gap(px(10.))
                .child(
                    div()
                        .mt(px(1.))
                        .w(px(22.))
                        .flex()
                        .justify_center()
                        .child(badge),
                )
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
                    .child(
                        Icon::default()
                            .data(ICON_MARK)
                            .size(px(104.))
                            .text_color(rgb(0x2b2f36)),
                    )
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
                            .child("SELECT AN ITEM"),
                    )
                    .child(
                        div()
                            .mt(px(6.))
                            .text_center()
                            .font_family(FONT_BODY)
                            .text_size(px(11.5))
                            .line_height(px(17.))
                            .text_color(rgb(C_MUTED))
                            .child("Click an item to inspect it. Use its check / X badge to toggle a schema, and TRACK FOR SEARCH to add it to your active targets."),
                    ),
            )
            .child(
                div()
                    .mt(px(18.))
                    .h(px(1.))
                    .w_full()
                    .bg(rgb(0x1e2126)),
            )
            .child(
                div()
                    .mt(px(16.))
                    .font_family(FONT_LABEL)
                    .text_size(px(10.))
                    .text_color(rgb(C_DIM))
                    .mb(px(12.))
                    .child("CARD STATES"),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(legend_row(
                        status_badge(true, "Enhanced", 22.),
                        "SCHEMA UNLOCKED",
                        "Full-colour item with a rarity-coloured check. Multi-tier items get one badge per tier.",
                    ))
                    .child(legend_row(
                        status_badge(false, "Superior", 22.),
                        "SCHEMA MISSING",
                        "Dimmed item with a darker rarity tile, light X and subtle gray frame. Click its X to mark that schema tier as extracted.",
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
                                img(self.pattern("hatch_small.png"))
                                    .size_full()
                                    .object_fit(ObjectFit::Fill),
                            )
                            .into_any_element(),
                        "DEFAULT AVAILABLE",
                        "Dark card with diagonal lines. Always in stock — no schema needed.",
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
                    .child(format!(
                        "{} trackable schemas · {} default items · progress saved on this device",
                        total.trackable, total.defaults
                    )),
            )
            .into_any_element()
    }

    fn detail_view(&self, item: &Item, cx: &mut Context<Self>) -> AnyElement {
        let is_default = item.default;
        let unlocked = any_tier_unlocked(item, &self.unlocked);
        let checkbox_tiers = unlock_tiers(item);
        let has_indexed_tiers = !item.schema_tiers.is_empty();
        let mut tier_labels: SmallVec<[&str; 4]> = SmallVec::new();
        if item.kind.as_str() == "implant"
            && item.rarity.as_str() == "Standard"
            && !item
                .schema_tiers
                .iter()
                .any(|tier| tier.as_str() == "Standard")
        {
            tier_labels.push(item.rarity.as_str());
        }
        if has_indexed_tiers {
            tier_labels.extend(item.schema_tiers.iter().map(|tier| tier.as_str()));
        } else if tier_labels.is_empty() {
            tier_labels.push(item.rarity.as_str());
        }
        let primary = primary_rarity(item).to_string();
        let rcolor = rarity_color(&primary);
        let description = item.description.trim().to_string();
        let fallback_description = if item.schema_indexed {
            "No field description is indexed for this item yet."
        } else {
            "Not listed in the rhea.sarl schema index yet. You can still track this item manually — click the card whenever you confirm the unlock in-game."
        };
        let desc_text = if description.is_empty() {
            fallback_description.to_string()
        } else {
            description
        };
        let type_line = if item.type_text.trim().is_empty() {
            format!("{}  ·  {}", item.section, item.kind.to_uppercase())
        } else if item.section == item.type_text.to_uppercase() {
            item.type_text.to_uppercase()
        } else {
            format!("{}  ·  {}", item.type_text.to_uppercase(), item.section)
        };

        // Preview card.
        let mut preview = div()
            .relative()
            .w_full()
            .h(px(152.))
            .rounded(px(2.))
            .border_1()
            .border_color(if is_default {
                rgb(0x4a463b)
            } else {
                rcolor.opacity(0.45)
            })
            .overflow_hidden()
            .flex()
            .items_center()
            .justify_center();
        preview = if is_default {
            preview.bg(rgb(0x15140f))
        } else {
            preview.bg(linear_gradient(
                135.,
                linear_color_stop(rcolor.opacity(0.32), 0.0),
                linear_color_stop(rgb(0x121418).opacity(0.98), 0.68),
            ))
        };
        let (preview_w, preview_h) = if item.kind.as_str() == "weapon" {
            (220.0, 92.0)
        } else {
            (150.0, 116.0)
        };
        preview = preview.child(
            div().w(px(preview_w)).h(px(preview_h)).child(
                img(self.asset(&item.image))
                    .size_full()
                    .aspect_ratio(preview_w / preview_h)
                    .object_fit(ObjectFit::Contain)
                    .opacity(if is_default {
                        0.36
                    } else if unlocked {
                        1.0
                    } else {
                        0.70
                    }),
            ),
        );
        if is_default {
            preview = preview
                .child(div().absolute().inset_0().bg(rgba(0x06070855)))
                .child(
                    div().absolute().inset_0().child(
                        img(self.pattern("hatch_detail.png"))
                            .size_full()
                            .object_fit(ObjectFit::Fill),
                    ),
                );
        }
        if !is_default && checkbox_tiers.len() > 1 {
            preview = preview.child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(px(3.))
                    .flex()
                    .children(checkbox_tiers.iter().map(|tier| {
                        div()
                            .h_full()
                            .flex_1()
                            .bg(rarity_color(tier))
                            .into_any_element()
                    })),
            );
        }
        preview = preview.child(
            div()
                .absolute()
                .top(px(10.))
                .left(px(10.))
                .flex()
                .items_center()
                .gap(px(6.))
                .px(px(7.))
                .py(px(4.))
                .rounded(px(2.))
                .bg(rgba(0x0b0c0ee6))
                .border_1()
                .border_color(rcolor.opacity(0.45))
                .child(div().size(px(7.)).rounded_full().bg(rcolor))
                .child(
                    div()
                        .font_family(FONT_LABEL)
                        .text_size(px(9.))
                        .line_height(px(11.))
                        .text_color(rcolor)
                        .child(primary.to_uppercase()),
                ),
        );
        if !is_default {
            let multi = checkbox_tiers.len() > 1;
            let mut preview_badges = div()
                .absolute()
                .top(px(10.))
                .right(px(10.))
                .flex()
                .gap(px(4.));
            for tier in checkbox_tiers.iter() {
                let tier_is_unlocked = tier_unlocked(item, tier, &self.unlocked);
                preview_badges = preview_badges.child(status_badge(
                    tier_is_unlocked,
                    tier,
                    if multi { 20. } else { 24. },
                ));
            }
            preview = preview.child(preview_badges);
        }

        // Status callout.
        let unlocked_tiers = checkbox_tiers
            .iter()
            .filter(|tier| tier_unlocked(item, tier, &self.unlocked))
            .count();
        let tier_count = checkbox_tiers.len();
        let (status_title, status_copy, status_bg, status_border, status_fg): (
            String,
            String,
            u32,
            u32,
            u32,
        ) = if is_default {
            (
                "DEFAULT AVAILABLE".to_string(),
                "Always in stock — no schema is required to buy this item.".to_string(),
                0x191710,
                0x514a3a,
                C_BEIGE,
            )
        } else if tier_count > 1 && unlocked_tiers == tier_count {
            (
                "ALL SCHEMAS UNLOCKED".to_string(),
                format!("All {tier_count} tiers are recorded in your tracker."),
                0x121a0c,
                0x3d5a16,
                C_LIME,
            )
        } else if tier_count > 1 && unlocked_tiers == 0 {
            (
                "SCHEMA MISSING".to_string(),
                "You haven't extracted any tier yet. Use the tier buttons below to mark one unlocked."
                    .to_string(),
                0x1b1112,
                0x5c2529,
                0xff7a7c,
            )
        } else if tier_count > 1 {
            (
                format!("{unlocked_tiers} / {tier_count} TIERS UNLOCKED"),
                "Toggle each tier below as you extract its schema.".to_string(),
                0x141712,
                0x3d4a1c,
                C_LIME,
            )
        } else if unlocked {
            (
                "SCHEMA UNLOCKED".to_string(),
                "Recorded in your tracker. This item is marked as available in your Armory."
                    .to_string(),
                0x121a0c,
                0x3d5a16,
                C_LIME,
            )
        } else {
            (
                "SCHEMA MISSING".to_string(),
                "You haven't extracted this schema yet. Click the X badge on the card or the button below to mark it unlocked."
                    .to_string(),
                0x1b1112,
                0x5c2529,
                0xff7a7c,
            )
        };
        let status_icon = if is_default {
            Icon::default()
                .data(ICON_MARK)
                .size(px(22.))
                .text_color(rgb(C_BEIGE))
                .into_any_element()
        } else {
            status_badge(unlocked, primary_rarity(item), 22.)
        };

        let mut view = div()
            .w_full()
            .flex()
            .flex_col()
            .child(preview)
            .child(
                div()
                    .mt(px(12.))
                    .font_family(FONT_LABEL)
                    .text_size(px(18.))
                    .line_height(px(23.))
                    .text_color(rgb(C_TEXT))
                    .child(item.name.as_str().to_uppercase()),
            )
            .child(
                div()
                    .mt(px(6.))
                    .font_family(FONT_BODY)
                    .text_size(px(11.5))
                    .line_height(px(17.))
                    .text_color(rgb(C_MUTED))
                    .child(type_line),
            )
            .child(
                div()
                    .mt(px(12.))
                    .p(px(12.))
                    .w_full()
                    .rounded(px(2.))
                    .border_1()
                    .border_color(rgb(status_border))
                    .bg(rgb(status_bg))
                    .flex()
                    .items_start()
                    .gap(px(10.))
                    .child(status_icon)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .font_family(FONT_LABEL)
                                    .text_size(px(10.5))
                                    .line_height(px(14.))
                                    .text_color(rgb(status_fg))
                                    .child(status_title),
                            )
                            .child(
                                div()
                                    .mt(px(4.))
                                    .font_family(FONT_BODY)
                                    .text_size(px(11.5))
                                    .line_height(px(17.))
                                    .text_color(rgb(C_MUTED))
                                    .child(status_copy),
                            ),
                    ),
            );

        if item.kind.as_str() == "implant" && item.rarity.as_str() == "Standard" {
            // Standard (common) implants rotate through the Armory pool, so
            // they stay markable while showing a disabled rotation notice.
            view = view.child(
                div()
                    .mt(px(10.))
                    .w_full()
                    .h(px(34.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(2.))
                    .border_1()
                    .border_color(rgb(0x2c3037))
                    .bg(rgb(0x14161a))
                    .font_family(FONT_LABEL)
                    .text_size(px(9.5))
                    .text_color(rgb(C_DIM))
                    .child("DEFAULT (IN ARMOURY ROTATION)"),
            );
        }

        if !is_default {
            if checkbox_tiers.len() > 1 {
                let mut buttons = div().mt(px(10.)).w_full().flex().flex_col().gap(px(6.));
                for tier in checkbox_tiers.iter() {
                    let id = item.id.clone();
                    let tier_owned = tier.to_string();
                    let tier_is_unlocked = tier_unlocked(item, tier, &self.unlocked);
                    let rcolor = rarity_color(tier);
                    let label = if tier_is_unlocked {
                        format!("{} — MARK AS MISSING", tier.to_uppercase())
                    } else {
                        format!("{} — MARK AS UNLOCKED", tier.to_uppercase())
                    };
                    let icon = if tier_is_unlocked {
                        IconName::Close
                    } else {
                        IconName::Check
                    };
                    let mut button = div()
                        .id(format!("featured-toggle-{}-{tier}", item.id))
                        .w_full()
                        .h(px(36.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(8.))
                        .rounded(px(2.))
                        .border_1()
                        .cursor_pointer();
                    button = if tier_is_unlocked {
                        button
                            .bg(rgb(0x17191d))
                            .border_color(rcolor)
                            .text_color(rgb(C_TEXT))
                            .hover(|style| style.bg(rgb(0x202329)).border_color(rgb(0x555a64)))
                    } else {
                        button
                            .bg(rcolor)
                            .border_color(rcolor)
                            .text_color(rgb(0x0b0d07))
                            .hover(|style| style.border_color(rgb(0xf1eee7)))
                    };
                    buttons =
                        buttons.child(
                            button
                                .font_family(FONT_LABEL)
                                .text_size(px(10.))
                                .child(Icon::new(icon).size(px(14.)).text_color(
                                    if tier_is_unlocked {
                                        rgb(C_TEXT)
                                    } else {
                                        rgb(0x0b0d07)
                                    },
                                ))
                                .child(label)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    window.focus(&this.focus_handle, cx);
                                    this.toggle_selected(&id, Some(&tier_owned), cx);
                                })),
                        );
                }
                view = view.child(buttons);
            } else {
                let id = item.id.clone();
                let label = if unlocked {
                    "MARK AS MISSING"
                } else {
                    "MARK AS UNLOCKED"
                };
                let icon = if unlocked {
                    IconName::Close
                } else {
                    IconName::Check
                };
                let mut button = div()
                    .id("featured-toggle")
                    .mt(px(10.))
                    .w_full()
                    .h(px(40.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(8.))
                    .rounded(px(2.))
                    .border_1()
                    .cursor_pointer();
                button = if unlocked {
                    button
                        .bg(rgb(0x17191d))
                        .border_color(rgb(0x383c44))
                        .text_color(rgb(C_TEXT))
                        .hover(|style| style.bg(rgb(0x202329)).border_color(rgb(0x555a64)))
                } else {
                    button
                        .bg(rgb(C_LIME))
                        .border_color(rgb(C_LIME))
                        .text_color(rgb(0x0b0d07))
                        .hover(|style| style.bg(rgb(0xd5ff3f)).border_color(rgb(0xd5ff3f)))
                };
                view = view.child(
                    button
                        .font_family(FONT_LABEL)
                        .text_size(px(10.5))
                        .child(Icon::new(icon).size(px(15.)).text_color(if unlocked {
                            rgb(C_TEXT)
                        } else {
                            rgb(0x0b0d07)
                        }))
                        .child(label)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            window.focus(&this.focus_handle, cx);
                            this.toggle_selected(&id, None, cx);
                        })),
                );
            }
        } else {
            view = view.child(
                div()
                    .mt(px(10.))
                    .w_full()
                    .h(px(40.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(8.))
                    .rounded(px(2.))
                    .border_1()
                    .border_color(rgb(0x3b372d))
                    .bg(rgb(0x151410))
                    .font_family(FONT_LABEL)
                    .text_size(px(9.5))
                    .text_color(rgb(C_BEIGE))
                    .child("NO SCHEMA REQUIRED"),
            );
        }

        // Description.
        view = view.child(
            div()
                .mt(px(15.))
                .font_family(FONT_LABEL)
                .text_size(px(10.))
                .line_height(px(14.))
                .text_color(rgb(C_DIM))
                .child("DESCRIPTION"),
        );
        view = view.child(
            div()
                .mt(px(7.))
                .w_full()
                .font_family(FONT_BODY)
                .text_size(px(12.5))
                .line_height(px(18.5))
                .text_color(rgb(0xc4c7cd))
                .child(desc_text),
        );

        // Schema tiers with Armory prices.
        let tiers_heading = if is_default && !has_indexed_tiers {
            "NO SCHEMA VARIANTS INDEXED"
        } else if is_default {
            "SCHEMA VARIANTS INDEXED"
        } else if !has_indexed_tiers {
            "SCHEMA NOT INDEXED"
        } else {
            "SCHEMA TIERS"
        };
        let tiers_copy = if is_default && !has_indexed_tiers {
            "No higher-tier versions are indexed for this item. The default stock is always available without a schema."
        } else if is_default {
            "The base item is always available. Higher-tier versions can still appear as schemas, but they don't gate the default stock."
        } else if !has_indexed_tiers {
            "This item isn't in the rhea.sarl schema index yet. It stays trackable manually."
        } else {
            "Extract any listed tier to unlock this item in the Armory. Tracking is kept per tier."
        };
        view = view.child(
            div()
                .mt(px(15.))
                .pt(px(12.))
                .w_full()
                .child(
                    div()
                        .font_family(FONT_LABEL)
                        .text_size(px(10.))
                        .line_height(px(14.))
                        .text_color(rgb(C_DIM))
                        .child(tiers_heading),
                )
                .child(div().mt(px(8.)).flex().flex_col().gap(px(4.)).children(
                    tier_labels.iter().map(|tier| {
                        let c = rarity_color(tier);
                        let mut price_row = div().flex().items_center().gap(px(5.));
                        price_row = match tier_price(item, tier) {
                            Some(Price::Credits(amount)) => price_row
                                .child(
                                    div()
                                        .font_family(FONT_NUM)
                                        .text_size(px(13.))
                                        .text_color(rgb(C_TEXT))
                                        .child(format_credits(amount)),
                                )
                                .child(
                                    div()
                                        .id(format!("credit-price-{}-{tier}", item.id))
                                        .tooltip(|window, cx| {
                                            Tooltip::new("Credits").build(window, cx)
                                        })
                                        .child(
                                            Icon::default()
                                                .data(CREDIT_ICON)
                                                .size(px(16.))
                                                .text_color(rgb(C_TEXT_SOFT)),
                                        ),
                                ),
                            Some(Price::Salvage { qty, icon }) => price_row
                                .child(
                                    div()
                                        .font_family(FONT_NUM)
                                        .text_size(px(13.))
                                        .text_color(rgb(C_TEXT))
                                        .child(qty.to_string()),
                                )
                                .child(
                                    div()
                                        .id(format!("salvage-price-{}-{tier}", item.id))
                                        .tooltip(move |window, cx| {
                                            Tooltip::new(salvage_name(icon)).build(window, cx)
                                        })
                                        .w(px(40.))
                                        .h(px(40.))
                                        .p(px(4.))
                                        .rounded(px(2.))
                                        .border_1()
                                        .border_color(rgb(0x2f3431))
                                        .bg(rgb(0x111412))
                                        .child(
                                            img(self.asset(&format!("assets/salvage/{icon}.webp")))
                                                .size_full()
                                                .aspect_ratio(1.)
                                                .object_fit(ObjectFit::Contain),
                                        ),
                                ),
                            None => price_row.child(
                                div()
                                    .font_family(FONT_NUM)
                                    .text_size(px(11.))
                                    .text_color(rgb(C_DIM))
                                    .child("-"),
                            ),
                        };
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_between()
                            .px(px(8.))
                            .py(px(4.))
                            .rounded(px(2.))
                            .border_1()
                            .border_color(c.opacity(0.38))
                            .bg(c.opacity(0.10))
                            .child(
                                div()
                                    .font_family(FONT_LABEL)
                                    .text_size(px(9.2))
                                    .line_height(px(12.))
                                    .text_color(c)
                                    .child(tier.to_uppercase()),
                            )
                            .child(price_row)
                            .into_any_element()
                    }),
                ))
                .child(
                    div()
                        .mt(px(9.))
                        .font_family(FONT_BODY)
                        .text_size(px(11.))
                        .line_height(px(16.5))
                        .text_color(rgb(C_DIM))
                        .child(tiers_copy),
                ),
        );

        // Possible spawns (maps + events), populated from data/spawns.json.
        let spawns: &[Spawn] = self
            .spawns
            .get(item.id.as_str())
            .map(SmallVec::as_slice)
            .unwrap_or(&[]);
        let spawns_heading = if spawns.is_empty() {
            "POSSIBLE SPAWNS".to_string()
        } else {
            format!(
                "POSSIBLE SPAWNS  ·  {} {}",
                spawns.len(),
                if spawns.len() == 1 {
                    "LOCATION"
                } else {
                    "LOCATIONS"
                }
            )
        };
        let mut spawns_block = div().mt(px(15.)).pt(px(12.)).w_full().child(
            div()
                .font_family(FONT_LABEL)
                .text_size(px(10.))
                .line_height(px(14.))
                .text_color(rgb(C_DIM))
                .child(spawns_heading),
        );
        if spawns.is_empty() {
            spawns_block = spawns_block.child(
                div()
                    .mt(px(8.))
                    .w_full()
                    .px(px(10.))
                    .py(px(8.))
                    .rounded(px(2.))
                    .border_1()
                    .border_color(rgb(0x24272d))
                    .bg(rgb(0x111317))
                    .child(
                        div()
                            .font_family(FONT_LABEL)
                            .text_size(px(8.6))
                            .line_height(px(12.))
                            .text_color(rgb(C_MUTED))
                            .child("NO SPAWN DATA YET"),
                    )
                    .child(
                        div()
                            .mt(px(4.))
                            .font_family(FONT_BODY)
                            .text_size(px(11.))
                            .line_height(px(16.5))
                            .text_color(rgb(C_DIM))
                            .child("Map and event reports will appear here once they are added."),
                    ),
            );
        } else {
            let rows = spawns.iter().map(|spawn| {
                let mut chips = div().flex().items_center().flex_wrap().gap(px(5.)).child(
                    div()
                        .px(px(6.))
                        .py(px(3.))
                        .rounded(px(2.))
                        .border_1()
                        .border_color(rgb(0x3d5a16))
                        .bg(rgb(0x18220d))
                        .font_family(FONT_LABEL)
                        .text_size(px(8.))
                        .line_height(px(11.))
                        .text_color(rgb(C_LIME))
                        .child(spawn.map.to_uppercase()),
                );
                if let Some(event) = &spawn.event {
                    chips = chips.child(
                        div()
                            .px(px(6.))
                            .py(px(3.))
                            .rounded(px(2.))
                            .border_1()
                            .border_color(rgb(0x5a3222))
                            .bg(rgb(0x241611))
                            .font_family(FONT_LABEL)
                            .text_size(px(8.))
                            .line_height(px(11.))
                            .text_color(rgb(C_ORANGE))
                            .child(event.to_uppercase()),
                    );
                }
                if let Some(tier) = &spawn.tier {
                    let color = rarity_color(tier);
                    chips = chips.child(
                        div()
                            .px(px(6.))
                            .py(px(3.))
                            .rounded(px(2.))
                            .border_1()
                            .border_color(color.opacity(0.5))
                            .bg(color.opacity(0.13))
                            .font_family(FONT_LABEL)
                            .text_size(px(8.))
                            .line_height(px(11.))
                            .text_color(color)
                            .child(tier.to_uppercase()),
                    );
                }
                let mut row = div()
                    .w_full()
                    .px(px(8.))
                    .py(px(7.))
                    .rounded(px(2.))
                    .border_1()
                    .border_color(rgb(0x24272d))
                    .bg(rgb(0x111317))
                    .flex()
                    .flex_col()
                    .gap(px(5.))
                    .child(chips);
                if let Some(note) = spawn.note.as_ref().filter(|note| !note.trim().is_empty()) {
                    row = row.child(
                        div()
                            .font_family(FONT_BODY)
                            .text_size(px(10.5))
                            .line_height(px(15.5))
                            .text_color(rgb(C_MUTED))
                            .child(note.to_string()),
                    );
                }
                row.into_any_element()
            });
            spawns_block = spawns_block.child(
                div()
                    .mt(px(8.))
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .children(rows),
            );
        }
        view = view.child(spawns_block);

        view.into_any_element()
    }

    fn render_topbar(&self) -> AnyElement {
        let tab = |label: &str, active: bool| -> AnyElement {
            div()
                .h(px(22.))
                .px(px(10.))
                .flex()
                .items_center()
                .rounded(px(2.))
                .bg(if active {
                    rgb(0xe9e6df)
                } else {
                    rgba(0x00000000)
                })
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
                    .child(div().size(px(9.)).rounded(px(1.)).bg(rgb(C_LIME)))
                    .child(
                        div()
                            .font_family(FONT_LABEL)
                            .text_size(px(11.5))
                            .text_color(rgb(C_TEXT))
                            .child("MARATHON"),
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
                            .child(if self.save_failed {
                                "SAVE ERROR"
                            } else {
                                "LOCAL SAVE"
                            }),
                    )
                    .child(div().w(px(1.)).h(px(14.)).bg(rgb(0x2a2d33)))
                    .child(
                        div()
                            .font_family(FONT_BODY)
                            .text_size(px(11.))
                            .text_color(rgb(C_DIM))
                            .child("SEASON 2 // SYMBIOSIS"),
                    ),
            )
            .into_any_element()
    }

    fn render_header(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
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
                            .child("Track extracted schemas and default stock for your custom loadout, only for use in ")
                            .child(
                                div()
                                    .text_color(rgb(C_ORANGE))
                                    .child("Extraction mode."),
                            ),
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
                        div()
                            .pl(px(10.))
                            .pr(px(5.))
                            .flex()
                            .items_center()
                            .child(
                                Icon::new(IconName::Search)
                                    .size(px(15.))
                                    .text_color(rgb(if search_focused {
                                        C_LIME
                                    } else {
                                        C_MUTED
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .child(
                                Input::new(&self.search)
                                    .appearance(false)
                                    .cleanable(true),
                            ),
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

    fn render_footer(&self) -> AnyElement {
        div()
            .h(px(34.))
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
                    .child("DATA: BEM'S SCHEMA CHECKLIST V1.3 + RHEA.SARL  ·  UNOFFICIAL FAN TOOL"),
            )
            .into_any_element()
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

fn configure_theme(cx: &mut App) {
    Theme::change(ThemeMode::Dark, None, cx);
    Theme::update(cx, |theme| {
        theme.colors.background = rgb(0x14161a).into();
        theme.colors.foreground = rgb(C_TEXT).into();
        theme.colors.input = rgb(0x2b2e35).into();
        theme.colors.border = rgb(0x2b2e35).into();
        theme.colors.ring = rgb(C_LIME).into();
        theme.colors.caret = rgb(C_LIME).into();
        theme.colors.muted_foreground = rgb(0x7d828c).into();
        theme.colors.secondary = rgb(0x17191d).into();
        theme.colors.secondary_foreground = rgb(C_TEXT).into();
        theme.colors.danger = rgb(C_RED).into();
        theme.radius = px(2.);
        theme.radius_lg = px(2.);
        theme.font_family = FONT_BODY.into();
    });
}

fn load_fonts(cx: &mut App) {
    let fonts: Vec<std::borrow::Cow<'static, [u8]>> = vec![
        std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/BelgianoSerif.ttf")),
        std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/Bounded.ttf")),
        std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/IosevkaExtended.ttf")),
        std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/UavOsdMono.ttf")),
    ];
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        eprintln!("Could not load bundled fonts: {error:#}");
    }
}

fn main() {
    let cli = parse_cli();
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(move |cx| {
            gpui_kit::init(cx);
            load_fonts(cx);
            configure_theme(cx);

            let window_size = size(px(1440.), px(900.));
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::centered(None, window_size, cx)),
                window_min_size: Some(size(px(1180.), px(700.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("The Armory — Marathon Schema Tracker".into()),
                    ..Default::default()
                }),
                app_id: Some("marathon-schema-tracker".into()),
                ..Default::default()
            };

            gpui_kit::open_window(options, cx, |window, cx| {
                let view = cx.new(|cx| AppView::new(window, cx, cli));
                let focus = view.read(cx).focus_handle.clone();
                window.focus(&focus, cx);
                view
            })
            .detach_and_log_err(cx);
        });
}
