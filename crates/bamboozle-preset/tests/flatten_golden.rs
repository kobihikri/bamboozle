//! The golden vendor preset, flattened over the fixture system profiles and
//! made standalone, states at every key the reference holds the value Studio
//! itself resolved for that preset.

use bamboozle_preset::Flattener;
use bamboozle_preset::{
    preset_from_json, standalone_presets, Preset, StudioFlattener, INCLUDE_KEY, INHERITS_KEY,
};
use std::fs;
use std::iter;

/// The fixtures, from the crate folder the tests run in.
const FIXTURES: &str = "../../fixtures/";
const GOLDEN: &str = "golden/polymaker-ht-pla-pro-h2c/source.json";
const STUDIO_RESOLVED: &str = "golden/polymaker-ht-pla-pro-h2c/studio-resolved.json";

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

/// The golden preset as the tool would install it.
fn standalone() -> Preset {
    let golden = read(GOLDEN);
    let parent = golden.text(INHERITS_KEY).unwrap_or_default();
    let flat = StudioFlattener.flatten(&golden, &chain(parent));
    let presets = standalone_presets(&flat, None, &[]);
    presets.into_iter().next().unwrap_or(golden)
}

/// What a preset states at a key, as text or as a list.
fn stated(preset: &Preset, key: &str) -> (Option<String>, Option<Vec<String>>) {
    let text = preset.text(key).map(str::to_string);
    (text, preset.value(key).map(<[String]>::to_vec))
}

// contract: PRE-8
#[test]
fn flatten_golden_equals_studio_resolved() {
    let (ours, studio) = (standalone(), read(STUDIO_RESOLVED));

    let unlike = |key: &&str| stated(&ours, key) != stated(&studio, key);
    let differing: Vec<&str> = studio.keys().filter(unlike).collect();

    assert!(
        differing.is_empty(),
        "values unlike Studio's: {differing:?}"
    );
}
