//! The identify stage: a flattened preset made a standalone custom filament.

use crate::Preset;

/// Makes of a flattened preset the standalone presets it stands for, one
/// for each printer: named, given the filament's id, stripped of what marks a child.
pub trait Identity {
    fn identify(&self, flat: &Preset) -> Vec<Preset>;
}
