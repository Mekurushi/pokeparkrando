use std::io;
use std::path::{Path, PathBuf};

use crate::bundled_project::BundledProject;
use crate::entrance;
use crate::error::{
    BuildPatchError, BundledProjectError, EntranceConfigError, ImportOriginalError,
};
use crate::original::{
    ImportOriginalProgress, OriginalReadiness, import_original, original_readiness,
};
use crate::parkforge::{
    self, BuildConfig, BuildConfigValue, BuildDiagnostic, BuildProgress, GameId, RebuildProgress,
};
use crate::{Appkprk, Goal};

pub enum PatchProgress {
    Preparing,
    Building(BuildProgress),
    Rebuild(RebuildProgress),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AdditionalPatchConfig {
    remove_transition_cutscenes: bool,
    skip_unlock_scenes: bool,
    finish_attractions_early: bool,
}

impl Default for AdditionalPatchConfig {
    fn default() -> Self {
        Self {
            remove_transition_cutscenes: true,
            skip_unlock_scenes: false,
            finish_attractions_early: true,
        }
    }
}

impl AdditionalPatchConfig {
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_remove_transition_cutscenes(mut self, enabled: bool) -> Self {
        self.remove_transition_cutscenes = enabled;
        self
    }

    #[must_use]
    pub fn with_skip_unlock_scenes(mut self, enabled: bool) -> Self {
        self.skip_unlock_scenes = enabled;
        self
    }

    #[must_use]
    pub fn with_finish_attractions_early(mut self, enabled: bool) -> Self {
        self.finish_attractions_early = enabled;
        self
    }

    pub fn skip_unlock_scenes(&self) -> bool {
        self.skip_unlock_scenes
    }

    pub fn remove_transition_cutscenes(&self) -> bool {
        self.remove_transition_cutscenes
    }

