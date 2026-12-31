use crate::tick::Tick;

/// What a person answers when they are asked which filaments they want.
/// Contract: docs/contracts/face.md
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Chosen {
    /// They went on with these ticks.
    Ticks(Vec<Tick>),
    /// They went on, for these installed presets to be removed.
    Gone(Vec<String>),
    /// They went back to what they were asked before.
    Back,
    /// They left.
    Left,
}
