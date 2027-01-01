//! The rule of `docs/contracts/generics.md`, held on generic presets named
//! and listed the way Bambu Studio names and lists its own.

use bamboozle_run::Generics;

/// Each preset with the printers it is for, a line each.
const SHIPPED: &str = "Generic PLA @base=
Generic PLA=X1 at 0.4;P1S at 0.4
Generic PLA @H2C narrow=H2C at 0.4
Generic PLA @BBL H2C=H2C at 0.6;H2C at 0.8
Generic PLA Silk @BBL H2C=H2C at 0.4";
const PLA: &str = "Generic PLA @System";
/// A printer at one nozzle size, and at another.
const H2C: &str = "H2C at 0.4";
const WIDER: &str = "H2C at 0.6";

/// Generic presets told outright.
struct Told(Vec<(String, Vec<String>)>);

impl Generics for Told {
    fn held(&self) -> &[(String, Vec<String>)] {
        let Self(told) = self;
        told
    }
}

/// What is found for a preset wanted and a printer.
fn found(wanted: &str, printer: &str) -> String {
    let lines = SHIPPED.lines().filter_map(|line| line.split_once('='));
    let told = lines.map(|(name, printers)| {
        let printers = printers.split(';').map(str::to_string);
        (name.to_string(), printers.collect())
    });
    let told = Told(told.collect());
    told.parent(wanted, printer).unwrap_or_default()
}

// contract: GEN-1
#[test]
fn a_generic_preset_is_found_for_the_printer_and_its_nozzle() {
    assert_eq!(found(PLA, H2C), "Generic PLA @H2C narrow");
    assert_eq!(found(PLA, WIDER), "Generic PLA @BBL H2C");
    assert_eq!(found(PLA, "P1S at 0.4"), "Generic PLA");
}

// contract: GEN-2
#[test]
fn a_generic_preset_is_found_under_a_shorter_name_or_not_at_all() {
    let silk = "Generic PLA Silk @System";

    assert_eq!(found(silk, H2C), "Generic PLA Silk @BBL H2C");
    assert_eq!(found(silk, WIDER), found(PLA, WIDER), "silk at no 0.6");
    assert_eq!(found("Generic PLA Matte @System", H2C), found(PLA, H2C));
    assert_eq!(found("Generic ABS @System", H2C), String::new());
    assert_eq!(found(PLA, "nobody's printer"), String::new());
}
