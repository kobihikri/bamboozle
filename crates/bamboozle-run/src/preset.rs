/// A filament preset ready to be written into Studio.
/// Contract: docs/contracts/catalogue.md
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preset {
    /// `<vendor> <material> @<printer> <nozzle> nozzle`.
    pub name: String,
    /// The preset this one inherits, as the vendor's file says.
    pub inherits: String,
    /// The preset's settings, as the JSON text Studio reads.
    pub body: String,
}
