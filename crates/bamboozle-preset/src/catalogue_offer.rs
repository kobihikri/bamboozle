//! What a vendor's index offers a user: its Bambu Studio presets, each for
//! the printers among those the user has set up that the preset is for.
//!
//! One pass over the index's presets; each preset's printers are looked up
//! among those set up, a handful, so the whole is linear in the index.

use crate::preset_json_records::{nested_texts, records, Record};

/// Where the index lists its presets, and the fields of one this reads.
const PRESETS: &str = "presets";
const SLICER: &str = "slicer";
const MATERIAL: &str = "material";
const PATH: &str = "path";

/// One preset the catalogue offers: the material it is for, where the vendor
/// keeps its file, and the printers set up that it is for.
/// Contract: docs/contracts/preset-files.md
pub struct Offer {
    pub material: String,
    pub path: String,
    pub printers: Vec<String>,
}

/// What an index offers for the printers set up, in the index's order: every
/// Bambu Studio preset that is for at least one of them.
/// Contract: docs/contracts/preset-files.md
pub fn offers(index: &[u8], configured: &[String]) -> Vec<Offer> {
    let listed = records(index, PRESETS);
    let named = nested_texts(index, PRESETS, ("compatiblePrinters", "fullName"));
    let entries = listed.iter().zip(named);
    let studio = entries.filter(|(preset, _)| for_studio(preset));
    let offered = studio.map(|(preset, printers)| offer(preset, printers, configured));
    offered.filter(|offer| !offer.printers.is_empty()).collect()
}

/// Whether a listed preset is one for Bambu Studio.
fn for_studio(preset: &Record) -> bool {
    let slicer = preset.get(SLICER).map(String::as_str);
    slicer == Some("BambuStudio")
}

/// One listed preset as an offer for the printers set up among its own.
fn offer(preset: &Record, printers: Vec<String>, configured: &[String]) -> Offer {
    let text = |field: &str| preset.get(field).cloned().unwrap_or_default();
    let set_up = printers.into_iter();
    let set_up = set_up.filter(|printer| configured.contains(printer));
    Offer {
        material: text(MATERIAL),
        path: text(PATH),
        printers: set_up.collect(),
    }
}
