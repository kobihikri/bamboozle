//! A preset keeps its settings in the order they were written, and tells a
//! setting that is a bare string from one that is a list.

use bamboozle_preset::{Preset, INHERITS_KEY, PRINTERS_KEY};

const ORDERED_NAME: &str = "Vendor PA @BBL X1E";
/// Keys written latest-in-the-alphabet first, so a sorted preset reorders them.
const WRITTEN_FIRST: &str = "vendor_note";
const WRITTEN_SECOND: &str = INHERITS_KEY;
const WRITTEN_THIRD: &str = PRINTERS_KEY;
const VERSION_TEXT: &str = "2.7.0.7";
const PARENT_TEXT: &str = "Generic PA @base";
const PRINTER: &str = "Bambu Lab X1E 0.4 nozzle";

fn written() -> Preset {
    Preset::named(ORDERED_NAME)
        .with_text(WRITTEN_FIRST, VERSION_TEXT)
        .with_text(WRITTEN_SECOND, PARENT_TEXT)
        .with(WRITTEN_THIRD, vec![PRINTER.to_string()])
}

// contract: PRE-37
#[test]
fn preset_order_lists_keys_as_written() {
    let preset = written();

    let keys: Vec<&str> = preset.keys().collect();

    let expected = vec![WRITTEN_FIRST, WRITTEN_SECOND, WRITTEN_THIRD];
    assert_eq!(keys, expected, "keys stand in the order they were written");
}

// contract: PRE-38
#[test]
fn preset_order_rewriting_a_key_keeps_its_place() {
    let preset = written().with_text(WRITTEN_FIRST, PARENT_TEXT);

    let first = preset.keys().next();

    assert_eq!(
        first,
        Some(WRITTEN_FIRST),
        "a rewritten key stays where it stood"
    );
    assert_eq!(
        preset.text(WRITTEN_FIRST),
        Some(PARENT_TEXT),
        "and carries its new value"
    );
}

// contract: PRE-39
#[test]
fn preset_order_tells_text_from_list() {
    let preset = written();

    assert_eq!(
        preset.text(WRITTEN_SECOND),
        Some(PARENT_TEXT),
        "a bare string reads back as text"
    );
    assert_eq!(preset.text(WRITTEN_THIRD), None, "a list is not text");
}
