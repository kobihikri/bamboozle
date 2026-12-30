use crate::files::Files;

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
    /// Where the call's bytes came from, when its answer names it.
    pub source: String,
    /// The folder the call's bytes went to, when it wrote any.
    pub destination: String,
    /// How many of the bytes the call wrote.
    pub written: u64,
    /// The files the call created, changed and removed.
    pub files: Files,
}
