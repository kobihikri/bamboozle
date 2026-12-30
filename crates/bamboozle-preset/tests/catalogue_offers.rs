//! A vendor's index is turned into what the catalogue offers: its Bambu
//! Studio presets, each for the printers the user has set up, and none for a
//! printer they have not.

use bamboozle_preset::offers;

const INDEX: &str = r#"{"presets":[
  {"material":"Maker PLA","slicer":"BambuStudio","path":"preset/pla-h2c.json",
   "compatiblePrinters":[{"fullName":"Bambu Lab H2C 0.4 nozzle"},{"fullName":"Bambu Lab H2C 0.8 nozzle"}]},
  {"material":"Maker PLA","slicer":"OrcaSlicer","path":"preset/pla-h2c-orca.json",
   "compatiblePrinters":[{"fullName":"Bambu Lab H2C 0.4 nozzle"}]},
  {"material":"Maker PLA","slicer":"BambuStudio","path":"preset/pla-x1.json",
   "compatiblePrinters":[{"fullName":"Bambu Lab X1 Carbon 0.4 nozzle"}]},
  {"material":"Maker PETG","slicer":"BambuStudio","path":"preset/petg-p1p.json",
   "compatiblePrinters":[{"fullName":"Bambu Lab P1P 0.4 nozzle"}]}]}"#;

/// The printers the user has set up.
fn set_up() -> Vec<String> {
    let names = ["Bambu Lab H2C 0.4 nozzle", "Bambu Lab P1P 0.4 nozzle"];
    names.iter().map(|name| name.to_string()).collect()
}

// contract: PRE-3
#[test]
fn catalogue_offers_studio_presets_for_printers_set_up() {
    let offered = offers(INDEX.as_bytes(), &set_up());

    let seen: Vec<(&str, &str, Vec<&str>)> = offered
        .iter()
        .map(|offer| {
            (
                offer.material.as_str(),
                offer.path.as_str(),
                offer.printers.iter().map(String::as_str).collect(),
            )
        })
        .collect();
    let expected = [
        (
            "Maker PLA",
            "preset/pla-h2c.json",
            vec!["Bambu Lab H2C 0.4 nozzle"],
        ),
        (
            "Maker PETG",
            "preset/petg-p1p.json",
            vec!["Bambu Lab P1P 0.4 nozzle"],
        ),
    ];
    assert_eq!(
        seen, expected,
        "Studio's presets alone, each for the printers set up alone"
    );
}

// contract: PRE-4
#[test]
fn catalogue_offers_nothing_without_a_printer() {
    let offered = offers(INDEX.as_bytes(), &[]);

    assert!(
        offered.is_empty(),
        "with no printer set up nothing is offered"
    );
}
