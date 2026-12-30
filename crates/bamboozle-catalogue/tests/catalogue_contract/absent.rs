//! What a vendor answers for a preset it cannot make: clauses CAT-9 and
//! CAT-10.

use bamboozle_catalogue::Polymaker;
use bamboozle_preset::{CatalogueSource, Refusal};
use bamboozle_run::{Catalogue, Offer};

use crate::rows::{polymaker, rows, Row};

/// A filament no package holds.
const UNPUBLISHED: &str = "A Filament Nobody Published";
/// Why the stand-in page has no file, and a file that is no preset.
const GONE: &str = "the stand-in page lost this file";
const NO_PRESET: &str = "a shopping list, where a preset was expected";

/// A stand-in for a vendor's page: its index, and the one thing it answers
/// for every stored file, or no file at all.
struct Page(Vec<u8>, Option<&'static str>);

impl CatalogueSource for Page {
    fn index(&self) -> Result<Vec<u8>, Refusal> {
        Ok(self.0.clone())
    }
    fn preset(&self, path: &str) -> Result<Vec<u8>, Refusal> {
        let kept = self.1.map(|stored| stored.as_bytes().to_vec());
        kept.ok_or_else(|| Refusal::of(path, GONE))
    }
}

/// Why a row refuses the preset of a filament its package does not hold.
fn unpublished(row: &Row) -> Option<String> {
    let first = row.offers.first()?;
    let material = UNPUBLISHED.to_string();
    let offer = Offer {
        material,
        ..first.clone()
    };
    let nozzle = first.nozzles.first()?;
    let made = row.catalogue.preset(&row.package, (&offer, nozzle));
    made.err().map(|refused| refused.reason)
}

// contract: CAT-9
#[test]
fn a_filament_the_package_does_not_hold_is_refused_by_name() {
    for row in rows() {
        let why = unpublished(&row).unwrap_or_default();
        assert!(why.contains(UNPUBLISHED), "names the filament: {why:?}");
    }
}

/// Why a vendor reading its files from a page refuses its first offer's
/// preset, when the page answers this for the stored file.
fn unmade(stored: Option<&'static str>) -> Option<String> {
    let row = polymaker::row();
    let offer = row.offers.first()?;
    let nozzle = offer.nozzles.first()?;
    let page = Page(row.package.bytes.clone(), stored);
    let vendor = Polymaker::reading(Box::new(page));
    let made = vendor.preset(&row.package, (offer, nozzle));
    made.err().map(|refused| refused.reason)
}

// contract: CAT-10
#[test]
fn a_stored_file_that_is_gone_or_is_no_preset_is_refused_with_its_reason() {
    let gone = unmade(None).unwrap_or_default();
    let no_preset = unmade(Some(NO_PRESET));

    assert!(gone.contains(GONE), "the page's own reason: {gone:?}");
    assert!(no_preset.is_some_and(|why| !why.is_empty()));
}
