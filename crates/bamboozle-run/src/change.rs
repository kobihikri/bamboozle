use crate::preset::Preset;

/// One thing a plan does to the user's filament folder.
/// Contract: docs/contracts/preset-writer.md
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    /// Write this preset.
    Add(Preset),
    /// Remove the preset of this name, if this tool installed it.
    Remove(String),
}
