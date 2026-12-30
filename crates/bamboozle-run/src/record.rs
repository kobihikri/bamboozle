/// One strategy call, as the audit keeps it.
/// Contract: docs/contracts/run.md
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Record {
    /// The port that was asked.
    pub port: &'static str,
    /// What was asked of it.
    pub operation: &'static str,
    /// The strategy that answered for it.
    pub strategy: &'static str,
    /// How long the call took, in microseconds.
    pub micros: u128,
    /// How many bytes the call moved.
    pub bytes: u64,
    /// Whether the strategy answered, as opposed to failing.
    pub answered: bool,
    /// Why it failed, when it did.
    pub reason: Option<String>,
}
