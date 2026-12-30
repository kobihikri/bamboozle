/// One filament a vendor publishes for one printer.
/// Contract: docs/contracts/catalogue.md
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    /// The printer it is published for, by Studio's preset name.
    pub printer: String,
    /// The material as the vendor names it.
    pub material: String,
    /// The material family, such as PLA or ABS.
    pub family: String,
    /// The nozzle sizes the vendor publishes it for.
    pub nozzles: Vec<String>,
}
