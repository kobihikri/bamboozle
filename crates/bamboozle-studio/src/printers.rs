//! The printers set up in Studio, read from its settings file. Studio lists
//! each model it was given with the nozzle sizes it has; a filament is made
//! for a printer preset, which Studio names by model and nozzle.
//!
//! One pass over the listed models: linear in the nozzles they state.

use bamboozle_preset::{records, Record};

/// The fields of a listed model this reads.
const MODEL: &str = "model";
const NOZZLES: &str = "nozzle_diameter";
/// What stands between the nozzle sizes of one model.
const BETWEEN_SIZES: char = ';';
/// The word Studio ends a printer preset's name with.
const NOZZLE: &str = "nozzle";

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
