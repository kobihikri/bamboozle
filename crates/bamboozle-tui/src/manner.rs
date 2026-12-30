use crate::marks::Marks;

/// How a run is shown, chosen once when it starts: its marks, whether it
/// goes without colour, and whether it is a dry run.
/// Contract: docs/contracts/screen.md
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Manner {
    /// The set of marks every screen is drawn with.
    pub marks: Marks,
    /// Whether every cell keeps the terminal's own colours.
    pub plain: bool,
    /// Whether the run writes nothing, which every state then says.
    pub dry_run: bool,
}
