//! The identify stage: a flattened preset made a standalone custom filament.

use crate::Preset;

/// Names a flattened preset, gives it its own id and strips what marks it a child.
pub trait Identity {
    fn identify(&self, flat: &Preset) -> Preset;
}
