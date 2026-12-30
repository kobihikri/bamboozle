/// What a person asked for on the command line, where no key is waited for.
/// Contract: docs/contracts/face.md
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Flags {
    /// The materials to have installed.
    pub add: Vec<String>,
    /// The materials to have removed.
    pub remove: Vec<String>,
    /// The one printer the choice is for; every printer when none is named.
    pub printer: Option<String>,
    /// The nozzle size wanted; the first a filament comes in when none is.
    pub nozzle: Option<String>,
    /// Whether the plan is approved without being asked.
    pub yes: bool,
}
