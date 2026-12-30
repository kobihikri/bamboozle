use crate::refusal::Refusal;

/// What became of one change of a plan.
/// Contract: docs/contracts/run.md
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fate {
    /// Written, and found as written.
    Done,
    /// Refused by the writer, or not found afterwards, with the reason.
    Failed(Refusal),
    /// Never asked of the writer.
    NotTried,
}
