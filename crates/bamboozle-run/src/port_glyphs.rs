use crate::mark::Mark;

/// The only source of marks, so no screen writes one itself.
/// Contract: docs/contracts/clock-and-glyphs.md
pub trait Glyphs {
    /// The text of one mark, one cell wide in the Unicode set.
    fn mark(&self, mark: Mark) -> &'static str;
}
