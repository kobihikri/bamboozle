//! Polymaker's row: an index shaped like the one its preset page publishes,
//! written here, and a stand-in for the page's files that answers one
//! stored preset for every path under the folder the index keeps them in.

use bamboozle_catalogue::Polymaker;
use bamboozle_preset::{CatalogueSource, Refusal};
use bamboozle_run::{Offer, Package, Printer};

use super::Row;

const INDEX: &str = include_str!("../fixtures/polymaker/index.json");
const STORED: &str = include_str!("../fixtures/polymaker/preset.json");
/// What the row states, a line each: the vendor, a host of its files, the
/// printer set up, its nozzle sizes (the last listed for another slicer
/// alone), the family of its filaments and what the stored preset inherits.
const STATED: &str = "Polymaker
presets.polymaker.com
Bambu Lab H2D
0.4 0.6 0.8
PLA
Bambu PLA Basic @BBL H2D";
/// Each filament the index holds for that printer, with how many of the
/// printer's first nozzle sizes it is published for.
const FILAMENTS: [(&str, usize); 2] = [("PolyLite PLA", 2), ("Polymaker HT-PLA", 1)];
const KEPT_UNDER: &str = "preset/";
const NO_FILE: &str = "is not a file of the stand-in page";

/// The stand-in for the page's files.
struct Page;

impl CatalogueSource for Page {
    fn index(&self) -> Result<Vec<u8>, Refusal> {
        Ok(INDEX.as_bytes().to_vec())
    }
    fn preset(&self, path: &str) -> Result<Vec<u8>, Refusal> {
        let kept = path.starts_with(KEPT_UNDER).then_some(STORED);
        let read = kept.map(|stored| stored.as_bytes().to_vec());
        read.ok_or_else(|| Refusal::of(path, NO_FILE))
    }
}

/// How many bytes a text is.
fn size(text: &str) -> u64 {
    u64::try_from(text.len()).unwrap_or(u64::MAX)
}

/// What the vendor should offer a printer: each filament of the index, of
/// one family, at the first of the printer's nozzle sizes.
fn offers(printer: &Printer, family: &str) -> Vec<Offer> {
    let offer = |(material, published): &(&str, usize)| Offer {
        printer: printer.name.clone(),
        material: material.to_string(),
        family: family.to_string(),
        nozzles: printer.nozzles.iter().take(*published).cloned().collect(),
    };
    FILAMENTS.iter().map(offer).collect()
}

pub fn row() -> Row {
    let mut stated = STATED.lines();
    let mut next = || stated.next().unwrap_or_default();
    let (vendor, host, name) = (next(), next(), next().to_string());
    let nozzles = next().split_whitespace().map(str::to_string).collect();
    let printer = Printer { name, nozzles };
    let (bytes, source) = (INDEX.as_bytes().to_vec(), host.to_string());
    Row {
        catalogue: Box::new(Polymaker::reading(Box::new(Page))),
        package: Package { bytes, source },
        named: (vendor, host),
        offers: offers(&printer, next()),
        printer,
        inherits: next(),
        read: (size(INDEX), size(STORED)),
    }
}
