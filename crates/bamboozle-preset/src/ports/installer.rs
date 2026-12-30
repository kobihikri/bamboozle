//! The install stage: a custom filament placed where Studio keeps them.

use crate::{Preset, Refusal};

/// Places a standalone custom filament in Studio's user presets.
pub trait Installer {
    fn install(&self, identified: &Preset) -> Result<(), Refusal>;
}
