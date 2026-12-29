//! The resolve stage: a preset's ancestry found among Studio's system profiles.

use crate::{Preset, Refusal};

/// Resolves the ancestors a preset inherits from, nearest parent first.
pub trait ProfileLibrary {
    fn chain(&self, preset: &Preset) -> Result<Vec<Preset>, Refusal>;
}
