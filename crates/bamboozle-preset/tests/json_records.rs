//! The records a JSON document lists under one key are read as their text
//! fields: what Studio's own settings file needs read, which is no preset and
//! may carry a line after its JSON.

use bamboozle_preset::records;

const LISTED: &str = "models";
const SETTINGS: &str = r#"{"app":{"version":"02.09"},"models":[
  {"model":"Printer One","nozzle_diameter":"0.2;0.4","count":7},
  {"model":"Printer Two"}]}
# a checksum line that is not JSON"#;

// contract: PRE-25
#[test]
fn json_records_are_read_by_their_text_fields() {
    let read = records(SETTINGS.as_bytes(), LISTED);

    let models: Vec<Option<&str>> = read
        .iter()
        .map(|record| record.get("model").map(String::as_str))
        .collect();
    let nozzles = read
        .first()
        .and_then(|record| record.get("nozzle_diameter"));
    let counted = read.iter().any(|record| record.contains_key("count"));
    assert_eq!(
        models,
        [Some("Printer One"), Some("Printer Two")],
        "one record for each object, in order"
    );
    assert_eq!(
        nozzles.map(String::as_str),
        Some("0.2;0.4"),
        "each text field under its name"
    );
    assert!(!counted, "a field that is no text is left out");
}

// contract: PRE-26
#[test]
fn json_records_of_nothing_listed_are_none() {
    let unlisted = records(SETTINGS.as_bytes(), "printers");
    let no_list = records(SETTINGS.as_bytes(), "app");
    let unreadable = records(b"not json", LISTED);

    let all = [unlisted, no_list, unreadable];
    assert!(
        all.iter().all(Vec::is_empty),
        "a key that lists nothing, and a document that does not read, give no record"
    );
}
