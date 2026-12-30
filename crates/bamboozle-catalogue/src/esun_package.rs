//! eSUN's package as eSUN publishes it: a zip holding, under the printer
//! brand's folder, one folder a printer, and in it a filament file and a
//! process file for each filament. Only the filament files are kept; a
//! file of any other kind is passed over. One pass over the archive.

use bamboozle_preset::{preset_from_json, unpacked, PRINTERS_KEY};
use bamboozle_run::{Package, Printer, Refusal};

use crate::preset_form::{refusal, sized, usual};

/// What parts the folders of an entry's name, the word a filament file's
/// name ends with, and the kind every file of the package is.
const BETWEEN: char = '/';
const FILAMENT: &str = "Filament";
const KIND: &str = ".json";
const NOT_THE_PACKAGE: &str = "is not the package of presets eSUN publishes";

/// One filament file of the package.
pub(crate) struct Kept {
    /// The printer brand's folder, and the printer's folder under it.
    pub(crate) brand: String,
    pub(crate) folder: String,
    /// The filament as the file names it, evenly spaced.
    pub(crate) material: String,
    pub(crate) bytes: Vec<u8>,
}

/// The filament file an entry is, or nothing for an entry of another kind.
fn kept(entry: (String, Vec<u8>)) -> Option<Kept> {
    let (path, bytes) = entry;
    let parts: Vec<&str> = path.split(BETWEEN).collect();
    let [brand, folder, file] = parts.as_slice() else {
        return None;
    };
    let named = file.strip_suffix(KIND).map(str::trim_end);
    let filament = named.and_then(|named| named.strip_suffix(FILAMENT))?;
    let material = filament.strip_prefix(folder).unwrap_or(filament);
    let material = material.split_whitespace().collect::<Vec<_>>().join(" ");
    let (brand, folder) = (brand.to_string(), folder.to_string());
    Some(Kept {
        brand,
        folder,
        material,
        bytes,
    })
}

/// Every filament file of a package, in the package's order; a package
/// that is no archive, or holds none, is refused.
pub(crate) fn filaments(package: &Package) -> Result<Vec<Kept>, Refusal> {
    let foreign = || refusal(format!("{} {NOT_THE_PACKAGE}", package.source));
    let entries = unpacked(&package.bytes).map_err(|_| foreign())?;
    let kept: Vec<Kept> = entries.into_iter().filter_map(kept).collect();
    let any = !kept.is_empty();
    any.then_some(kept).ok_or_else(foreign)
}

/// Whether a filament file is for a printer: its folder is the printer's
/// name after the brand, or that name's first word and the initials of
/// the others.
pub(crate) fn serves(kept: &Kept, printer: &str) -> bool {
    let model = printer.strip_prefix(kept.brand.as_str());
    let model = model.unwrap_or_default().trim_start();
    let mut words = model.split_whitespace();
    let first = words.next().unwrap_or_default();
    let initials: String = words.filter_map(|word| word.chars().next()).collect();
    let short = [first, initials.as_str()].concat();
    let is = |name: &&str| !name.is_empty() && kept.folder.eq_ignore_ascii_case(name);
    [model, short.as_str()].iter().any(is)
}

/// The nozzle sizes, of those set up for a printer, a filament file is
/// published for: those the file's list of printers names, or the usual
/// one when it lists none.
pub(crate) fn sizes(kept: &Kept, printer: &Printer) -> Vec<String> {
    let read = preset_from_json(&kept.bytes).ok();
    let listed = read.and_then(|preset| preset.value(PRINTERS_KEY).map(<[String]>::to_vec));
    let listed = listed.unwrap_or_default();
    let published = |nozzle: &&String| {
        let name = sized(&(printer.name.clone(), nozzle.to_string()));
        let (usual, named) = (nozzle.as_str() == usual(), listed.contains(&name));
        [usual, named][usize::from(!listed.is_empty())]
    };
    printer.nozzles.iter().filter(published).cloned().collect()
}
