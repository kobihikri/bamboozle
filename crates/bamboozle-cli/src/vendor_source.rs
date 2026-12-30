//! The one vendor served today, as the run's catalogue and acquisition ports.

use bamboozle_preset::{offers, CatalogueSource};
use bamboozle_run::Refusal;
use bamboozle_run::{Acquisition, Answer, Catalogue, Licence, Offer, Package, Preset, Printer};

const LISTING: &str = "the manufacturer's list of presets";
const WHOSE: &str =
    "These files come from the manufacturer's own site and belong to the manufacturer.";
const NOTHING: u64 = 0;
/// What stands before the printer in a preset's name.
const FOR: char = '@';

/// A vendor whose presets are read from a source: its site, or a folder.
pub struct VendorSource {
    /// The vendor's name.
    pub maker: String,
    /// Where the vendor's files are read from.
    pub source: Box<dyn CatalogueSource>,
    /// The host or folder the files are read from, as it is told.
    pub host: String,
}

/// The printer's name as a preset carries it, with its nozzle size.
pub fn sized(printer: &str, nozzle: &str) -> String {
    format!("{printer} {nozzle} nozzle")
}

/// A refusal of the older code, as the run keeps one.
pub fn refused(cause: &dyn ToString) -> Refusal {
    Refusal {
        reason: cause.to_string(),
        way_on: None,
    }
}

/// How many bytes these are.
pub fn weight(bytes: &[u8]) -> u64 {
    u64::try_from(bytes.len()).unwrap_or(u64::MAX)
}

impl VendorSource {
    /// What the package offers for one printer at one nozzle size.
    fn offered(&self, package: &Package, shown: &(String, String)) -> Vec<Offer> {
        let (printer, nozzle) = shown;
        let listed = offers(&package.bytes, &[sized(printer, nozzle)]);
        let offer = |material: String| Offer {
            printer: printer.clone(),
            material,
            family: self.maker.clone(),
            nozzles: vec![nozzle.clone()],
        };
        let materials = listed.into_iter().map(|listed| listed.material);
        materials.map(offer).collect()
    }
}

impl Catalogue for VendorSource {
    fn vendor(&self) -> &str {
        &self.maker
    }
    fn hosts(&self) -> Vec<String> {
        vec![self.host.clone()]
    }
    fn licence(&self) -> Licence {
        Licence {
            name: self.maker.clone(),
            stated_at: self.host.clone(),
        }
    }
    fn package_name(&self) -> &str {
        LISTING
    }
    fn page(&self) -> &str {
        &self.host
    }
    fn offers(&self, package: &Package, printers: &[Printer]) -> Answer<Vec<Offer>> {
        let each = printers.iter().flat_map(shown);
        let all = each.flat_map(|shown| self.offered(package, &shown));
        Ok((all.collect(), NOTHING))
    }
    fn preset(&self, package: &Package, wanted: (&Offer, &str)) -> Answer<Preset> {
        let (offer, nozzle) = wanted;
        let material = &offer.material;
        let printer = sized(&offer.printer, nozzle);
        let listed = offers(&package.bytes, std::slice::from_ref(&printer));
        let found = listed
            .iter()
            .find(|listed| listed.material == offer.material);
        let path = found.map_or(String::new(), |found| found.path.clone());
        let stored = self.source.preset(&path).map_err(|cause| refused(&cause))?;
        let preset = Preset {
            name: format!("{material} {FOR}{printer}"),
            inherits: String::new(),
            body: String::from_utf8_lossy(&stored).into_owned(),
        };
        Ok((preset, weight(&stored)))
    }
}

/// One printer with each of its nozzle sizes.
fn shown(printer: &Printer) -> Vec<(String, String)> {
    let sizes = printer.nozzles.iter();
    let with = |nozzle: &String| (printer.name.clone(), nozzle.clone());
    sizes.map(with).collect()
}

impl Acquisition for VendorSource {
    fn package(&self, _vendor: &dyn Catalogue) -> Answer<Package> {
        let index = self.source.index().map_err(|cause| refused(&cause))?;
        let moved = weight(&index);
        let package = Package {
            bytes: index,
            source: self.host.clone(),
        };
        Ok((package, moved))
    }
    fn whose(&self, _vendor: &dyn Catalogue) -> String {
        WHOSE.to_string()
    }
}
