//! The command is called `bamboozle`: its usage and its refusals speak under
//! that name.

use std::io;
use std::process::Command;

const NO_SUCH_BUNDLE: &str = "no-such-bundle.bbsflmt";

/// What the command writes to its error stream for these words.
fn complaint(words: &[&str]) -> io::Result<String> {
    let ended = Command::new(env!("CARGO_BIN_EXE_bamboozle"))
        .args(words)
        .output()?;
    Ok(String::from_utf8_lossy(&ended.stderr).into_owned())
}

#[test]
fn cli_name_is_in_the_usage() -> io::Result<()> {
    let usage = complaint(&["help"])?;

    let both = [
        "usage: bamboozle import filament",
        "bamboozle verify filament",
    ];
    let named = both.iter().all(|line| usage.contains(line));
    assert!(named, "both verbs are taught under the name: {usage}");
    Ok(())
}

#[test]
fn cli_name_is_on_a_refusal() -> io::Result<()> {
    let refusal = complaint(&["import", "filament", NO_SUCH_BUNDLE, "--dry-run"])?;

    let named = refusal.starts_with("bamboozle: refused");
    assert!(named, "a refusal speaks under the name: {refusal}");
    Ok(())
}
