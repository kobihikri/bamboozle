/// One filament a person ticked, at one nozzle size.
/// Contract: docs/contracts/face.md
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tick {
    /// The place of the ticked offer in the list that was shown.
    pub offer: usize,
    /// The nozzle size ticked for it.
    pub nozzle: String,
}
