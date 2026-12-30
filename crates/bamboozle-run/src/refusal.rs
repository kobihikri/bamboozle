/// Why a port did not answer, in words a person can act on.
/// Contract: docs/contracts/run.md
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// What was refused and why.
    pub reason: String,
    /// The way on, when there is one: what the person can do next.
    pub way_on: Option<String>,
}
