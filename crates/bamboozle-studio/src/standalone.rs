//! What a vendor's preset becomes in one Studio: kept for the one printer
//! its name carries, flattened over the system presets it inherits and
//! given the user's identity, as the standalone file Studio itself would
//! write. One walk of the preset's ancestry: linear in its settings.

use bamboozle_preset::ports::Flattener;
use bamboozle_preset::{chosen_for, preset_from_json, preset_to_json, standalone_presets};
use bamboozle_preset::{Preset as Stored, Refusal as Cause, StudioFlattener};
use bamboozle_run::{Preset, Studio};

use crate::library::SystemProfileLibrary;
use crate::locate::logged_in_folder;

/// What stands before the printer in a preset's name.
const FOR: char = '@';
/// What a name the vendor's file does not make is refused as.
const NOT_THE_VENDORS: &str = "is not a preset the vendor's file makes for that printer";

/// A vendor's preset as stored, kept for the one printer its name carries.
fn chosen(preset: &Preset) -> Result<Stored, Cause> {
    let name = preset.name.as_str();
    let printer = name.split_once(FOR).map_or(name, |(_, printer)| printer);
    let read = preset_from_json(preset.body.as_bytes());
    let kept = read.map(|stored| chosen_for(&stored, &[printer.to_string()]));
    kept.map_err(|cause| Cause::of(name, &cause))
}

/// The standalone preset a plan's preset becomes in a Studio, beside the
/// text it is written as.
pub fn standalone(
    library: &SystemProfileLibrary,
    studio: &Studio,
    preset: &Preset,
) -> Result<(Stored, String), Cause> {
    let (name, chosen) = (preset.name.as_str(), chosen(preset)?);
    let flat = StudioFlattener.flatten(&chosen, &library.resolve(&chosen)?);
    let user = logged_in_folder(&studio.data);
    let mut all = standalone_presets(&flat, user.as_deref(), &[]).into_iter();
    let one = all.find(|made| made.name() == name);
    let one = one.ok_or_else(|| Cause::of(name, NOT_THE_VENDORS))?;
    let json = preset_to_json(&one).map_err(|reason| Cause::of(name, &reason));
    json.map(|json| (one, json))
}
