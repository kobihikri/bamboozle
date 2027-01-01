use crate::answer::Answer;
use crate::licence::Licence;
use crate::offer::Offer;
use crate::package::Package;
use crate::preset::Preset;
use crate::printer::Printer;

/// One vendor's filaments, read from that vendor's own package.
/// Contract: docs/contracts/catalogue.md
pub trait Catalogue {
    /// The vendor's name as the user reads it.
    fn vendor(&self) -> &str;
    /// Who published the files: the vendor, unless somebody else gathered them.
    fn publisher(&self) -> &str {
        self.vendor()
    }
    /// Every host the vendor's files come from.
    fn hosts(&self) -> Vec<String>;
    /// The vendor's terms and where they are stated.
    fn licence(&self) -> Licence;
    /// The file name the vendor publishes its package under.
    fn package_name(&self) -> &str;
    /// The page a person downloads the package from.
    fn page(&self) -> &str;
    /// One offer per filament published for these printers.
    fn offers(&self, package: &Package, printers: &[Printer]) -> Answer<Vec<Offer>>;
    /// The name the preset of one offer at one nozzle size carries, told
    /// without reading the package.
    fn named(&self, wanted: (&Offer, &str)) -> String;
    /// The preset for one offer at one nozzle size, given as `(offer, nozzle)`.
    fn preset(&self, package: &Package, wanted: (&Offer, &str)) -> Answer<Preset>;
}
