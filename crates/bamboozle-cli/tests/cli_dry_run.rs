//! A dry run says what an import would install and writes nothing; a refusal
//! exits 1 naming its cause, dry or not; a command nobody defined exits 2.

use bamboozle_studio::user_filament_dir;
use std::io;
use std::process::{Command, Output};

mod support;
use support::{golden_bundle, import, presets, scratch, system_profiles};

const REFUSED: i32 = 1;
const USAGE: i32 = 2;

/// The golden import where Studio holds no profile, ready to be given a flag.
fn without_profiles(case: &str) -> io::Result<Command> {
    let studio = scratch(case)?;
    let no_profiles = system_profiles().join(case);
    Ok(import(&golden_bundle(), &studio, &no_profiles))
}

/// What a command answers when it is run dry.
fn dry(command: &mut Command) -> io::Result<Output> {
    command.arg("--dry-run").output()
}

/// What a command answers to a flag, with its value, that nobody defined.
fn unknown_flag(command: &mut Command) -> io::Result<Output> {
    command.args(["--no-such-flag", "valued"]).output()
}

#[test]
fn cli_dry_run_writes_nothing() -> io::Result<()> {
    let studio = scratch("dry-writes")?;
    let mut planned = import(&golden_bundle(), &studio, &system_profiles());

    let ended = dry(&mut planned)?;

    let said = String::from_utf8_lossy(&ended.stdout);
    let stated = said.contains("would install: Polymaker HT-PLA Pro");
    assert!(ended.status.success(), "a dry run exits 0: {ended:?}");
    assert!(stated, "it says its plan: {said}");
    assert!(presets(&studio).is_empty(), "it writes no preset");
    assert!(!user_filament_dir(&studio).exists(), "nor a folder");
    Ok(())
}

#[test]
fn cli_dry_run_exit_codes() -> io::Result<()> {
    let lacking = without_profiles("dry-refused");
    let undefined = without_profiles("dry-unknown");
    let refused = lacking.and_then(|mut command| dry(&mut command))?;
    let unknown = undefined.and_then(|mut command| unknown_flag(&mut command))?;

    let cause = String::from_utf8_lossy(&refused.stderr);
    let usage = String::from_utf8_lossy(&unknown.stderr);
    let named = cause.contains("fdm_filament_template");
    let taught = usage.contains("usage: bamboozle");
    let codes = [refused.status.code(), unknown.status.code()];
    assert_eq!(codes, [Some(REFUSED), Some(USAGE)], "refused 1, unknown 2");
    assert!(named, "a refusal names its cause: {cause}");
    assert!(taught, "a usage error names the command: {usage}");
    Ok(())
}
