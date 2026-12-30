//! A vendor's stored preset is for every printer it lists; what is installed
//! is for the printers the user chose among them, and for no other.

use bamboozle_preset::{chosen_for, Preset, PRINTERS_KEY};

const STORED: &str = "Maker PLA @BBL H2C";
const KEPT_SETTING: &str = "filament_type";

/// A stored preset for three nozzles of one printer.
fn stored() -> Preset {
    let printers = [
        "Bambu Lab H2C 0.2 nozzle",
        "Bambu Lab H2C 0.4 nozzle",
        "Bambu Lab H2C 0.8 nozzle",
    ];
    let listed = printers.iter().map(|name| name.to_string()).collect();
    Preset::named(STORED)
        .with(PRINTERS_KEY, listed)
        .with(KEPT_SETTING, vec!["PLA".to_string()])
}

/// The printers a preset is for once these were chosen.
fn printers_after(chosen: &[&str]) -> Vec<String> {
    let chosen: Vec<String> = chosen.iter().map(|name| name.to_string()).collect();
    let narrowed = chosen_for(&stored(), &chosen);
    narrowed.value(PRINTERS_KEY).unwrap_or_default().to_vec()
}

// contract: PRE-1
#[test]
fn catalogue_choice_keeps_the_chosen_printers_alone() {
    let kept = printers_after(&[
        "Bambu Lab H2C 0.8 nozzle",
        "Bambu Lab H2C 0.4 nozzle",
        "Bambu Lab P1P 0.4 nozzle",
    ]);

    let expected = ["Bambu Lab H2C 0.4 nozzle", "Bambu Lab H2C 0.8 nozzle"];
    assert_eq!(
        kept, expected,
        "the chosen among its own, in its own order; a printer it is not for is not added"
    );
}

// contract: PRE-2
#[test]
fn catalogue_choice_of_none_leaves_no_printer() {
    let narrowed = chosen_for(&stored(), &[]);

    let printers = narrowed.value(PRINTERS_KEY).unwrap_or_default();
    assert!(
        printers.is_empty(),
        "nothing chosen, nothing to install for: {printers:?}"
    );
    assert!(
        narrowed.value(KEPT_SETTING).is_some(),
        "its other settings stand"
    );
}
