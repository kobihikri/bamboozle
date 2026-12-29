//! The journal: the one port every decision of an import is recorded through.

use crate::Preset;

/// Records one row naming the stage that acted and the preset it acted on.
pub trait Journal {
    fn record(&self, stage: &str, preset: &Preset);
}
