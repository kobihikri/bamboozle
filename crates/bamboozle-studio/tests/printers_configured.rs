//! The printers set up in Studio are read from its settings file as the
//! printer presets a filament can be made for: one for each model and nozzle.

use bamboozle_studio::configured_printers;

const SETTINGS: &str = r#"{"models":[
  {"model":"Bambu Lab H2C","nozzle_diameter":"0.2;0.4","vendor":"BBL"},
  {"model":"Voron 2.4 300","nozzle_diameter":"0.4","vendor":"Voron"},
  {"nozzle_diameter":"0.6"},
  {"model":"A printer with no nozzle"}]}"#;

#[test]
fn printers_configured_are_named_as_studio_names_them() {
    let printers = configured_printers(SETTINGS.as_bytes());

    let named = [
        "Bambu Lab H2C 0.2 nozzle",
        "Bambu Lab H2C 0.4 nozzle",
        "Voron 2.4 300 0.4 nozzle",
    ];
    assert_eq!(
        printers, named,
        "a preset for each nozzle of each model, and none for a record lacking either"
    );
}

#[test]
fn printers_configured_in_no_settings_are_none() {
    let printers = configured_printers(b"{}");

    assert!(
        printers.is_empty(),
        "settings listing no model name no printer: {printers:?}"
    );
}
