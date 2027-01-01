//! What every vendor's strategy shares: the form of the name a preset is
//! installed under, the family a filament's name carries, and a stored
//! preset made into the one that is installed. Each linear in its text.

use bamboozle_preset::{preset_from_json, preset_to_json, Preset as Stored};
use bamboozle_preset::{INHERITS_KEY, NAME_KEY, PRINTERS_KEY};
use bamboozle_run::{Offer, Preset, Refusal};

/// The nozzle size a preset is for when its vendor names none, and the
/// word Studio ends a printer's name at one nozzle size with.
const USUAL: &str = "0.4 nozzle";
const SPACE: &str = " ";
/// The material families a filament's name may carry, the longer first.
const FAMILIES: &str = "PETG PLA ABS ASA TPU PET PPS PA PC";
/// The family of a filament whose name carries none of them.
const UNNAMED: &str = "Other";

pub(crate) fn refusal(reason: String) -> Refusal {
    let way_on = None;
    Refusal { reason, way_on }
}

pub(crate) fn size(bytes: &[u8]) -> u64 {
    u64::try_from(bytes.len()).unwrap_or(u64::MAX)
}

/// The nozzle size a preset is for when its vendor names none.
pub(crate) fn usual() -> &'static str {
    USUAL.split_whitespace().next().unwrap_or_default()
}

/// Studio's name for a printer at one nozzle size.
pub(crate) fn sized(at: &(String, String)) -> String {
    let (printer, nozzle) = at;
    let ends = USUAL.split_whitespace().last().unwrap_or_default();
    [printer.as_str(), nozzle.as_str(), ends].join(SPACE)
}

/// A filament's name with the vendor's first, once.
fn branded(vendor: &str, material: &str) -> String {
    let own = material.starts_with(vendor);
    let bare = [vendor, material].join(SPACE);
    [bare, material.to_string()][usize::from(own)].clone()
}

/// The name a vendor's preset is installed under for an offer at one
/// nozzle size, and Studio's name for the printer at that size.
pub(crate) fn named(vendor: &str, wanted: (&Offer, &str)) -> (String, String) {
    let (offer, nozzle) = wanted;
    let printer = sized(&(offer.printer.clone(), nozzle.to_string()));
    let name = [branded(vendor, &offer.material), printer.clone()].join(" @");
    (name, printer)
}

/// The family a filament's name carries: a word of it that begins with a
/// family and goes on with no letter; or, when no word does, the family
/// of the unnamed.
pub(crate) fn family(material: &str) -> String {
    let carries = |word: &str, family: &str| {
        let rest = word.strip_prefix(family);
        rest.is_some_and(|rest| !rest.starts_with(char::is_alphabetic))
    };
    let of = |word: &str| {
        let mut families = FAMILIES.split_whitespace();
        families.find(|family| carries(word, family))
    };
    let mut found = material.split([' ', '-']).filter_map(of);
    found.next().unwrap_or(UNNAMED).to_string()
}

/// A stored preset listing this printer among those it is for, whatever
/// its file lists.
fn listing(preset: Stored, printer: &str) -> Stored {
    let mut listed = preset.value(PRINTERS_KEY).unwrap_or_default().to_vec();
    let held = listed.iter().any(|held| held == printer);
    listed.extend((!held).then(|| printer.to_string()));
    preset.with(PRINTERS_KEY, listed)
}

/// The preset a file holds, or the refusal naming it.
pub(crate) fn read(name: &str, stored: &[u8]) -> Result<Stored, Refusal> {
    preset_from_json(stored).map_err(|cause| refusal(format!("{name}: {cause}")))
}

/// A stored preset under the name it is installed by, for the printer
/// asked, inheriting what the file inherits.
pub(crate) fn made(named: (&str, &str), stored: &[u8]) -> Result<Preset, Refusal> {
    let (name, printer) = named;
    read(name, stored).map(|preset| {
        let inherits = preset.text(INHERITS_KEY).unwrap_or_default().to_string();
        let fitted = listing(preset, printer).with_text(NAME_KEY, name);
        Preset {
            name: name.to_string(),
            inherits,
            body: preset_to_json(&fitted),
        }
    })
}
