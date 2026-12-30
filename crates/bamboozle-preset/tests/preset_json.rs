//! A preset is read from Studio's JSON: keys in file order, a bare string
//! apart from a list, and a value that is neither refused by its key.

use bamboozle_preset::{preset_from_json, NAME_KEY};

const PRESET_JSON: &[u8] = br#"{
    "type": "filament",
    "name": "Vendor PC @BBL X1C",
    "filament_vendor": ["Vendor"],
    "description": "a vendor preset",
    "nozzle_temperature": ["270", "270"]
}"#;
const PARSED_NAME: &str = "Vendor PC @BBL X1C";
const LIST_KEY: &str = "nozzle_temperature";
const LISTED_VALUE: &str = "270";
const TEXT_KEY: &str = "description";
const TEXT_VALUE: &str = "a vendor preset";
const FILE_ORDER: [&str; 5] = ["type", NAME_KEY, "filament_vendor", TEXT_KEY, LIST_KEY];
/// A preset whose one odd value is a number, which no Studio preset carries.
const ODD_KEY: &str = "filament_density";
const ODD_JSON: &[u8] = br#"{"name": "Odd", "filament_density": 1.2}"#;
const NOT_JSON: &[u8] = b"not json at all";
/// A list one of whose members is a number, and JSON that is no object.
const ODD_LIST: &[u8] = br#"{"name": "Odd", "filament_density": ["1.2", 1.2]}"#;
const NO_OBJECT: &[u8] = b"[]";

// contract: PRE-33
#[test]
fn preset_json_keeps_file_order() -> Result<(), String> {
    let preset = preset_from_json(PRESET_JSON)?;

    let keys: Vec<&str> = preset.keys().collect();

    assert_eq!(
        keys, FILE_ORDER,
        "keys stand in the order the file wrote them"
    );
    assert_eq!(
        preset.name(),
        PARSED_NAME,
        "the preset is named by its name key"
    );
    Ok(())
}

// contract: PRE-34
#[test]
fn preset_json_tells_text_from_list() -> Result<(), String> {
    let preset = preset_from_json(PRESET_JSON)?;

    assert_eq!(
        preset.text(TEXT_KEY),
        Some(TEXT_VALUE),
        "a JSON string is read as text"
    );
    assert_eq!(preset.text(LIST_KEY), None, "a JSON array is not text");
    let listed = [LISTED_VALUE.to_string(), LISTED_VALUE.to_string()];
    assert_eq!(
        preset.value(LIST_KEY),
        Some(listed.as_slice()),
        "and is read as a list"
    );
    Ok(())
}

// contract: PRE-35
#[test]
fn preset_json_refuses_a_value_that_is_neither() {
    let refused = preset_from_json(ODD_JSON).err().unwrap_or_default();

    assert!(
        refused.contains(ODD_KEY),
        "the refusal names the key: {refused}"
    );
}

// contract: PRE-35
#[test]
fn preset_json_refuses_a_list_holding_what_is_no_string() {
    let refused = preset_from_json(ODD_LIST).err().unwrap_or_default();

    assert!(refused.contains(ODD_KEY), "names the key: {refused}");
}

// contract: PRE-45
#[test]
fn preset_json_refuses_json_that_is_no_object() {
    let refused = preset_from_json(NO_OBJECT).err().unwrap_or_default();

    assert!(!refused.is_empty(), "a list is no preset");
}

// contract: PRE-36
#[test]
fn preset_json_refuses_what_is_not_json() {
    assert!(
        preset_from_json(NOT_JSON).is_err(),
        "bytes that are no JSON are refused"
    );
}
