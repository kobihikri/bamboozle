//! A vendor bundle is read into its filament presets: folder paths and
//! `bundle_structure.json` are ignored, and the vendor's key order is kept.

use bamboozle_preset::{ZipBundleReader, FROM_KEY};
use std::fs;
use std::path::Path;

const WORKSPACE_FROM_CRATE: &str = "../..";
const GOLDEN_DIR: &str = "fixtures/golden/polymaker-ht-pla-pro-h2c";
const GOLDEN_FILE: &str = "Polymaker-HT-PLA-Pro.bbsflmt";
const GOLDEN_PRESET: &str = "Polymaker HT-PLA Pro @Bambu Lab H2C 0.4 nozzle";
/// Two keys the vendor wrote in this order, which sorting would reverse.
const WRITTEN_EARLIER: &str = FROM_KEY;
const WRITTEN_LATER: &str = "activate_air_filtration";

fn golden() -> Result<Vec<u8>, String> {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let bundle = crate_dir
        .join(WORKSPACE_FROM_CRATE)
        .join(GOLDEN_DIR)
        .join(GOLDEN_FILE);
    fs::read(&bundle).map_err(|error| format!("{}: {error}", bundle.display()))
}

#[test]
fn bundle_reads_golden_preset() -> Result<(), String> {
    let presets = ZipBundleReader.presets(&golden()?)?;

    let names: Vec<&str> = presets.iter().map(|preset| preset.name()).collect();
    assert_eq!(
        names,
        [GOLDEN_PRESET],
        "the golden bundle yields its one filament preset"
    );
    Ok(())
}

#[test]
fn bundle_reads_keeps_key_order() -> Result<(), String> {
    let presets = ZipBundleReader.presets(&golden()?)?;

    let keys: Vec<&str> = presets.iter().flat_map(|preset| preset.keys()).collect();
    let earlier = keys.iter().position(|key| *key == WRITTEN_EARLIER);
    let later = keys.iter().position(|key| *key == WRITTEN_LATER);
    assert!(
        earlier.is_some(),
        "the preset carries the key the vendor wrote first"
    );
    assert!(
        earlier < later,
        "keys stand in the order the vendor wrote them"
    );
    Ok(())
}
