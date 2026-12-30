//! `bamboozle catalogue list` says why it lists nothing: no printer is set
//! up in Studio, or the catalogue has nothing for the printers that are.

use bamboozle_studio::CONFIGURATION;
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

const PRINTER_SET_UP: &str = r#"{"models":[{"model":"Bambu Lab H2C","nozzle_diameter":"0.4"}]}"#;
const OTHER_PRINTERS_OFFER: &str = r#"{"presets":[{"material":"Maker ABS","slicer":"BambuStudio",
  "path":"preset/abs.json","compatiblePrinters":[{"fullName":"Bambu Lab X1 Carbon 0.4 nozzle"}]}]}"#;

/// What the list command said aside, over a Studio folder with these
/// settings, if any, and a catalogue for another printer.
fn said(case: &str, settings: Option<&str>) -> io::Result<String> {
    let around = Path::new(env!("CARGO_TARGET_TMPDIR")).join(case);
    let (studio, catalogue) = (around.join("studio"), around.join("catalogue"));
    fs::create_dir_all(&studio)?;
    fs::create_dir_all(&catalogue)?;
    fs::write(catalogue.join("index.json"), OTHER_PRINTERS_OFFER)?;
    settings.map_or(Ok(()), |settings| {
        fs::write(studio.join(CONFIGURATION), settings)
    })?;
    let mut command = Command::new(env!("CARGO_BIN_EXE_bamboozle"));
    command
        .args(["catalogue", "list", "--catalogue-dir"])
        .arg(&catalogue);
    let ended = command.arg("--studio-dir").arg(&studio).output()?;
    Ok(String::from_utf8_lossy(&ended.stderr).into_owned())
}

#[test]
fn cli_catalogue_empty_names_a_studio_with_no_printer() -> io::Result<()> {
    let aside = said("catalogue-empty-no-printer", None)?;

    assert!(
        aside.contains("no printer is set up"),
        "the missing printer is named: {aside}"
    );
    Ok(())
}

#[test]
fn cli_catalogue_empty_names_a_catalogue_with_nothing_for_the_printers() -> io::Result<()> {
    let aside = said("catalogue-empty-no-offer", Some(PRINTER_SET_UP))?;

    assert!(
        aside.contains("offers nothing for"),
        "the empty offer is named: {aside}"
    );
    assert!(
        !aside.contains("no printer is set up"),
        "and the printer is not blamed: {aside}"
    );
    Ok(())
}
