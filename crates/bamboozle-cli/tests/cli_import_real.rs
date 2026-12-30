//! The command over the real stages: the golden bundle becomes a standalone
//! custom filament under its own id, and a preset drawing on a profile Studio
//! does not hold is refused by that profile's name with nothing written.

use bamboozle_preset::{
    filament_id, preset_from_json, Preset, ZipBundleReader, ID_KEY, INCLUDE_KEY, INHERITS_KEY,
};
use std::fs;
use std::io;
use std::path::Path;

mod support;
use support::{golden_bundle, import, presets, scratch, system_profiles};

/// A key the vendor's preset leaves to the profile every filament inherits from.
const INHERITED_KEY: &str = "effect_plate_temp";
/// What parts a preset's filament name from the printer it is for.
const PRINTER_MARK: char = '@';
const REFUSED: i32 = 1;

/// The preset the vendor's bundle carries, as the vendor wrote it.
fn vendor() -> Option<Preset> {
    let bytes = fs::read(golden_bundle()).ok()?;
    let presets = ZipBundleReader.presets(&bytes).ok()?;
    presets.into_iter().next()
}

/// The id Studio's rule gives the filament the vendor's preset is of.
fn own_id(vendor: &Preset) -> String {
    let filament = vendor.name().split(PRINTER_MARK).next();
    filament_id(filament.unwrap_or_default().trim_end(), None, &[])
}

/// Every profile the vendor's preset draws on: its parent and what it includes.
fn sources(vendor: &Preset) -> Vec<String> {
    let parent = vendor.text(INHERITS_KEY).map(str::to_string);
    let included = vendor.value(INCLUDE_KEY).unwrap_or_default();
    parent.into_iter().chain(included.iter().cloned()).collect()
}

fn landed(studio: &Path) -> Option<Preset> {
    let file = presets(studio).into_iter().next()?;
    preset_from_json(&fs::read(file).ok()?).ok()
}

#[test]
fn cli_import_real_lands_a_standalone_preset() -> io::Result<()> {
    let studio = scratch("real-lands")?;
    let vendor = vendor().unwrap_or_else(|| Preset::named(INHERITED_KEY));

    let ended = import(&golden_bundle(), &studio, &system_profiles()).output()?;
    let preset = landed(&studio).unwrap_or_else(|| Preset::named(INHERITED_KEY));

    assert!(ended.status.success(), "the import exits 0: {ended:?}");
    assert_eq!(preset.text(INHERITS_KEY), Some(""), "it names no parent");
    assert_eq!(
        preset.text(ID_KEY),
        Some(own_id(&vendor).as_str()),
        "it carries its own id"
    );
    assert!(
        preset.value(INHERITED_KEY).is_some(),
        "it carries what its ancestry stated"
    );
    Ok(())
}

#[test]
fn cli_import_real_refuses_a_missing_parent() -> io::Result<()> {
    let studio = scratch("real-refuses")?;
    let no_profiles = scratch("real-no-profiles")?;
    let drawn_on = vendor().map(|preset| sources(&preset)).unwrap_or_default();

    let ended = import(&golden_bundle(), &studio, &no_profiles).output()?;

    let said = String::from_utf8_lossy(&ended.stderr);
    assert_eq!(ended.status.code(), Some(REFUSED), "the import is refused");
    let named = drawn_on.iter().any(|source| said.contains(source));
    assert!(named, "naming the profile it lacks: {said}");
    assert!(presets(&studio).is_empty(), "and nothing is written");
    Ok(())
}
