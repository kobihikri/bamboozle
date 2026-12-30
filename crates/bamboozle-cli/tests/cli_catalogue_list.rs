//! `bamboozle catalogue list` shows what a catalogue offers for the printers
//! set up in Studio, as a checkbox list with the tool's own installs ticked.

use bamboozle_studio::CONFIGURATION;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const SETTINGS: &str = r#"{"models":[{"model":"Bambu Lab H2C","nozzle_diameter":"0.4"}]}"#;
const INDEX: &str = r#"{"presets":[
  {"material":"Maker PETG","slicer":"BambuStudio","path":"preset/petg.json",
   "compatiblePrinters":[{"fullName":"Bambu Lab H2C 0.4 nozzle"}]},
  {"material":"Maker ABS","slicer":"BambuStudio","path":"preset/abs.json",
   "compatiblePrinters":[{"fullName":"Bambu Lab X1 Carbon 0.4 nozzle"}]},
  {"material":"Maker PLA","slicer":"BambuStudio","path":"preset/pla.json",
   "compatiblePrinters":[{"fullName":"Bambu Lab H2C 0.4 nozzle"}]}]}"#;
const INSTALLED: &str = "Maker PLA @Bambu Lab H2C 0.4 nozzle\n";
const SHOWN: &str =
    "[ ] 1 Maker PETG @Bambu Lab H2C 0.4 nozzle\n[x] 2 Maker PLA @Bambu Lab H2C 0.4 nozzle\n";
const REFUSED: i32 = 1;

/// A scratch folder holding a Studio folder and a catalogue folder.
fn laid_out(case: &str, index: Option<&str>) -> io::Result<(PathBuf, PathBuf)> {
    let around = Path::new(env!("CARGO_TARGET_TMPDIR")).join(case);
    let (studio, catalogue) = (around.join("studio"), around.join("catalogue"));
    fs::create_dir_all(studio.join("bamboozle"))?;
    fs::create_dir_all(&catalogue)?;
    fs::write(studio.join(CONFIGURATION), SETTINGS)?;
    fs::write(studio.join("bamboozle/installed.txt"), INSTALLED)?;
    index.map_or(Ok(()), |index| {
        fs::write(catalogue.join("index.json"), index)
    })?;
    Ok((studio, catalogue))
}

/// The list command run over a Studio folder and a catalogue folder.
fn list(studio: &Path, catalogue: &Path) -> io::Result<Output> {
    let mut command = Command::new(env!("CARGO_BIN_EXE_bamboozle"));
    command
        .args(["catalogue", "list", "--catalogue-dir"])
        .arg(catalogue);
    command.arg("--studio-dir").arg(studio).output()
}

#[test]
fn cli_catalogue_list_shows_offers_with_installs_ticked() -> io::Result<()> {
    let (studio, catalogue) = laid_out("catalogue-list-shows", Some(INDEX))?;

    let ended = list(&studio, &catalogue)?;

    let shown = String::from_utf8_lossy(&ended.stdout);
    assert_eq!(
        shown, SHOWN,
        "offers for the printer set up alone, the tool's install ticked"
    );
    assert!(ended.status.success(), "the list is no refusal");
    Ok(())
}

#[test]
fn cli_catalogue_list_refuses_a_catalogue_without_an_index() -> io::Result<()> {
    let (studio, catalogue) = laid_out("catalogue-list-refuses", None)?;

    let ended = list(&studio, &catalogue)?;

    let said = String::from_utf8_lossy(&ended.stderr);
    assert!(
        said.starts_with("bamboozle: refused"),
        "the refusal names its cause: {said}"
    );
    assert_eq!(ended.status.code(), Some(REFUSED), "and ends as a refusal");
    Ok(())
}
