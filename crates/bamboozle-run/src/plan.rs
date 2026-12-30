use crate::change::Change;

/// Everything a run will do to the folder, in the order it will do it.
/// Contract: docs/contracts/preset-writer.md
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    /// The changes, each applied and verified on its own.
    pub changes: Vec<Change>,
}