    pub fn finish_attractions_early(&self) -> bool {
        self.finish_attractions_early
    }
}

#[derive(Debug)]
pub struct Patcher {
    workspace_root: PathBuf,
    project: BundledProject,
}

impl Patcher {
    #[allow(
        clippy::too_many_lines,
        reason = "keeping build configuration mappings together makes them easier to audit"
    )]
    pub fn build_config(
        appkprk: &Appkprk,
        additional_config: &AdditionalPatchConfig,
    ) -> Result<BuildConfig, EntranceConfigError> {
        let mut config = BuildConfig::from_iter([
            (
                "PLAYER_NAME".to_owned(),
                BuildConfigValue::String(appkprk.player_name().to_owned()),
            ),
            (
                "BATTLE_COUNT".to_owned(),
                BuildConfigValue::Integer(appkprk.options().required_battle_count().cast_signed()),
            ),
            (
                "GOAL".to_owned(),
                BuildConfigValue::Integer(match appkprk.options().goal() {
                    Goal::Mew => 0,
                    Goal::Postgame => 1,
                }),
            ),
            (
                "EACH_ZONE".to_owned(),
                BuildConfigValue::Boolean(appkprk.options().each_zone()),
            ),
            (
                "SKYGARDEN_PRISMA_COUNT".to_owned(),
                BuildConfigValue::Integer(appkprk.options().required_prisma_count().cast_signed()),
            ),
            (
                "SHOULD_PRINT_AP_BUFFER".to_owned(),
                BuildConfigValue::Boolean(appkprk.options().show_client_text_ingame()),
            ),
            (
                "FPS_ENHANCEMENT".to_owned(),
                BuildConfigValue::Boolean(appkprk.options().fps_enhancement_patch()),
            ),
            (
                "HARDER_ENEMY_AI".to_owned(),
                BuildConfigValue::Boolean(appkprk.options().harder_enemy_ai()),
            ),
            (
                "UNLOCK_FAST_TRAVEL_WITH_TAXI_STOP".to_owned(),
                BuildConfigValue::Boolean(appkprk.options().unlock_fast_travel_with_taxi_stop()),
            ),
            (
                "REMOVE_ERRAND_POWER_COMP_LOCATIONS".to_owned(),
                BuildConfigValue::Boolean(appkprk.options().remove_errand_power_comp_locations()),
            ),
            (
                "REMOVE_TRANSITION_CUTSCENES".to_owned(),
                BuildConfigValue::Boolean(additional_config.remove_transition_cutscenes()),
            ),
            (
                "SKIP_UNLOCK_SCENES".to_owned(),
                BuildConfigValue::Boolean(additional_config.skip_unlock_scenes()),
            ),
            (
                "FINISH_ATTRACTIONS_EARLY".to_owned(),
                BuildConfigValue::Boolean(additional_config.finish_attractions_early()),
            ),
            (
                "PATCHER_VERSION_MAJOR".to_owned(),
                BuildConfigValue::Integer(
                    env!("CARGO_PKG_VERSION_MAJOR").parse().unwrap_or_default(),
                ),
            ),
            (
                "PATCHER_VERSION_MINOR".to_owned(),
                BuildConfigValue::Integer(
                    env!("CARGO_PKG_VERSION_MINOR").parse().unwrap_or_default(),
                ),
            ),
            (
                "PATCHER_VERSION_PATCH".to_owned(),
                BuildConfigValue::Integer(
                    env!("CARGO_PKG_VERSION_PATCH").parse().unwrap_or_default(),
                ),
            ),
        ]);

        for (entrance, exit) in appkprk.entrances() {
            if let Some(prefix) = entrance::config_prefix(entrance) {
                let zone_data =
                    entrance::zone_data(exit).ok_or_else(|| EntranceConfigError::UnknownExit {
                        entrance: entrance.clone(),
                        exit: exit.clone(),
                    })?;

                drop(config.insert(
                    format!("{prefix}_ZONE"),
                    BuildConfigValue::Integer(zone_data.zone),
                ));
                drop(config.insert(
                    format!("{prefix}_AREA"),
                    BuildConfigValue::Integer(zone_data.area),
                ));
                drop(config.insert(
                    format!("{prefix}_POSITION"),
                    BuildConfigValue::Integer(zone_data.position),
                ));
            } else if let Some(prefix) = entrance::attraction_config_prefix(entrance) {
                let attraction_id = entrance::attraction_id(exit).ok_or_else(|| {
                    EntranceConfigError::UnknownExit {
                        entrance: entrance.clone(),
                        exit: exit.clone(),
                    }
                })?;

                drop(config.insert(
                    format!("{prefix}_ID"),
                    BuildConfigValue::Integer(attraction_id),
                ));
            }
        }

        Ok(config)
    }

    pub fn load(workspace_root: impl Into<PathBuf>) -> Result<Self, BundledProjectError> {
        Ok(Self {
            workspace_root: workspace_root.into(),
            project: BundledProject::load()?,
        })
    }

    pub fn supported_game_ids(&self) -> impl Iterator<Item = &GameId> {
        self.project.game_ids()
    }

    pub fn workspace_root(&self) -> &Path {
        &self.workspace_root
    }

    pub fn game_display_name(&self, game_id: &GameId) -> Option<&str> {
        self.project.game_display_name(game_id)
    }

    pub fn patch_to_iso<P, D>(
        &self,
        game_id: &GameId,
        config: BuildConfig,
        destination_iso: &Path,
        mut progress: P,
        diagnostics: D,
    ) -> Result<PathBuf, BuildPatchError>
    where
        P: FnMut(PatchProgress),
        D: for<'a> FnMut(BuildDiagnostic<'a>),
    {
        progress(PatchProgress::Preparing);
        let sources = BundledProject::materialize_sources()
            .map_err(|source| BuildPatchError::PrepareSources { source })?;

        let original = self.workspace_root.join("original").join(game_id.as_str());
        let build_root = tempfile::Builder::new()
            .prefix("pokeparkrando-build-")
            .tempdir()
            .map_err(BuildPatchError::CreateTemporaryBuild)?;
        let build_destination = build_root.path().join(game_id.as_str());
        let shared_sources = sources.shared();
        let revision_sources = sources.revision(game_id);
        let source_mounts = self.project.source_mounts(game_id).unwrap_or_default();
        parkforge::build_with_paths(
            &original,
            &shared_sources,
            &revision_sources,
            source_mounts,
            &build_destination,
            config,
            |build_progress| progress(PatchProgress::Building(build_progress)),
            diagnostics,
        )
        .map_err(|source| BuildPatchError::Build {
            game_id: game_id.clone(),
            destination: build_destination.clone(),
            source: Box::new(source),
        })?;
        let game_title = self.project.game_title();
        parkforge::rebuild_with_paths(
            &build_destination,
            destination_iso,
            self.project.disc_metadata(&game_title),
            |rebuild_progress| {
                progress(PatchProgress::Rebuild(rebuild_progress));
            },
        )
        .map_err(|source| BuildPatchError::Rebuild {
            destination: destination_iso.to_path_buf(),
            source: Box::new(source),
        })?;

        Ok(destination_iso.to_path_buf())
    }

    pub fn original_readiness(&self, game_id: &GameId) -> io::Result<OriginalReadiness> {
        original_readiness(&self.workspace_root, game_id)
    }

    pub fn import_original<F>(
        &self,
        input_iso: &Path,
        progress: F,
    ) -> Result<GameId, ImportOriginalError>
    where
        F: FnMut(ImportOriginalProgress),
    {
        let supported_game_ids = self.project.game_ids().cloned().collect::<Vec<_>>();
        import_original(
            &self.workspace_root,
            input_iso,
            &supported_game_ids,
            progress,
        )
    }
}
