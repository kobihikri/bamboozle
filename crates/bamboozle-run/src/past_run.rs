/// What one run before this one did to the user's filaments.
/// Contract: docs/contracts/recorder.md
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PastRun {
    /// When it began, in seconds since 1970.
    pub begun: u64,
    /// The names of the filaments it added.
    pub added: Vec<String>,
    /// The names of the filaments it removed.
    pub removed: Vec<String>,
    /// Why each write that failed did.
    pub failed: Vec<String>,
}
