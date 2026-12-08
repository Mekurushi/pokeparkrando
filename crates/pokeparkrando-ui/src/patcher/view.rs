use eframe::egui;

use super::presentation::{
    ImportPresentation, OperationProgress, OriginalPresentationReadiness,
    OriginalSelectionPresentation, OutputPresentation, PatchActionBlockReason, PatcherReady,
    PatcherScreen, PatcherStep, ProgressUnit,
};
use crate::ui::progress_fraction;

pub(super) enum PatcherAction {
    ImportOriginal,
    SelectPatchFile,
    SelectOriginal(pokeparkrando_core::GameId),
    CreatePatchedIso,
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
                let patch_file_action = Self::show_patch_file_step(ui, ready);
                ui.add_space(8.0);
                let original_action = Self::show_original_step(ui, ready);
                ui.add_space(8.0);
                let output_action = Self::show_output_step(ui, ready);
                patch_file_action.or(original_action).or(output_action)
            }
            PatcherScreen::Failed => {
                Self::show_failed(ui);
                None
            }
        }
    }

    fn show_patch_file_step(ui: &mut egui::Ui, ready: &PatcherReady<'_>) -> Option<PatcherAction> {
        let mut action = None;
        let _step = ui.group(|ui| {
            Self::show_step_heading(
                ui,
                1,
                "Patch file",
                ready.active_step() == PatcherStep::PatchFile,
                ready.patch_file().is_some().then_some("Ready"),
            );
            if ready.patch_file().is_none() {
                let _description =
                    ui.label("Select the .appkprk file generated from the Archipelago world");
            }
            ui.add_space(4.0);
            if ui
                .add_enabled(
                    ready.select_patch_file_enabled(),
                    egui::Button::new(if ready.patch_file().is_some() {
                        "Choose another file..."
                    } else {
                        "Choose patch file..."
                    }),
                )
                .clicked()
            {
                action = Some(PatcherAction::SelectPatchFile);
            }
            if let Some(patch_file) = ready.patch_file() {
                ui.add_space(4.0);
                let _path = ui.label(patch_file.path().display().to_string());
                let _summary = ui.label(format!(
                    "Player: {}  -  Seed: {}",
                    patch_file.player_name(),
                    patch_file.seed()
                ));
            }
        });
        action
    }

    fn show_original_step(ui: &mut egui::Ui, ready: &PatcherReady<'_>) -> Option<PatcherAction> {
        let mut action = None;
        let _step = ui.group(|ui| {
            Self::show_step_heading(
                ui,
                2,
                "Original game",
                ready.active_step() == PatcherStep::Original,
                ready.original_selected().then_some("Ready"),
            );
            let _description = ui.label(
                "Imported originals are stored in the workspace and can be reused for future patches",
            );
            ui.add_space(4.0);
            match ready.import() {
                ImportPresentation::Idle { action_enabled } => {
                    if ui
                        .add_enabled(*action_enabled, egui::Button::new("Import original ISO..."))
                        .clicked()
                    {
                        action = Some(PatcherAction::ImportOriginal);
                    }
                }
                ImportPresentation::Running(progress) => {
                    Self::show_operation_progress(ui, progress);
                }
            }
            ui.add_space(4.0);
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
                                let _status = ui.weak("Not imported");
                            }
                            OriginalPresentationReadiness::Invalid => {
                                let _status =
                                    ui.colored_label(ui.visuals().error_fg_color, "Invalid");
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
                                    action = Some(PatcherAction::SelectOriginal(
                                        original.game_id().clone(),
                                    ));
                                }
                            }
                            OriginalSelectionPresentation::Unavailable => {
                                let _empty = ui.label("");
                            }
                        }
                        ui.end_row();
                    }
                });
        });
        action
    }

    fn show_output_step(ui: &mut egui::Ui, ready: &PatcherReady<'_>) -> Option<PatcherAction> {
        let mut action = None;
        let _step = ui.group(|ui| {
            Self::show_step_heading(
                ui,
                3,
                "Create patched ISO",
                ready.active_step() == PatcherStep::Output,
                match ready.output() {
                    OutputPresentation::Running(_) => Some("In progress"),
                    OutputPresentation::Completed { .. } => Some("Complete"),
                    OutputPresentation::Blocked(_) | OutputPresentation::Ready => None,
                },
            );
            match ready.output() {
                OutputPresentation::Blocked(reason) => {
                    let _guidance = ui.weak(Self::blocked_reason_text(*reason));
                    ui.add_space(4.0);
                    let _button = ui.add_enabled(false, egui::Button::new("Create patched ISO..."));
                }
                OutputPresentation::Ready => {
                    let _guidance = ui.label(
                        "Create a patched ISO using the selected patch file and original game",
                    );
                    ui.add_space(4.0);
                    if ui.button("Create patched ISO...").clicked() {
                        action = Some(PatcherAction::CreatePatchedIso);
                    }
                }
                OutputPresentation::Running(progress) => {
                    Self::show_operation_progress(ui, progress);
                    let _guidance = ui.weak("Keep this application open until patching finishes");
                }
                OutputPresentation::Completed { destination } => {
                    let _message = ui.strong("Patched ISO created successfully");
                    let _destination = ui.monospace(destination.display().to_string());
                }
            }
        });
        action
    }

    fn show_operation_progress(ui: &mut egui::Ui, progress: &OperationProgress) {
        match progress {
            OperationProgress::Indeterminate { label } => {
                let _status = ui.horizontal(|ui| {
                    let _spinner = ui.spinner();
                    let _label = ui.label(*label);
                });
            }
            OperationProgress::Determinate {
                label,
                completed,
                total,
                unit,
            } => {
                let value = progress_fraction(*completed, *total);
                let text = match unit {
                    ProgressUnit::Bytes => {
                        format!("{label}: {completed} / {total} bytes")
                    }
                    ProgressUnit::Items => format!("{label}: {completed} / {total}"),
                    ProgressUnit::Percent => format!("{label}: {completed}% / {total}%"),
                };
                let _progress = ui.add(egui::ProgressBar::new(value).text(text));
            }
        }
    }

    fn show_step_heading(
        ui: &mut egui::Ui,
        number: usize,
        title: &str,
        active: bool,
        status: Option<&str>,
    ) {
        let _heading = ui.horizontal(|ui| {
            let text = egui::RichText::new(format!("{number}. {title}"))
                .strong()
                .size(if active { 18.0 } else { 15.0 });
            let _title = ui.label(text);
            if let Some(status) = status {
                let _status = ui.weak(status);
            }
        });
    }

    fn blocked_reason_text(reason: PatchActionBlockReason) -> &'static str {
        match reason {
            PatchActionBlockReason::PatchFileAndOriginalRequired => {
                "Choose a patch file and select an imported original game first"
            }
            PatchActionBlockReason::PatchFileRequired => "Choose a patch file first",
            PatchActionBlockReason::OriginalRequired => "Select or import an original game first",
            PatchActionBlockReason::Busy => "Another operation is currently in progress",
        }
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
