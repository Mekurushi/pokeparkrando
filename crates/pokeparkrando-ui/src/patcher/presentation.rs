use std::path::Path;

use pokeparkrando_core::{
    BuildProgress, GameId, ImportOriginalProgress, OriginalReadiness, PatchProgress,
    RebuildProgress,
};

use super::import::ImportState;
use super::local_options::PatcherLocalOptions;
use super::patch::PatchState;
use super::patch_file::PatchFileState;
use super::state::{OriginalStatusReadiness, PatcherState};

pub(super) enum PatcherScreen<'a> {
    Unavailable,
    Ready(PatcherReady<'a>),
    Failed,
}

pub(super) struct PatcherReady<'a> {
    patch_file: Option<PatchFilePresentation<'a>>,
    originals: Vec<OriginalPresentation<'a>>,
    active_step: PatcherStep,
    original_selected: bool,
    select_patch_file_enabled: bool,
    local_options: LocalOptionsPresentation,
    import: ImportPresentation,
    output: OutputPresentation<'a>,
}

pub(super) struct PatchFilePresentation<'a> {
    path: &'a Path,
    player_name: &'a str,
    seed: &'a str,
}

pub(super) struct LocalOptionsPresentation {
    options: PatcherLocalOptions,
    enabled: bool,
}

pub(super) struct OriginalPresentation<'a> {
    game_id: &'a GameId,
    name: String,
    readiness: OriginalPresentationReadiness,
    selection: OriginalSelectionPresentation,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum OriginalPresentationReadiness {
    Ready,
    Missing,
    Invalid,
    Unavailable,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum OriginalSelectionPresentation {
    Unavailable,
    Available { selected: bool, enabled: bool },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum PatcherStep {
    PatchFile,
    Original,
    Output,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum PatchActionBlockReason {
    PatchFileAndOriginalRequired,
    PatchFileRequired,
    OriginalRequired,
    Busy,
}

pub(super) enum ImportPresentation {
    Idle { action_enabled: bool },
    Running(OperationProgress),
}

pub(super) enum OutputPresentation<'a> {
    Blocked(PatchActionBlockReason),
    Ready,
    Running(OperationProgress),
    Completed { destination: &'a Path },
}

pub(super) enum OperationProgress {
    Indeterminate {
        label: &'static str,
    },
    Determinate {
        label: &'static str,
        completed: u64,
        total: u64,
        unit: ProgressUnit,
    },
}

#[derive(Clone, Copy)]
pub(super) enum ProgressUnit {
    Bytes,
    Items,
    Percent,
}

impl<'a> PatcherScreen<'a> {
    pub(super) fn project(
        state: &'a PatcherState,
        patch_file: Option<&'a PatchFileState>,
        import: &'a ImportState,
        patch: &'a PatchState,
        local_options: &PatcherLocalOptions,
    ) -> Self {
        match state {
            PatcherState::Unavailable => Self::Unavailable,
            PatcherState::Failed => Self::Failed,
            PatcherState::Ready {
                originals,
                selected_original,
                ..
            } => {
                let patch_file_selected = patch_file.is_some();
                let original_selected = selected_original.is_some();
                let actions_enabled = !import.is_importing() && !patch.is_patching();
                Self::Ready(PatcherReady {
                    patch_file: patch_file.map(PatchFilePresentation::from),
                    originals: originals
                        .iter()
                        .map(|original| {
                            let readiness = original.readiness().into();
                            OriginalPresentation {
                                game_id: original.game_id(),
                                name: original.display_name().map_or_else(
                                    || original.game_id().as_str().to_owned(),
                                    |name| format!("{name} ({})", original.game_id()),
                                ),
                                readiness,
                                selection: selection_presentation(
                                    readiness,
                                    selected_original.as_ref() == Some(original.game_id()),
                                    actions_enabled,
                                ),
                            }
                        })
                        .collect(),
                    active_step: active_step(
                        patch_file_selected,
                        original_selected,
                        if patch.is_patching() || patch.completed_destination().is_some() {
                            PatcherActivity::Output
                        } else if import.is_importing() {
                            PatcherActivity::Importing
                        } else {
                            PatcherActivity::Idle
                        },
                    ),
                    original_selected,
                    select_patch_file_enabled: actions_enabled,
                    local_options: LocalOptionsPresentation {
                        options: local_options.clone(),
                        enabled: actions_enabled,
                    },
                    import: project_import(import, actions_enabled),
                    output: project_output(
                        patch,
                        original_selected,
                        patch_file_selected,
                        actions_enabled,
                    ),
                })
            }
        }
    }
}

impl<'a> PatcherReady<'a> {
    pub(super) fn patch_file(&self) -> Option<&PatchFilePresentation<'a>> {
        self.patch_file.as_ref()
    }

    pub(super) fn originals(&self) -> &[OriginalPresentation<'a>] {
        &self.originals
    }

    pub(super) fn active_step(&self) -> PatcherStep {
        self.active_step
    }

    pub(super) fn original_selected(&self) -> bool {
        self.original_selected
    }

    pub(super) fn select_patch_file_enabled(&self) -> bool {
        self.select_patch_file_enabled
    }

    pub(super) fn local_options(&self) -> &LocalOptionsPresentation {
        &self.local_options
    }

    pub(super) fn import(&self) -> &ImportPresentation {
        &self.import
    }

    pub(super) fn output(&self) -> &OutputPresentation<'a> {
        &self.output
    }
}

impl LocalOptionsPresentation {
    pub(super) fn options(&self) -> &PatcherLocalOptions {
        &self.options
    }

    pub(super) fn enabled(&self) -> bool {
        self.enabled
    }
}

impl<'a> From<&'a PatchFileState> for PatchFilePresentation<'a> {
    fn from(patch_file: &'a PatchFileState) -> Self {
        Self {
            path: patch_file.path(),
            player_name: patch_file.contents().player_name(),
            seed: patch_file.contents().seed(),
        }
    }
}

