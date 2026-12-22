use gpui_kit::component::tooltip::Tooltip;

use super::*;
use crate::update::{
    RepoRef, UpdateOutcome, UpdateTarget, cargo_install_command, cargo_managed_install, current_version,
};

#[derive(Clone, Debug)]
pub(super) enum UpdateUiState {
    Checking,
    UpToDate,
    Available { latest: String },
    CargoManaged,
    Updating,
    Updated { version: String },
    Failed { reason: String },
}

pub(super) struct UpdateUi {
    pub repo: RepoRef,
    pub forced_disabled: bool,
    pub no_update: bool,
    pub cargo_managed: bool,
    pub state: UpdateUiState,
    pub check_generation: u64,
}

impl UpdateUi {
    pub fn new(repo: Option<RepoRef>, forced_disabled: bool, no_update: bool) -> Self {
        Self {
            repo: repo.unwrap_or_else(RepoRef::default_repo),
            forced_disabled,
            no_update,
            cargo_managed: cargo_managed_install(),
            state: UpdateUiState::Checking,
            check_generation: 0,
        }
    }

    pub fn is_disabled(&self) -> bool {
        self.forced_disabled || self.no_update
    }
}

impl AppView {
    pub(super) fn set_no_update(&mut self, no_update: bool, cx: &mut Context<Self>) {
        if self.update.forced_disabled || self.update.no_update == no_update {
            return;
        }
        self.update.no_update = no_update;
        self.update.check_generation = self.update.check_generation.wrapping_add(1);
        self.persist();
        if !no_update {
            self.start_update_check(cx);
        }
        cx.notify();
    }

