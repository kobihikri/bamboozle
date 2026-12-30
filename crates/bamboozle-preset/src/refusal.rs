//! Why an import stopped: the thing that was refused and the reason, as a
//! value every stage can answer with instead of a bare message.

use std::fmt;

/// One refusal: what was refused — a bundle entry, a preset, a path — and why.
#[derive(Debug, Clone, PartialEq, Eq)]
/// Contract: docs/contracts/preset-files.md
pub struct Refusal {
    entry: String,
    reason: String,
}

impl Refusal {
    /// The refusal of this entry for this reason.
    pub fn of(entry: &str, reason: &str) -> Self {
        Self {
            entry: entry.to_string(),
            reason: reason.to_string(),
        }
    }

    /// What was refused.
    pub fn entry(&self) -> &str {
        &self.entry
    }

    /// Why it was refused.
    pub fn reason(&self) -> &str {
        &self.reason
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.entry, self.reason)
    }
}

impl From<Refusal> for String {
    fn from(refusal: Refusal) -> Self {
        refusal.to_string()
    }
}