impl PatchFilePresentation<'_> {
    pub(super) fn path(&self) -> &Path {
        self.path
    }

    pub(super) fn player_name(&self) -> &str {
        self.player_name
    }

    pub(super) fn seed(&self) -> &str {
        self.seed
    }
}

impl OriginalPresentation<'_> {
    pub(super) fn game_id(&self) -> &GameId {
        self.game_id
    }

    pub(super) fn name(&self) -> &str {
        &self.name
    }

    pub(super) fn readiness(&self) -> OriginalPresentationReadiness {
        self.readiness
    }

    pub(super) fn selection(&self) -> OriginalSelectionPresentation {
        self.selection
    }
}

impl From<OriginalStatusReadiness> for OriginalPresentationReadiness {
    fn from(readiness: OriginalStatusReadiness) -> Self {
        match readiness {
            OriginalStatusReadiness::Available(OriginalReadiness::Ready) => Self::Ready,
            OriginalStatusReadiness::Available(OriginalReadiness::Missing) => Self::Missing,
            OriginalStatusReadiness::Available(OriginalReadiness::Invalid) => Self::Invalid,
            OriginalStatusReadiness::Unavailable => Self::Unavailable,
        }
    }
}

fn patch_action_block_reason(
    original_selected: bool,
    patch_file_selected: bool,
    actions_enabled: bool,
) -> Option<PatchActionBlockReason> {
    if !actions_enabled {
        return Some(PatchActionBlockReason::Busy);
    }
    match (patch_file_selected, original_selected) {
        (false, false) => Some(PatchActionBlockReason::PatchFileAndOriginalRequired),
        (false, true) => Some(PatchActionBlockReason::PatchFileRequired),
        (true, false) => Some(PatchActionBlockReason::OriginalRequired),
        (true, true) => None,
    }
}

#[derive(Clone, Copy)]
enum PatcherActivity {
    Idle,
    Importing,
    Output,
}

