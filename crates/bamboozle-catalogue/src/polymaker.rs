//! Polymaker as a vendor, read the way its own preset page reads: the
//! package is the index the page publishes, and a preset is the one file
//! the index names for it, read when it is asked for. A preset is offered
//! for a printer at the nozzle sizes set up that the index lists it for.
//! One pass over the index for the offers, one for a preset.

use bamboozle_preset::{json_text, offers as listed, CatalogueSource};
use bamboozle_run::{Answer, Catalogue, Licence, Offer, Package, Preset, Printer, Refusal};

use crate::preset_form::{family, made, named, refusal, size, sized};

/// Two words: the vendor's name and its licence's.
const WORDS: &str = "Polymaker MIT";
/// The index the vendor's preset page publishes, and where its licence is
/// stated.
const PUBLISHED: &str = "https://presets.polymaker.com/index.json";
const LICENSED_AT: &str = "https://github.com/Polymaker3D/Polymaker-Preset/blob/main/LICENSE";
/// A key every index carries, and what parts an address.
const STAMP: &str = "updatedAt";
const BETWEEN: char = '/';
const NOT_THE_INDEX: &str = "is not the index of presets Polymaker publishes";
const NOT_PUBLISHED: &str = "is not a preset Polymaker publishes";

/// Polymaker's catalogue.
/// Contract: docs/contracts/catalogue.md
pub struct Polymaker {
    files: Box<dyn CatalogueSource>,
}

impl Polymaker {
    /// The catalogue whose preset files are read from this source, each by
    /// the path the index names it under.
    pub fn reading(files: Box<dyn CatalogueSource>) -> Self {
        Self { files }
    }
}

/// The vendor's name.
fn vendor() -> &'static str {
    WORDS.split_whitespace().next().unwrap_or_default()
}

/// A package as the vendor's index, or the refusal of one that is not.
fn index(package: &Package) -> Result<&[u8], Refusal> {
    let stamped = json_text(&package.bytes, STAMP);
    let foreign = || refusal(format!("{} {NOT_THE_INDEX}", package.source));
    stamped
        .map(|_| package.bytes.as_slice())
        .ok_or_else(foreign)
}

/// Every printer set up, at each of its nozzle sizes.
fn set_up(printers: &[Printer]) -> Vec<(String, String)> {
    let sizes = |printer: &Printer| {
        let (name, nozzles) = (printer.name.clone(), printer.nozzles.clone());
        nozzles
            .into_iter()
            .map(move |nozzle| (name.clone(), nozzle))
    };
    printers.iter().flat_map(sizes).collect()
}

/// Notes that a filament is published for a printer at one nozzle size:
/// its offer for that printer gains the size, and is made when it is the
/// first.
fn note(offers: &mut Vec<Offer>, material: &str, at: &(String, String)) {
    let (printer, nozzle) = at;
    let is = |offer: &Offer| (&*offer.material, &offer.printer) == (material, printer);
    let fresh = Offer {
        printer: printer.clone(),
        material: material.to_string(),
        family: family(material),
        adapted: Vec::new(),
        nozzles: Vec::new(),
    };
    let held = offers.iter().any(is);
    offers.extend((!held).then_some(fresh));
    let offer = offers.iter_mut().find(|offer| is(offer));
    offer.into_iter().for_each(|offer| {
        let listed = offer.nozzles.contains(nozzle);
        offer.nozzles.extend((!listed).then(|| nozzle.clone()));
    });
}

/// Where the index keeps a filament's preset for a printer at one size.
fn path(package: &Package, material: &str, printer: &str) -> Result<String, Refusal> {
    let listed = listed(index(package)?, &[printer.to_string()]);
    let own = |entry: &bamboozle_preset::Offer| entry.material == material;
    let missing = || refusal(format!("{material} @{printer} {NOT_PUBLISHED}"));
    let found = listed.into_iter().find(own);
    found.map(|entry| entry.path).ok_or_else(missing)
}

impl Catalogue for Polymaker {
    fn vendor(&self) -> &str {
        vendor()
    }
    fn hosts(&self) -> Vec<String> {
        let host = PUBLISHED.split(BETWEEN).find(|part| part.contains('.'));
        host.map(str::to_string).into_iter().collect()
    }
    fn licence(&self) -> Licence {
        let name = WORDS.split_whitespace().nth(usize::from(true));
        let name = name.unwrap_or_default().to_string();
        let stated_at = LICENSED_AT.to_string();
        Licence { name, stated_at }
    }
    fn package_name(&self) -> &str {
        PUBLISHED.rsplit(BETWEEN).next().unwrap_or_default()
    }
    fn page(&self) -> &str {
        PUBLISHED.trim_end_matches(self.package_name())
    }
    fn offers(&self, package: &Package, printers: &[Printer]) -> Answer<Vec<Offer>> {
        let index = index(package)?;
        let set_up = set_up(printers);
        let names: Vec<String> = set_up.iter().map(sized).collect();
        let mut offers = Vec::new();
        for entry in listed(index, &names) {
            let its = set_up.iter().zip(&names);
            let its = its.filter(|(_, name)| entry.printers.contains(name));
            its.for_each(|(at, _)| note(&mut offers, &entry.material, at));
        }
        Ok((offers, size(index)))
    }
    fn named(&self, wanted: (&Offer, &str)) -> String {
        let (name, _) = named(self.vendor(), wanted);
        name
    }
    fn preset(&self, package: &Package, wanted: (&Offer, &str)) -> Answer<Preset> {
        let (offer, _) = wanted;
        let (name, printer) = named(vendor(), wanted);
        let path = path(package, &offer.material, &printer)?;
        let read = self.files.preset(&path);
        let stored = read.map_err(|cause| refusal(cause.to_string()))?;
        let made = made((&name, &printer), &stored)?;
        Ok((made, size(&stored)))
    }
}