    pub(super) fn start_update_check(&mut self, cx: &mut Context<Self>) {
        if self.update.is_disabled() {
            return;
        }
        self.update.check_generation = self.update.check_generation.wrapping_add(1);
        let generation = self.update.check_generation;
        self.update.state = UpdateUiState::Checking;
        let repo = self.update.repo.clone();
        cx.spawn(async move |this, cx| {
            let outcome = cx
                .background_executor()
                .spawn(async move { UpdateTarget::new(repo).check() })
                .await;
            let _ = this.update(cx, |view, cx| {
                if view.update.check_generation == generation {
                    view.apply_update_check(outcome);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn apply_update_check(&mut self, outcome: UpdateOutcome) {
        self.update.state = match outcome {
            UpdateOutcome::Available { .. } if self.update.cargo_managed => UpdateUiState::CargoManaged,
            UpdateOutcome::Available { latest, .. } => UpdateUiState::Available { latest },
            UpdateOutcome::UpToDate => UpdateUiState::UpToDate,
            UpdateOutcome::Unreachable { repo, reason } => UpdateUiState::Failed {
                reason: format!("{repo} is unreachable: {reason}"),
            },
        };
    }

    fn start_update_perform(&mut self, cx: &mut Context<Self>) {
        if self.update.is_disabled() {
            return;
        }
        let UpdateUiState::Available { latest } = &self.update.state else {
            return;
        };
        let version = latest.clone();
        self.update.state = UpdateUiState::Updating;
        let repo = self.update.repo.clone();
        cx.spawn(async move |this, cx| {
            let outcome = cx
                .background_executor()
                .spawn(async move { UpdateTarget::new(repo).perform(Some(&version)) })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.apply_update_perform(outcome);
                cx.notify();
            });
        })
        .detach();
    }

    fn apply_update_perform(&mut self, outcome: crate::update::PerformOutcome) {
        self.update.state = match outcome {
            crate::update::PerformOutcome::Updated { version } => UpdateUiState::Updated { version },
            crate::update::PerformOutcome::UpToDate => UpdateUiState::UpToDate,
            crate::update::PerformOutcome::Failed {
                reason,
                suggest_repo_url,
                suggest_sudo,
            } => {
                let mut reason = reason;
                if suggest_sudo {
                    reason.push_str(" (binary directory is not writable)");
                } else if suggest_repo_url {
                    reason.push_str(" (use --repo-url for a fork or moved repository)");
                }
                UpdateUiState::Failed { reason }
            },
        };
    }

    fn update_button_clicked(&mut self, cx: &mut Context<Self>) {
        if self.update.is_disabled() {
            return;
        }
        match self.update.state {
            UpdateUiState::Available { .. } => self.start_update_perform(cx),
            UpdateUiState::UpToDate | UpdateUiState::Failed { .. } => self.start_update_check(cx),
            UpdateUiState::Checking
            | UpdateUiState::CargoManaged
            | UpdateUiState::Updating
            | UpdateUiState::Updated { .. } => {},
        }
    }

    pub(super) fn update_button(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.update.is_disabled() {
            return None;
        }
        let current = current_version();
        let (label, tooltip, fg, border, bg, clickable) = match &self.update.state {
            UpdateUiState::Checking => (
                self.t("topbar-update-checking"),
                self.t("topbar-update-checking-tooltip"),
                C_DIM,
                0x22252b,
                0x0d0e11,
                false,
            ),
            UpdateUiState::UpToDate => (
                self.t("topbar-update-up-to-date"),
                self.t_args("topbar-update-up-to-date-tooltip", vec![("version", current.into())]),
                C_MUTED,
                0x22252b,
                0x0d0e11,
                true,
            ),
            UpdateUiState::Available { latest } => (
                self.t("topbar-update"),
                self.t_args(
                    "topbar-update-available-tooltip",
                    vec![("current", current.into()), ("latest", latest.clone().into())],
                ),
                C_LIME,
                0x5c8121,
                0x141c0c,
                true,
            ),
            UpdateUiState::CargoManaged => (
                self.t("topbar-update-cargo"),
                self.t_args(
                    "topbar-update-cargo-tooltip",
                    vec![("command", cargo_install_command(&self.update.repo).into())],
                ),
                C_BEIGE,
                0x7a704d,
                0x191710,
                false,
            ),
            UpdateUiState::Updating => (
                self.t("topbar-update-updating"),
                self.t("topbar-update-updating-tooltip"),
                C_MUTED,
                0x22252b,
                0x0d0e11,
                false,
            ),
            UpdateUiState::Updated { version } => (
                self.t("topbar-update-restart"),
                self.t_args("topbar-update-updated-tooltip", vec![("version", version.clone().into())]),
                C_BEIGE,
                0x7a704d,
                0x191710,
                false,
            ),
            UpdateUiState::Failed { reason } => (
                self.t("topbar-update-retry"),
                self.t_args("topbar-update-failed-tooltip", vec![("reason", reason.clone().into())]),
                C_ORANGE,
                0x6b3324,
                0x1b1112,
                true,
            ),
        };
        let aria_label = label.clone();
        let mut button = div()
            .id("update-button")
            .role(Role::Button)
            .aria_label(aria_label)
            .tab_index(if clickable { 0 } else { -1 })
            .h(px(22.))
            .px(px(8.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(2.))
            .border_1()
            .border_color(rgb(border))
            .bg(rgb(bg))
            .font_family(FONT_LABEL)
            .text_size(px(8.8))
            .text_color(rgb(fg))
            .tooltip(move |window, cx| Tooltip::new(tooltip.clone()).build(window, cx))
            .child(label);
        if clickable {
            button = button.cursor_pointer().hover(|style| style.bg(rgb(0x1c2026)));
            button = button
                .on_click(cx.listener(|this, _, window, cx| {
                    cx.stop_propagation();
                    this.update_button_clicked(cx);
                    window.focus(&this.focus_handle, cx);
                }))
                .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                    if is_activation_key(event) {
                        cx.stop_propagation();
                        this.update_button_clicked(cx);
                        window.focus(&this.focus_handle, cx);
                    }
                }));
        }
        Some(button.into_any_element())
    }
}
