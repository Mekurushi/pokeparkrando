use eframe::egui;

use super::presentation::{
    OriginalPresentationReadiness, OriginalSelectionPresentation, PatcherReady, PatcherScreen,
};

pub(super) enum PatcherAction {
    ImportOriginal,
    SelectPatchFile,
    SelectOriginal(pokeparkrando_core::GameId),
    CreatePatch,
}

pub(super) struct PatcherView<'a> {
    screen: &'a PatcherScreen<'a>,
}

impl<'a> PatcherView<'a> {
    pub(super) fn new(screen: &'a PatcherScreen<'a>) -> Self {
        Self { screen }
    }

    pub(super) fn show(&self, ui: &mut egui::Ui) -> Option<PatcherAction> {
        match self.screen {
            PatcherScreen::Unavailable => None,
            PatcherScreen::Ready(ready) => {
                let patch_file_action = Self::show_patch_file(ui, ready);
                let readiness_action = Self::show_readiness(ui, ready);
                patch_file_action.or(readiness_action)
            }
            PatcherScreen::Failed => {
                Self::show_failed(ui);
                None
            }
        }
    }

    fn show_patch_file(ui: &mut egui::Ui, ready: &PatcherReady<'_>) -> Option<PatcherAction> {
        let mut action = None;
        let _header = ui.horizontal(|ui| {
            let _heading = ui.label(egui::RichText::new("Patch file").strong().size(15.0));
            if ui
                .add_enabled(
                    ready.select_patch_file_enabled(),
                    egui::Button::new("Select .appkprk..."),
                )
                .clicked()
            {
                action = Some(PatcherAction::SelectPatchFile);
            }
        });
        match ready.patch_file() {
            Some(patch_file) => {
                let _path = ui.label(patch_file.path().display().to_string());
                let _summary = ui.label(format!(
                    "Player: {}  -  Seed: {}",
                    patch_file.player_name(),
                    patch_file.seed()
                ));
            }
            None => {
                let _missing = ui.weak("No patch file selected");
            }
        }
        let _separator = ui.separator();
        action
    }

    fn show_readiness(ui: &mut egui::Ui, ready: &PatcherReady<'_>) -> Option<PatcherAction> {
        let mut action = None;
        let _header = ui.horizontal(|ui| {
            let _heading = ui.label(
                egui::RichText::new("Supported originals")
                    .strong()
                    .size(15.0),
            );
            if ui
                .add_enabled(
                    ready.import_original_enabled(),
                    egui::Button::new("Import original ISO..."),
                )
                .clicked()
            {
                action = Some(PatcherAction::ImportOriginal);
            }
        });
        let _statuses = egui::Grid::new("original-readiness")
            .num_columns(3)
            .show(ui, |ui| {
                for original in ready.originals() {
                    let game_label = ui.label(original.name());
                    match original.readiness() {
                        OriginalPresentationReadiness::Ready => {
                            let _status = ui.label("Ready");
                        }
                        OriginalPresentationReadiness::Missing => {
                            let _status = ui.weak("Missing");
                        }
                        OriginalPresentationReadiness::Invalid => {
                            let _status = ui.colored_label(ui.visuals().error_fg_color, "Invalid");
                        }
                        OriginalPresentationReadiness::Unavailable => {
                            let _status =
                                ui.colored_label(ui.visuals().error_fg_color, "Unavailable");
                        }
                    }
                    match original.selection() {
                        OriginalSelectionPresentation::Available { selected, enabled } => {
                            if ui
                                .add_enabled(enabled, egui::RadioButton::new(selected, "Use"))
                                .labelled_by(game_label.id)
                                .clicked()
                            {
                                action =
                                    Some(PatcherAction::SelectOriginal(original.game_id().clone()));
                            }
                        }
                        OriginalSelectionPresentation::Unavailable => {
                            let _empty = ui.label("");
                        }
                    }
                    ui.end_row();
                }
            });
        if ui
            .add_enabled(ready.patch_action_enabled(), egui::Button::new("Patch..."))
            .clicked()
        {
            action = Some(PatcherAction::CreatePatch);
        }
        let _separator = ui.separator();
        action
    }

    fn show_failed(ui: &mut egui::Ui) {
        let _failure = ui.group(|ui| {
            let _heading = ui.heading(
                egui::RichText::new("Patcher unavailable")
                    .color(ui.visuals().error_fg_color)
                    .size(16.0),
            );
            let _description = ui.label(
                "Patch data could not be loaded. Patching is disabled. \
            Try reinstalling or contact the creator",
            );
        });
    }
}
