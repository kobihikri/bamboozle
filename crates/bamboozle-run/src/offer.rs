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
    /// The nozzle sizes it is offered at.
    pub nozzles: Vec<String>,
    /// Those of them that were adapted, and not published by the vendor.
    pub adapted: Vec<String>,
}

impl Offer {
    /// The nozzle sizes its vendor published it for, in their order.
    pub fn published(&self) -> impl Iterator<Item = &str> {
        let own = self.nozzles.iter();
        let own = own.filter(|size| !self.adapted.contains(size));
        own.map(String::as_str)
    }

    /// Whether an installed preset is this filament at this nozzle size: by
    /// the name it is given now, a vendor before the material, or by the
    /// bare one earlier releases gave it.
    pub fn names(&self, installed: &str, nozzle: &str) -> bool {
        let (material, printer) = (&self.material, &self.printer);
        let bare = format!("{material} @{printer} {nozzle} nozzle");
        let before = installed.strip_suffix(&bare);
        before.is_some_and(|vendor| vendor.is_empty() || vendor.ends_with(' '))
    }
}
