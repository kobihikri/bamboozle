//! For each record a JSON document lists under a key, the texts one field
//! holds across a list nested inside it: what a vendor's index needs read,
//! where each preset lists the printers it is for as objects.

use bamboozle_preset::nested_texts;

const INDEX: &str = r#"{"presets":[
  {"path":"a.json","compatiblePrinters":[{"fullName":"Printer One 0.4 nozzle"},{"fullName":"Printer One 0.6 nozzle"}]},
  {"path":"b.json"},
  {"path":"c.json","compatiblePrinters":[{"model":"unnamed"},{"fullName":"Printer Two 0.4 nozzle"}]}]}"#;
const WITHIN: (&str, &str) = ("compatiblePrinters", "fullName");

// contract: PRE-21
#[test]
fn json_nested_texts_are_read_for_each_record() {
    let read = nested_texts(INDEX.as_bytes(), "presets", WITHIN);

    let expected: [&[&str]; 3] = [
        &["Printer One 0.4 nozzle", "Printer One 0.6 nozzle"],
        &[],
        &["Printer Two 0.4 nozzle"],
    ];
    assert_eq!(read, expected, "one list for each record, in order; a record with no list, and an item without the field, give nothing");
}

// contract: PRE-22
#[test]
fn json_nested_texts_of_nothing_listed_are_none() {
    let read = nested_texts(INDEX.as_bytes(), "materials", WITHIN);

    assert!(
        read.is_empty(),
        "a key that lists nothing gives no list: {read:?}"
    );
}
