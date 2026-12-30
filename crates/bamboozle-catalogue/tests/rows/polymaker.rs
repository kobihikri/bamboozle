//! Polymaker's row: an index shaped like the one its preset page publishes,
//! written here, and a stand-in for the page's files that answers one
//! stored preset for every path under the folder the index keeps them in.

use bamboozle_catalogue::Polymaker;
use bamboozle_preset::{CatalogueSource, Refusal};
use bamboozle_run::Package;

use super::{size, stating, Row};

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

pub fn row() -> Row {
    let catalogue = Box::new(Polymaker::reading(Box::new(Page)));
    let (bytes, source) = (INDEX.as_bytes().to_vec(), KEPT_UNDER.to_string());
    let package = Package { bytes, source };
    let preset = size(STORED.as_bytes());
    stating(STATED, &FILAMENTS, (catalogue, package, preset))
}
