use eframe::egui;

use super::local_options::PatcherLocalOptions;
use super::presentation::{
    ImportPresentation, OperationProgress, OriginalPresentationReadiness,
    OriginalSelectionPresentation, OutputPresentation, PatchActionBlockReason, PatcherReady,
    PatcherScreen, PatcherStep, ProgressUnit,
};
use crate::ui::{StatusTone, copy_button, path_label, progress_fraction, status_label};

#[derive(Clone, Copy)]
enum StepStatus {
    Ready,
    InProgress,
    Complete,
}

pub(super) enum PatcherAction {
    ImportOriginal,
    SelectPatchFile,
    SelectOriginal(pokeparkrando_core::GameId),
    SetLocalOptions(PatcherLocalOptions),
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
                let local_options_action = Self::show_local_options(ui, ready);
                ui.add_space(8.0);
                let original_action = Self::show_original_step(ui, ready);
                ui.add_space(8.0);
                let output_action = Self::show_output_step(ui, ready);
                patch_file_action
                    .or(local_options_action)
                    .or(original_action)
                    .or(output_action)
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
            ui.set_min_width(ui.available_width());
            Self::show_step_heading(
                ui,
                1,
                "Patch file",
                ready.active_step() == PatcherStep::PatchFile,
                ready.patch_file().is_some().then_some(StepStatus::Ready),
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
                let _path = path_label(ui, patch_file.path());
                let _summary = ui.label(format!(
                    "Player: {}  -  Seed: {}",
                    patch_file.player_name(),
                    patch_file.seed()
                ));
            }
        });
        action
    }

    fn show_local_options(ui: &mut egui::Ui, ready: &PatcherReady<'_>) -> Option<PatcherAction> {
        let mut action = None;
        let _section = ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            let _heading = ui.heading("Patcher options");
            let _description = ui
                .label("Options not included in the patch file and do not affect randomizer logic");
            ui.add_space(4.0);

            let local_options = ready.local_options();
            let mut updated_options = local_options.options().clone();
            let mut options_changed = false;
            let mut remove_transition_cutscenes = updated_options.remove_transition_cutscenes();
            if ui
                .add_enabled(
                    local_options.enabled(),
                    egui::Checkbox::new(
                        &mut remove_transition_cutscenes,
                        "Remove transition cutscenes",
                    ),
                )
                .changed()
            {
                updated_options.set_remove_transition_cutscenes(remove_transition_cutscenes);
                options_changed = true;
            }
            let _description = ui.indent("Remove transition cutscenes", |ui| {
                ui.label(
                    egui::RichText::new("Skips cutscenes that play when moving between areas")
                        .weak(),
                )
            });

            ui.add_space(6.0);
            let mut skip_unlock_scenes = updated_options.skip_unlock_scenes();
            if ui
                .add_enabled(
                    local_options.enabled(),
                    egui::Checkbox::new(&mut skip_unlock_scenes, "Skip Pokemon unlock scenes"),
                )
                .changed()
            {
                updated_options.set_skip_unlock_scenes(skip_unlock_scenes);
                options_changed = true;
            }
            let _description = ui.indent("Skip Pokemon unlock scenes", |ui| {
                ui.label(
                    egui::RichText::new("Skips the scenes that play when Pokemon are unlocked")
                        .weak(),
                )
            });

            ui.add_space(6.0);
            let mut finish_attractions_early = updated_options.finish_attractions_early();
            if ui
                .add_enabled(
                    local_options.enabled(),
                    egui::Checkbox::new(&mut finish_attractions_early, "Finish Attractions early"),
                )
                .changed()
            {
                updated_options.set_finish_attractions_early(finish_attractions_early);
                options_changed = true;
            }
            let _description = ui.indent("Finish Attractions early", |ui| {
                ui.label(
                    egui::RichText::new(
                        "Finish Attractions as soon as the target goal is reached, without waiting for the time limit",
                    )
                    .weak(),
                )
            });

            if options_changed {
                action = Some(PatcherAction::SetLocalOptions(updated_options));
            }
        });
        action
    }

    fn show_original_step(ui: &mut egui::Ui, ready: &PatcherReady<'_>) -> Option<PatcherAction> {
        let mut action = None;
        let _step = ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            Self::show_step_heading(
                ui,
                2,
                "Original game",
                ready.active_step() == PatcherStep::Original,
                ready.original_selected().then_some(StepStatus::Ready),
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
            for original in ready.originals() {
                let _row = ui.horizontal_wrapped(|ui| {
                    let game_label = ui.label(original.name());
                    Self::show_original_readiness(ui, original.readiness());
                    if let OriginalSelectionPresentation::Available { selected, enabled } =
                        original.selection()
                        && ui
                            .add_enabled(enabled, egui::RadioButton::new(selected, "Use"))
                            .labelled_by(game_label.id)
                            .clicked()
                    {
                        action = Some(PatcherAction::SelectOriginal(original.game_id().clone()));
                    }
                });
            }
        });
        action
    }

    fn show_output_step(ui: &mut egui::Ui, ready: &PatcherReady<'_>) -> Option<PatcherAction> {
        let mut action = None;
        let _step = ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            Self::show_step_heading(
                ui,
                3,
                "Create patched ISO",
                ready.active_step() == PatcherStep::Output,
                match ready.output() {
                    OutputPresentation::Running(_) => Some(StepStatus::InProgress),
                    OutputPresentation::Completed { .. } => Some(StepStatus::Complete),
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
                    let _message =
                        status_label(ui, "Patched ISO created successfully", StatusTone::Success);
                    let _path = path_label(ui, destination);
                    ui.add_space(4.0);
                    Self::show_copy_path_button(ui, destination);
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
                    ProgressUnit::Bytes => format!(
                        "{label}: {} / {}",
                        Self::format_bytes(*completed),
                        Self::format_bytes(*total)
                    ),
                    ProgressUnit::Items => format!("{label}: {completed} / {total}"),
                    ProgressUnit::Percent => format!("{label}: {:.0}%", value * 100.0),
                };
                let _progress = ui.add(
                    egui::ProgressBar::new(value)
                        .desired_width(ui.available_width())
                        .text(text),
                );
            }
        }
    }

    #[allow(clippy::cast_precision_loss)]
    fn format_bytes(bytes: u64) -> String {
        const KIB: u64 = 1_024;
        const MIB: u64 = KIB * 1_024;
        const GIB: u64 = MIB * 1_024;

        if bytes < KIB {
            format!("{bytes} B")
        } else if bytes < MIB {
            format!("{:.1} KiB", bytes as f64 / KIB as f64)
        } else if bytes < GIB {
            format!("{:.1} MiB", bytes as f64 / MIB as f64)
        } else {
            format!("{:.1} GiB", bytes as f64 / GIB as f64)
        }
    }

    fn show_step_heading(
        ui: &mut egui::Ui,
        number: usize,
        title: &str,
        active: bool,
        status: Option<StepStatus>,
    ) {
        let _heading = ui.horizontal(|ui| {
            let _title = ui.heading(format!("{number}. {title}"));
            if active {
                let _current = status_label(ui, "Current", StatusTone::Accent);
            }
            if let Some(status) = status {
                let (text, tone) = match status {
                    StepStatus::Ready => ("Ready", StatusTone::Success),
                    StepStatus::InProgress => ("In progress", StatusTone::Accent),
                    StepStatus::Complete => ("Complete", StatusTone::Success),
                };
                let _status = status_label(ui, text, tone);
            }
        });
    }

    fn show_original_readiness(ui: &mut egui::Ui, readiness: OriginalPresentationReadiness) {
        match readiness {
            OriginalPresentationReadiness::Ready => {
                let _status = status_label(ui, "Ready", StatusTone::Success);
            }
            OriginalPresentationReadiness::Missing => {
                let _status = status_label(ui, "Not imported", StatusTone::Neutral);
            }
            OriginalPresentationReadiness::Invalid => {
                let _status = status_label(ui, "Invalid - import again", StatusTone::Error);
            }
            OriginalPresentationReadiness::Unavailable => {
                let _status = status_label(ui, "Unavailable - check workspace", StatusTone::Error);
            }
        }
    }

    fn show_copy_path_button(ui: &mut egui::Ui, path: &std::path::Path) {
        let text = path.display().to_string();
        let _copy = copy_button(ui, ("output-path-copied", path), &text, "Copy output path");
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
            ui.set_min_width(ui.available_width());
            let _heading = ui.heading(
                egui::RichText::new("Patcher unavailable").color(ui.visuals().error_fg_color),
            );
            let _description = ui.label(
                "Patch data could not be loaded. Patching is disabled. \
            Try reinstalling or contact the creator",
            );
        });
    }
}
