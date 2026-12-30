/// A printer the user has set up in Studio.
/// Contract: docs/contracts/studio-locator.md
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Printer {
    /// Studio's own preset name for the printer.
    pub name: String,
    /// The nozzle sizes set up for it, as Studio writes them.
    pub nozzles: Vec<String>,
}
