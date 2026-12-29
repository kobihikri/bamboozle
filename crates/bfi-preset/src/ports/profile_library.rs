//! The resolve stage: a preset's ancestry found among Studio's system profiles.

use crate::Preset;

/// Resolves the ancestors a preset inherits from, nearest parent first.
pub trait ProfileLibrary {
    fn chain(&self, preset: &Preset) -> Vec<Preset>;
}
