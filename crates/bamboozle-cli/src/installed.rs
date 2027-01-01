//! What is installed, read from the names its presets were given.

use bamboozle_run::Offer;

/// What stands between a filament and its printer in a preset's name, and
/// after the nozzle size.
const MADE_FOR: char = '@';
const NOZZLE: &str = " nozzle";

/// These presets, those of one printer together.
pub(crate) fn by_printer(installed: &[String]) -> Vec<String> {
    let mut names = installed.to_vec();
    names.sort_by_key(|name| read(name).printer);
    names
}

/// The filament, the printer and the nozzle size a preset is named for,
/// listed under its printer. A name of another shape is a filament alone.
pub(crate) fn read(name: &str) -> Offer {
    let (material, place) = name.rsplit_once(MADE_FOR).unwrap_or((name, ""));
    let place = place.strip_suffix(NOZZLE).unwrap_or(place);
    let (printer, size) = place.rsplit_once(' ').unwrap_or((place, ""));
    Offer {
        printer: printer.to_string(),
        material: material.trim_end().to_string(),
        family: printer.to_string(),
        adapted: Vec::new(),
        nozzles: vec![size.to_string()],
    }
}
