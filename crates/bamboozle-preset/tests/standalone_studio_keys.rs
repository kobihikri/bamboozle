//! A standalone preset states exactly the keys Studio's own standalone
//! filament states: held against the filament Studio wrote from the golden
//! preset's parent, over the same system profiles.

use bamboozle_preset::Flattener;
use bamboozle_preset::{
    preset_from_json, standalone_presets, Preset, StudioFlattener, ID_KEY, INCLUDE_KEY,
    INHERITS_KEY, NAME_KEY, PRINTERS_KEY, SETTINGS_ID_KEY, VERSION_KEY,
};
use std::collections::BTreeSet;
use std::fs;
use std::iter;

/// The fixtures, from the crate folder the tests run in.
const FIXTURES: &str = "../../fixtures/";
const STUDIO_WROTE: &str = "golden/polymaker-ht-pla-pro-h2c/studio-resolved-parent.json";
const CHILD: &str = "Reference PLA @any printer";

/// A fixture file read as a preset; an unreadable one is a preset stating nothing.
fn read(file: &str) -> Preset {
    let bytes = fs::read(format!("{FIXTURES}{file}")).unwrap_or_default();
    preset_from_json(&bytes).unwrap_or_else(|_| Preset::named(file))
}

/// A system profile and everything it rests on, nearest first.
fn chain(name: &str) -> Vec<Preset> {
    let layer = read(&format!("studio-system/BBL/filament/{name}.json"));
    let included = layer.value(INCLUDE_KEY).unwrap_or_default();
    let templates: Vec<Preset> = included.iter().flat_map(|name| chain(name)).collect();
    let parent = layer.text(INHERITS_KEY).filter(|name| !name.is_empty());
    let above = parent.map(chain).unwrap_or_default();
    iter::once(layer).chain(templates).chain(above).collect()
}

/// The standalone preset of a child that states nothing over the golden parent.
fn standalone() -> Preset {
    let printer = "Bambu Lab H2C 0.4 nozzle".to_string();
    let child = Preset::named(CHILD)
        .with(PRINTERS_KEY, vec![printer])
        .with_text(VERSION_KEY, "2.9.0.93");
    let flat = StudioFlattener.flatten(&child, &chain("Generic PLA @BBL H2C 0.4 nozzle"));
    let presets = standalone_presets(&flat, None, &[]);
    presets.into_iter().next().unwrap_or(child)
}

fn keys(preset: &Preset) -> BTreeSet<String> {
    preset.keys().map(str::to_string).collect()
}

// contract: PRE-42
#[test]
fn standalone_studio_keys_are_all_stated() {
    let (ours, studio) = (keys(&standalone()), keys(&read(STUDIO_WROTE)));

    let missing: Vec<&String> = studio.difference(&ours).collect();

    assert!(
        missing.is_empty(),
        "Studio states and we do not: {missing:?}"
    );
}

// contract: PRE-43
#[test]
fn standalone_studio_keys_are_the_only_ones() {
    let (ours, studio) = (keys(&standalone()), keys(&read(STUDIO_WROTE)));

    let extra: Vec<&String> = ours.difference(&studio).collect();

    assert!(extra.is_empty(), "we state and Studio does not: {extra:?}");
}

/// The keys Studio's dialog fills from what was typed into it, which no
/// profile decides.
const TYPED_INTO_THE_DIALOG: [&str; 4] = [NAME_KEY, ID_KEY, SETTINGS_ID_KEY, "filament_vendor"];

/// What a preset states at a key, as text or as a list.
fn stated(preset: &Preset, key: &str) -> (Option<String>, Option<Vec<String>>) {
    let text = preset.text(key).map(str::to_string);
    (text, preset.value(key).map(<[String]>::to_vec))
}

// contract: PRE-44
#[test]
fn standalone_studio_values_equal_what_studio_wrote() {
    let (ours, studio) = (standalone(), read(STUDIO_WROTE));

    let decided = studio
        .keys()
        .filter(|key| !TYPED_INTO_THE_DIALOG.contains(key));
    let differing: Vec<&str> = decided
        .filter(|key| stated(&ours, key) != stated(&studio, key))
        .collect();

    assert!(
        differing.is_empty(),
        "values unlike Studio's: {differing:?}"
    );
}
