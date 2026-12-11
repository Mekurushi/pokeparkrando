#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct PatcherLocalOptions {
    remove_transition_cutscenes: bool,
    skip_unlock_scenes: bool,
}

impl Default for PatcherLocalOptions {
    fn default() -> Self {
        Self {
            remove_transition_cutscenes: true,
            skip_unlock_scenes: false,
        }
    }
}

impl PatcherLocalOptions {
    pub(super) fn remove_transition_cutscenes(&self) -> bool {
        self.remove_transition_cutscenes
    }

    pub(super) fn set_remove_transition_cutscenes(&mut self, value: bool) {
        self.remove_transition_cutscenes = value;
    }

    pub(super) fn skip_unlock_scenes(&self) -> bool {
        self.skip_unlock_scenes
    }

    pub(super) fn set_skip_unlock_scenes(&mut self, value: bool) {
        self.skip_unlock_scenes = value;
    }

    pub(super) fn additional_config(&self) -> pokeparkrando_core::AdditionalPatchConfig {
        pokeparkrando_core::AdditionalPatchConfig::new()
            .with_remove_transition_cutscenes(self.remove_transition_cutscenes)
            .with_skip_unlock_scenes(self.skip_unlock_scenes)
    }
}
