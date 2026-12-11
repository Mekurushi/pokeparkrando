use std::path::Path;

use eframe::egui;

use super::model::Workspace;
use super::state::WorkspaceState;
use crate::ui::path_label;

#[derive(Clone, Copy)]
pub(super) enum WorkspaceAction {
    UseSuggested,
    ChooseDirectory,
}

pub(super) struct WorkspaceView<'a> {
    state: &'a WorkspaceState,
    actions_enabled: bool,
}

impl<'a> WorkspaceView<'a> {
    pub(super) fn new(state: &'a WorkspaceState, actions_enabled: bool) -> Self {
        Self {
            state,
            actions_enabled,
        }
    }

    pub(super) fn show(&self, ui: &mut egui::Ui) -> Option<WorkspaceAction> {
        match self.state {
            WorkspaceState::Required { suggested, .. } => {
                self.show_required(ui, suggested.as_deref())
            }
            WorkspaceState::Ready { workspace, .. } => self.show_ready(ui, workspace),
        }
    }

    pub(super) fn show_required_content(ui: &mut egui::Ui) {
        let _message = ui.heading("Choose a workspace to continue");
    }

    fn show_required(
        &self,
        ui: &mut egui::Ui,
        suggested: Option<&Path>,
    ) -> Option<WorkspaceAction> {
        let _heading = ui.heading("Workspace required");
        let _description = ui.label(
            "Game files will be stored here. Reuse this workspace if you want to patch again",
        );

        if let Some(suggested) = suggested {
            let _suggested = ui.vertical(|ui| {
                let _label = ui.label("Suggested:");
                let _path = path_label(ui, suggested);
            });
        }
        let mut action = None;
        let _actions = ui.horizontal_wrapped(|ui| {
            let use_suggested = ui.add_enabled(
                suggested.is_some() && self.actions_enabled,
                egui::Button::new("Use suggested"),
            );
            if use_suggested.clicked() {
                action = Some(WorkspaceAction::UseSuggested);
            }
            let choose = ui.add_enabled(
                self.actions_enabled,
                egui::Button::new("Choose another folder..."),
            );
            if choose.clicked() {
                action = Some(WorkspaceAction::ChooseDirectory);
            }
        });
        action
    }

    fn show_ready(&self, ui: &mut egui::Ui, workspace: &Workspace) -> Option<WorkspaceAction> {
        let mut action = None;
        let _workspace = ui.vertical(|ui| {
            let _header = ui.horizontal_wrapped(|ui| {
                let _label = ui.strong("Workspace");
                if ui
                    .add_enabled(self.actions_enabled, egui::Button::new("Change..."))
                    .clicked()
                {
                    action = Some(WorkspaceAction::ChooseDirectory);
                }
            });
            let _path = path_label(ui, workspace.root());
        });
        action
    }
}
