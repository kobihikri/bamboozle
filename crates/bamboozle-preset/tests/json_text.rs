//! One string is read out of a JSON object that is no preset: the object may
//! hold lists of objects, which a preset never does.

use bamboozle_preset::{json_text, VERSION_KEY};

/// A profile set's description, shaped as Studio writes it.
const PROFILE_SET: &[u8] = br#"{
    "name": "Bambulab",
    "version": "02.00.00.54",
    "filament_list": [
        {"name": "fdm_filament_common", "sub_path": "filament/fdm_filament_common.json"}
    ]
}"#;
const SET_VERSION: &str = "02.00.00.54";
const LIST_KEY: &str = "filament_list";
const ABSENT_KEY: &str = "force_update";
const NOT_AN_OBJECT: &[u8] = b"[\"02.00.00.54\"]";

// contract: PRE-29
#[test]
fn json_text_reads_a_top_level_string() {
    let version = json_text(PROFILE_SET, VERSION_KEY);

    assert_eq!(
        version.as_deref(),
        Some(SET_VERSION),
        "the string at the key is read"
    );
}

// contract: PRE-30
#[test]
fn json_text_answers_nothing_where_no_string_stands() {
    assert_eq!(
        json_text(PROFILE_SET, LIST_KEY),
        None,
        "a list is no string"
    );
    assert_eq!(
        json_text(PROFILE_SET, ABSENT_KEY),
        None,
        "an absent key holds nothing"
    );
    assert_eq!(
        json_text(NOT_AN_OBJECT, VERSION_KEY),
        None,
        "a list has no keys"
    );
}
