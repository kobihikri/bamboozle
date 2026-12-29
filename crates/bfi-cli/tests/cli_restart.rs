//! The command takes `--restart`, the leave to quit a running Studio and
//! reopen it around the write, and its usage names the flag.

use std::io;

mod support;
use support::{golden_bundle, import, presets, scratch, system_profiles};

const RESTART: &str = "--restart";

#[test]
fn cli_restart_is_accepted() -> io::Result<()> {
    let studio = scratch("restart-accepted")?;
    let mut planned = import(&golden_bundle(), &studio, &system_profiles());

    let ended = planned.args([RESTART, "--dry-run"]).output()?;

    assert!(
        ended.status.success(),
        "the flag is one the command knows: {ended:?}"
    );
    assert!(
        presets(&studio).is_empty(),
        "and a dry run still writes nothing"
    );
    Ok(())
}

#[test]
fn cli_restart_is_named_in_the_usage() -> io::Result<()> {
    let studio = scratch("restart-usage")?;
    let mut unknown = import(&golden_bundle(), &studio, &system_profiles());

    let ended = unknown.arg("--no-such-flag").output()?;

    let usage = String::from_utf8_lossy(&ended.stderr);
    assert!(usage.contains(RESTART), "the usage names the flag: {usage}");
    Ok(())
}
