//! The command itself, given the golden bundle and told it may restart
//! Studio, writes the preset Studio would resolve: every value of Studio's own
//! resolution, standing by itself with no parent named.

use bamboozle_preset::{preset_from_json, Preset, INHERITS_KEY};
use std::fs;
use std::io;

mod support;
use support::{golden_bundle, import, presets, scratch, system_profiles};

const STUDIO_RESOLVED: &str = "golden/polymaker-ht-pla-pro-h2c/studio-resolved.json";
const UNREAD: &str = "a preset that could not be read";

/// A preset file read; an unreadable one is a preset stating nothing.
fn read(bytes: io::Result<Vec<u8>>) -> Preset {
    let parsed = preset_from_json(&bytes.unwrap_or_default());
    parsed.unwrap_or_else(|_| Preset::named(UNREAD))
}

/// What a preset states at a key, as text or as a list.
fn stated(preset: &Preset, key: &str) -> (Option<String>, Option<Vec<String>>) {
    let text = preset.text(key).map(str::to_string);
    (text, preset.value(key).map(<[String]>::to_vec))
}

#[test]
fn cli_import_golden_equals_studio() -> io::Result<()> {
    let studio_dir = scratch("golden-equals-studio")?;
    let mut command = import(&golden_bundle(), &studio_dir, &system_profiles());

    let ended = command.arg("--restart").output()?;

    let files = presets(&studio_dir);
    let written = read(files.first().map_or(Ok(Vec::new()), fs::read));
    let studio = read(fs::read(system_profiles().join("..").join(STUDIO_RESOLVED)));
    let unlike = |key: &&str| stated(&written, key) != stated(&studio, key);
    let differing: Vec<&str> = studio.keys().filter(unlike).collect();
    assert!(ended.status.success(), "the import succeeds: {ended:?}");
    assert!(studio.keys().next().is_some(), "the reference is read");
    assert!(
        differing.is_empty(),
        "values unlike Studio's: {differing:?}"
    );
    assert_eq!(written.text(INHERITS_KEY), Some(""), "it names no parent");
    Ok(())
}
