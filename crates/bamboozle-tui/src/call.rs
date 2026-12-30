/// One call to a strategy, as the screen tells it.
/// Contract: docs/contracts/screen.md
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Call {
    /// The call as a sentence: past tense when finished, present while it runs.
    pub says: String,
    /// The bytes moved so far.
    pub bytes: u64,
    /// The bytes expected in all, when the far side said.
    pub total: Option<u64>,
    /// The milliseconds the call has taken so far.
    pub millis: u64,
    /// Whether the call has ended.
    pub finished: bool,
}
