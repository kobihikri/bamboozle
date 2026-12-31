use crate::stands::Stands;

/// One change of the plan, as the work screen tells it.
/// Contract: docs/contracts/screen.md
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Work {
    /// The filament's name.
    pub name: String,
    /// Whether it is removed, not added.
    pub removes: bool,
    /// How it stands.
    pub stands: Stands,
    /// The bytes of its file.
    pub bytes: u64,
    /// The milliseconds it has taken so far.
    pub millis: u64,
    /// Why it failed; empty when it did not.
    pub reason: String,
}
