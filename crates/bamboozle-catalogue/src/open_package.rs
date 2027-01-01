use bamboozle_preset::{preset_from_json, unpacked, Preset, INHERITS_KEY};
use bamboozle_run::{Package, Refusal};

use crate::preset_form::refusal;

/// What the publisher puts before and after a filament in a file's name.
const BEFORE: &str = "eSUN 3D ";
const AFTER: &str = " (OFD).json";
const BETWEEN: char = ' ';
const FOREIGN: &str = "is not the package of eSUN's filaments the Open Filament Database publishes";

/// One filament of the package the Open Filament Database publishes: a zip
/// with one preset file for each.
pub(crate) struct OpenFilament {
    /// The filament as its vendor calls it.
    pub(crate) material: String,
    /// The generic preset it stands on, named for no printer.
    pub(crate) parent: String,
    pub(crate) stored: Preset,
}

/// The filament a file is named for, its vendor's name first and once however
/// it is spelled there, without what the publisher put around them.
fn material(file: &str) -> Option<String> {
    let named = file.strip_suffix(AFTER)?.strip_prefix(BEFORE)?;
    let (vendor, _) = BEFORE.split_once(BETWEEN).unwrap_or_default();
    let again = named.split_once(BETWEEN);
    let again = again.filter(|(first, _)| first.eq_ignore_ascii_case(vendor));
    let own = again.map_or(named, |(_, rest)| rest);
    Some(format!("{vendor}{BETWEEN}{own}"))
}

/// The filament an entry is; nothing for an entry of another kind, or one
/// that reads as no preset.
fn filament((file, bytes): (String, Vec<u8>)) -> Option<OpenFilament> {
    let material = material(&file)?;
    let stored = preset_from_json(&bytes).ok()?;
    let parent = stored.text(INHERITS_KEY)?.to_string();
    Some(OpenFilament {
        material,
        parent,
        stored,
    })
}

/// Every filament of a package, in the package's order; a package that is no
/// archive, or holds none, is refused. One pass over the archive.
pub(crate) fn filaments(package: &Package) -> Result<Vec<OpenFilament>, Refusal> {
    let foreign = || refusal([package.source.as_str(), FOREIGN].join(" "));
    let entries = unpacked(&package.bytes).map_err(|_| foreign())?;
    let kept: Vec<OpenFilament> = entries.into_iter().filter_map(filament).collect();
    let any = !kept.is_empty();
    any.then_some(kept).ok_or_else(foreign)
}
