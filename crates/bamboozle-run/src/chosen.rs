use crate::tick::Tick;

/// What a person answers when they are asked which filaments they want.
/// Contract: docs/contracts/face.md
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Chosen {
    /// They went on with these ticks.
    Ticks(Vec<Tick>),
    /// They went back to what they were asked before.
    Back,
    /// They left.
    Left,
}
