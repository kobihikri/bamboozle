/// One filament in the list a person chooses from.
/// Contract: docs/contracts/screen.md
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row {
    /// The filament's name, without its vendor or printer.
    pub name: String,
    /// What the person said about it; nothing until they touch the row.
    pub ticked: Option<bool>,
    /// Whether this tool installed it before.
    pub installed: bool,
    /// The nozzle sizes the vendor publishes.
    pub nozzles: Vec<String>,
    /// The sizes the person picked; none until they pick.
    pub picked: Vec<String>,
}
