//! eSUN as a vendor. Its package is the zip it publishes for Bambu Lab
//! printers, brought by the person: eSUN's terms let the tool read it on
//! their machine and nothing more, so the tool never carries it. A
//! filament is offered for a printer set up when the package holds a
//! filament file in that printer's folder. One pass over the package for
//! the offers, one for a preset.

use bamboozle_run::{Answer, Catalogue, Licence, Offer, Package, Preset, Printer, Refusal};

use crate::esun_package::{filaments, serves, sizes, Kept};
use crate::preset_form::{family, made, named, refusal, size};

/// What governs the files, the vendor's name first.
const LICENCE: &str = "eSUN Terms & Conditions";
/// Where the package is downloaded, where the terms are stated, and the
/// name the package is published under.
const PAGE: &str = "https://www.esun3d.com/parameters-download";
const TERMS: &str = "https://www.esun3d.com/wiki/terms-conditions";
const PACKAGE_NAME: &str = "Bambu_Lab.zip";
const BETWEEN: char = '/';
const NOT_PUBLISHED: &str = "is not a preset eSUN publishes";

/// eSUN's catalogue.
/// Contract: docs/contracts/catalogue.md
pub struct Esun;

/// The vendor's name.
fn vendor() -> &'static str {
    LICENCE.split_whitespace().next().unwrap_or_default()
}

/// Notes a filament file for a printer: an offer at the nozzle sizes it
/// is published for, unless it has none set up or the filament is offered
/// for that printer already.
fn note(offers: &mut Vec<Offer>, kept: &Kept, printer: &Printer) {
    let is = |offer: &Offer| (&offer.material, &offer.printer) == (&kept.material, &printer.name);
    let held = offers.iter().any(is);
    let fresh = Offer {
        printer: printer.name.clone(),
        material: kept.material.clone(),
        family: family(&kept.material),
        adapted: Vec::new(),
        nozzles: sizes(kept, printer),
    };
    let wanted = !held && !fresh.nozzles.is_empty();
    offers.extend(wanted.then_some(fresh));
}

/// The stored bytes of the filament file an offer was made from.
fn stored(package: &Package, offer: &Offer) -> Result<Vec<u8>, Refusal> {
    let kept = filaments(package)?;
    let served: Vec<Kept> = kept
        .into_iter()
        .filter(|kept| serves(kept, &offer.printer))
        .collect();
    let found = served
        .into_iter()
        .find(|kept| kept.material == offer.material);
    let missing = || refusal(format!("{} {NOT_PUBLISHED}", offer.material));
    found.map(|kept| kept.bytes).ok_or_else(missing)
}

impl Catalogue for Esun {
    fn vendor(&self) -> &str {
        vendor()
    }
    fn hosts(&self) -> Vec<String> {
        let host = PAGE.split(BETWEEN).find(|part| part.contains('.'));
        host.map(str::to_string).into_iter().collect()
    }
    fn licence(&self) -> Licence {
        let (name, stated_at) = (LICENCE.to_string(), TERMS.to_string());
        Licence { name, stated_at }
    }
    fn package_name(&self) -> &str {
        PACKAGE_NAME
    }
    fn page(&self) -> &str {
        PAGE
    }
    fn offers(&self, package: &Package, printers: &[Printer]) -> Answer<Vec<Offer>> {
        let kept = filaments(package)?;
        let mut offers = Vec::new();
        for printer in printers {
            let its = kept.iter().filter(|kept| serves(kept, &printer.name));
            its.for_each(|kept| note(&mut offers, kept, printer));
        }
        Ok((offers, size(&package.bytes)))
    }
    fn named(&self, wanted: (&Offer, &str)) -> String {
        let (name, _) = named(self.vendor(), wanted);
        name
    }
    fn preset(&self, package: &Package, wanted: (&Offer, &str)) -> Answer<Preset> {
        let (offer, _) = wanted;
        let stored = stored(package, offer)?;
        let (name, printer) = named(vendor(), wanted);
        let made = made((&name, &printer), &stored)?;
        Ok((made, size(&package.bytes)))
    }
}
