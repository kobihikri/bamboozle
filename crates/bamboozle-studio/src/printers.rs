//! The printers set up in Studio, read from its settings file. Studio lists
//! each model it was given with the nozzle sizes it has; a filament is made
//! for a printer preset, which Studio names by model and nozzle.
//!
//! One pass over the listed models: linear in the nozzles they state.

use std::fs;
use std::path::Path;

use bamboozle_preset::{json_text, records, Record, NAME_KEY};
use bamboozle_run::Printer;

use crate::library::PROFILE_SET;

/// The fields of a listed model this reads.
const MODEL: &str = "model";
const NOZZLES: &str = "nozzle_diameter";
/// What stands between the nozzle sizes of one model.
const BETWEEN_SIZES: char = ';';
/// The word Studio ends a printer preset's name with.
const NOZZLE: &str = "nozzle";
/// Where the set of shipped profiles lists its printers, and where it says
/// each one's profile is in the set's folder.
const SHIPPED: &str = "machine_model_list";
const PLACE: &str = "sub_path";

/// The printer presets Studio's settings file says are set up: one for each
/// nozzle of each model, in the order listed. Settings that do not read, or
/// list no model, name none.
pub fn configured_printers(settings: &[u8]) -> Vec<String> {
    let listed = records(settings, "models");
    listed.iter().flat_map(presets_of).collect()
}

/// The presets of one listed model; none when it states no model or no nozzle.
fn presets_of(listed: &Record) -> Vec<String> {
    let stated = listed.get(NOZZLES).map(String::as_str);
    let sizes = stated.unwrap_or_default().split(BETWEEN_SIZES);
    let sized = sizes.filter(|size| !size.is_empty());
    let model = listed.get(MODEL).map(String::as_str).unwrap_or_default();
    let named = sized.filter(|_| !model.is_empty());
    named
        .map(|size| format!("{model} {size} {NOZZLE}"))
        .collect()
}

/// Every printer among the profiles Studio ships in this folder, with the
/// nozzle sizes its profile names, smallest first, and the bytes read. One
/// without a size is left out. Linear in the printers shipped.
pub(crate) fn shipped_printers(system: &Path) -> (Vec<Printer>, u64) {
    let set = system.join(PROFILE_SET);
    let listed = fs::read(&set).unwrap_or_default();
    let folder = set.with_extension("");
    let mut read = weight(&listed);
    let mut printers = Vec::new();
    for model in records(&listed, SHIPPED) {
        let place = model.get(PLACE).cloned().unwrap_or_default();
        let profile = fs::read(folder.join(place)).unwrap_or_default();
        read += weight(&profile);
        printers.extend(shipped(&model, &profile));
    }
    (printers, read)
}

/// The printer of one listed model, when its profile names a nozzle size.
fn shipped(model: &Record, profile: &[u8]) -> Option<Printer> {
    let name = model.get(NAME_KEY)?.clone();
    let stated = json_text(profile, NOZZLES)?;
    let mut nozzles: Vec<String> = stated.split(BETWEEN_SIZES).map(str::to_string).collect();
    nozzles.sort();
    Some(Printer { name, nozzles })
}

pub(crate) fn weight(bytes: &[u8]) -> u64 {
    u64::try_from(bytes.len()).unwrap_or(u64::MAX)
}
