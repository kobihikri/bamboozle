//! A preset is written as the JSON Studio writes, so a preset read from one
//! of Studio's own files and written back is that file again.

use bamboozle_preset::{preset_from_json, preset_to_json, Preset};
use std::fs;
use std::path::Path;

/// The profile every filament inherits from, as Studio ships it: long, and
/// holding an empty list.
const SHIPPED_PROFILE: &str = "../../fixtures/studio-system/BBL/filament/fdm_filament_common.json";
const BARE_KEY: &str = "filament_notes";
const LIST_KEY: &str = "filament_colour";
const ONE_VALUE: &str = "#FFFFFF";
const MIXED: &str = "{
    \"filament_notes\": \"#FFFFFF\",
    \"filament_colour\": [
        \"#FFFFFF\"
    ]
}";

fn shipped() -> String {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(SHIPPED_PROFILE);
    fs::read_to_string(file).unwrap_or_default()
}

// contract: PRE-31
#[test]
fn json_write_round_trips_a_studio_file() {
    let shipped = shipped();
    let preset = preset_from_json(shipped.as_bytes());

    let written = preset.and_then(|read| preset_to_json(&read));

    assert!(!shipped.is_empty(), "the shipped profile is read");
    assert_eq!(
        written.as_deref(),
        Ok(shipped.as_str()),
        "written back as it was shipped"
    );
}

// contract: PRE-32
#[test]
fn json_write_keeps_text_and_lists_apart() {
    let bare = Preset::named(BARE_KEY).with_text(BARE_KEY, ONE_VALUE);
    let mixed = bare.with(LIST_KEY, vec![ONE_VALUE.to_string()]);

    let written = preset_to_json(&mixed);

    assert_eq!(
        written.as_deref(),
        Ok(MIXED),
        "a string stays a string, a list a list"
    );
}
