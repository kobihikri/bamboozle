use crate::answer::Answer;
use crate::change::Change;
use crate::files::Files;
use crate::plan::Plan;
use crate::studio::Studio;

/// Applies a plan's changes to the user's filament folder, or reports what
/// applying them would do.
/// Contract: docs/contracts/preset-writer.md
pub trait PresetWriter {
    /// Applies one change, whole or not at all, and names the files touched.
    fn apply(&self, studio: &Studio, change: &Change) -> Answer<Files>;
    /// Per change of the plan, whether the folder now holds what it says.
    fn verify(&self, studio: &Studio, plan: &Plan) -> Answer<Vec<bool>>;
}