fn active_step(
    patch_file_selected: bool,
    original_selected: bool,
    activity: PatcherActivity,
) -> PatcherStep {
    match activity {
        PatcherActivity::Importing => PatcherStep::Original,
        PatcherActivity::Idle if !patch_file_selected => PatcherStep::PatchFile,
        PatcherActivity::Idle if !original_selected => PatcherStep::Original,
        PatcherActivity::Output | PatcherActivity::Idle => PatcherStep::Output,
    }
}

fn project_import(import: &ImportState, action_enabled: bool) -> ImportPresentation {
    if !import.is_importing() {
        return ImportPresentation::Idle { action_enabled };
    }
    let progress = match import.progress() {
        Some(ImportOriginalProgress::Disc { completed, total }) => OperationProgress::Determinate {
            label: "Extracting disc",
            completed,
            total,
            unit: ProgressUnit::Bytes,
        },
        Some(ImportOriginalProgress::Archives {
            completed,
            discovered,
        }) => OperationProgress::Determinate {
            label: "Extracting archives",
            completed: u64::try_from(completed).unwrap_or(u64::MAX),
            total: u64::try_from(discovered).unwrap_or(u64::MAX),
            unit: ProgressUnit::Items,
        },
        None => OperationProgress::Indeterminate {
            label: "Preparing import...",
        },
    };
    ImportPresentation::Running(progress)
}

fn project_output(
    patch: &PatchState,
    original_selected: bool,
    patch_file_selected: bool,
    actions_enabled: bool,
) -> OutputPresentation<'_> {
    if let Some(destination) = patch.completed_destination() {
        return OutputPresentation::Completed { destination };
    }
    if patch.is_patching() {
        return OutputPresentation::Running(project_patch_progress(patch.progress()));
    }
    match patch_action_block_reason(original_selected, patch_file_selected, actions_enabled) {
        Some(reason) => OutputPresentation::Blocked(reason),
        None => OutputPresentation::Ready,
    }
}

fn project_patch_progress(progress: Option<&PatchProgress>) -> OperationProgress {
    match progress {
        None => OperationProgress::Indeterminate {
            label: "Starting patch...",
        },
        Some(PatchProgress::Preparing) => OperationProgress::Indeterminate {
            label: "Preparing patch...",
        },
        Some(PatchProgress::Building(BuildProgress::CopyingOriginal)) => {
            OperationProgress::Indeterminate {
                label: "Copying original game files...",
            }
        }
        Some(PatchProgress::Building(BuildProgress::Operations { completed, total })) => {
            OperationProgress::Determinate {
                label: "Applying patch",
                completed: u64::try_from(*completed).unwrap_or(u64::MAX),
                total: u64::try_from(*total).unwrap_or(u64::MAX),
                unit: ProgressUnit::Items,
            }
        }
        Some(PatchProgress::Building(BuildProgress::Committing)) => {
            OperationProgress::Indeterminate {
                label: "Finalizing patched game files...",
            }
        }
        Some(PatchProgress::Rebuild(RebuildProgress::Archives { completed, total })) => {
            OperationProgress::Determinate {
                label: "Rebuilding archives",
                completed: u64::try_from(*completed).unwrap_or(u64::MAX),
                total: u64::try_from(*total).unwrap_or(u64::MAX),
                unit: ProgressUnit::Items,
            }
        }
        Some(PatchProgress::Rebuild(RebuildProgress::Disc(progress))) => {
            OperationProgress::Determinate {
                label: "Writing ISO",
                completed: progress.completed(),
                total: progress.total(),
                unit: ProgressUnit::Percent,
            }
        }
    }
}

fn selection_presentation(
    readiness: OriginalPresentationReadiness,
    selected: bool,
    actions_enabled: bool,
) -> OriginalSelectionPresentation {
    if readiness == OriginalPresentationReadiness::Ready {
        OriginalSelectionPresentation::Available {
            selected,
            enabled: actions_enabled,
        }
    } else {
        OriginalSelectionPresentation::Unavailable
    }
}
