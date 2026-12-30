//! One string is read out of a named section of a JSON object, as Studio's
//! configuration keeps its settings: sections of keys, not a flat list.

use bamboozle_preset::json_text_within;

/// A Studio configuration cut down to two sections and one top-level key.
const CONFIGURATION: &[u8] = br#"{
    "window": {"home_folder": "1234567890", "language": "en_GB"},
    "presets": {"machine": "A printer"},
    "header": "kept at the top"
}"#;
const SECTION: &str = "window";
const FOLDER_KEY: &str = "home_folder";
const FOLDER: &str = "1234567890";
const OTHER_SECTION_KEY: &str = "machine";
const TOP_LEVEL_KEY: &str = "header";
const ABSENT_SECTION: &str = "filaments";

// contract: PRE-23
#[test]
fn json_nested_reads_a_string_in_a_section() {
    let folder = json_text_within(CONFIGURATION, SECTION, FOLDER_KEY);

    assert_eq!(
        folder.as_deref(),
        Some(FOLDER),
        "the string in the section is read"
    );
}

// contract: PRE-24
#[test]
fn json_nested_answers_nothing_outside_the_section() {
    let outside = [
        json_text_within(CONFIGURATION, SECTION, OTHER_SECTION_KEY),
        json_text_within(CONFIGURATION, SECTION, TOP_LEVEL_KEY),
        json_text_within(CONFIGURATION, ABSENT_SECTION, FOLDER_KEY),
    ];

    assert_eq!(
        outside,
        [None, None, None],
        "only the named section's own keys answer"
    );
}
