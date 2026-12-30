//! The flatten stage: a preset and its ancestors merged into one explicit preset.

use crate::Preset;

/// Merges a preset with the chain it inherits from, nearest parent first.
/// Contract: docs/contracts/preset-files.md
pub trait Flattener {
    fn flatten(&self, preset: &Preset, chain: &[Preset]) -> Preset;
}
