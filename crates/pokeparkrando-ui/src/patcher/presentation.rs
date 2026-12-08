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
    select_patch_file_enabled: bool,
    import_original_enabled: bool,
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
    patch_enabled: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum OriginalPresentationReadiness {
    Ready,
    Missing,
    Invalid,
    Unavailable,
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
            PatcherState::Ready { .. } => Self::Ready(PatcherReady {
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
                            patch_enabled: can_patch(
                                readiness,
                                patch_file.is_some(),
                                actions_enabled,
                            ),
                        }
                    })
                    .collect(),
                select_patch_file_enabled: actions_enabled,
                import_original_enabled: actions_enabled,
            }),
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

    pub(super) fn select_patch_file_enabled(&self) -> bool {
        self.select_patch_file_enabled
    }

    pub(super) fn import_original_enabled(&self) -> bool {
        self.import_original_enabled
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

    pub(super) fn patch_enabled(&self) -> bool {
        self.patch_enabled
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

fn can_patch(
    readiness: OriginalPresentationReadiness,
    patch_file_selected: bool,
    actions_enabled: bool,
) -> bool {
    actions_enabled && patch_file_selected && readiness == OriginalPresentationReadiness::Ready
}
