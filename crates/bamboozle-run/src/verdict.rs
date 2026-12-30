/// What a person said to a plan they were shown.
/// Contract: docs/contracts/face.md
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Apply the plan.
    Approved,
    /// Return to choosing.
    Back,
    /// Leave without writing anything.
    Quit,
}
