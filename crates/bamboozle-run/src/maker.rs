use crate::brought::Brought;

/// One vendor a person can choose, as they are asked.
/// Contract: docs/contracts/face.md
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Maker {
    /// The vendor's name as the user reads it.
    pub name: String,
    /// The file the person brings; none when the tool fetches it itself.
    pub brought: Option<Brought>,
}
