//! `bamboozle` with no verb is the checkbox list: run bare, or with the
//! catalogue's flags alone, it shows the list and waits for ticks. A word it
//! does not know still answers usage.

use bamboozle_studio::CONFIGURATION;
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, Output, Stdio};

const SETTINGS: &str = r#"{"models":[{"model":"Bambu Lab H2C","nozzle_diameter":"0.4"}]}"#;
const INDEX: &str = r#"{"presets":[{"material":"Maker PETG","slicer":"BambuStudio",
  "path":"preset/petg.json","compatiblePrinters":[{"fullName":"Bambu Lab H2C 0.4 nozzle"}]}]}"#;
const USAGE: i32 = 2;

/// The command run with these words and nothing typed to it.
fn run(words: &[&str]) -> io::Result<Output> {
    let mut command = Command::new(env!("CARGO_BIN_EXE_bamboozle"));
    command.args(words).stdin(Stdio::null()).output()
}

#[test]
fn cli_default_is_the_checkbox_list() -> io::Result<()> {
    let around = Path::new(env!("CARGO_TARGET_TMPDIR")).join("default-is-the-list");
    let (studio, catalogue) = (around.join("studio"), around.join("catalogue"));
    fs::create_dir_all(&studio)?;
    fs::create_dir_all(&catalogue)?;
    fs::write(studio.join(CONFIGURATION), SETTINGS)?;
    fs::write(catalogue.join("index.json"), INDEX)?;

    let ended = run(&[
        "--catalogue-dir",
        &catalogue.to_string_lossy(),
        "--studio-dir",
        &studio.to_string_lossy(),
    ])?;

    let shown = String::from_utf8_lossy(&ended.stdout);
    assert!(
        shown.contains("[ ] 1 Maker PETG @Bambu Lab H2C 0.4 nozzle"),
        "the list is shown: {shown}"
    );
    assert!(
        shown.contains("type row numbers"),
        "and ticks are asked for: {shown}"
    );
    assert!(
        ended.status.success(),
        "with no tick typed nothing is refused"
    );
    Ok(())
}

#[test]
fn cli_default_leaves_an_unknown_word_to_usage() -> io::Result<()> {
    let asked = [run(&["--never-a-flag"])?, run(&["--studio-dir"])?];

    let codes = asked.each_ref().map(|ended| ended.status.code());
    assert_eq!(
        codes,
        [Some(USAGE), Some(USAGE)],
        "an unknown flag, and a flag with no value"
    );
    Ok(())
}
