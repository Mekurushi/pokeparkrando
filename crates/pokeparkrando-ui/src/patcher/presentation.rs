use std::path::Path;

use pokeparkrando_core::{GameId, OriginalReadiness};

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
    import_original_enabled: bool,
    patch_action_block_reason: Option<PatchActionBlockReason>,
}

pub(super) struct PatchFilePresentation<'a> {
    path: &'a Path,
    player_name: &'a str,
    seed: &'a str,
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

impl<'a> PatcherScreen<'a> {
    pub(super) fn project(
        state: &'a PatcherState,
        patch_file: Option<&'a PatchFileState>,
        actions_enabled: bool,
    ) -> Self {
        match state {
            PatcherState::Unavailable => Self::Unavailable,
            PatcherState::Failed => Self::Failed,
            PatcherState::Ready { .. } => {
                let patch_file_selected = patch_file.is_some();
                let original_selected = state.selected_original().is_some();
                Self::Ready(PatcherReady {
                    patch_file: patch_file.map(PatchFilePresentation::from),
                    originals: state
                        .originals()
                        .expect("ready patcher state must expose its originals")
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
                                    state.selected_original() == Some(original.game_id()),
                                    actions_enabled,
                                ),
                            }
                        })
                        .collect(),
                    active_step: active_step(patch_file_selected, original_selected),
                    original_selected,
                    select_patch_file_enabled: actions_enabled,
                    import_original_enabled: actions_enabled,
                    patch_action_block_reason: patch_action_block_reason(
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

    pub(super) fn import_original_enabled(&self) -> bool {
        self.import_original_enabled
    }

    pub(super) fn patch_action_enabled(&self) -> bool {
        self.patch_action_block_reason.is_none()
    }

    pub(super) fn patch_action_block_reason(&self) -> Option<PatchActionBlockReason> {
        self.patch_action_block_reason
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

fn active_step(patch_file_selected: bool, original_selected: bool) -> PatcherStep {
    if !patch_file_selected {
        PatcherStep::PatchFile
    } else if !original_selected {
        PatcherStep::Original
    } else {
        PatcherStep::Output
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
