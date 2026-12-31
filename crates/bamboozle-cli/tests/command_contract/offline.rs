//! A machine that cannot reach the first manufacturer's site: every request
//! is sent through a proxy that is not there, so none leaves this machine.

use std::io;

use super::{files, flag, named, program, said, scratch, studio};
use super::{ADD, DOWNLOADS, PLAIN, STUDIO_DIR, WRITTEN, YES};

/// The variable a proxy is named in, and one no machine runs.
pub(super) const THROUGH: &str = "ALL_PROXY";
pub(super) const NOWHERE: &str = "http://127.0.0.1:1";

// contract: CMD-20
#[test]
fn polymaker_lists_without_its_site() -> io::Result<()> {
    let around = scratch("the-site-is-down")?;
    let studio = studio(&around)?;
    let mut command = program();
    command.env(THROUGH, NOWHERE).arg(flag(PLAIN));
    command.arg(flag(STUDIO_DIR)).arg(&studio);
    command.arg(flag(DOWNLOADS)).arg(&around);

    let ended = command.args([flag(ADD), named().0, flag(YES)]).output()?;

    let said = said(&ended);
    let written = files(&studio).iter().any(|(name, _)| name == WRITTEN);
    assert!(written, "installed from the copy carried: {said}");
    assert!(ended.status.success(), "and the run ended well: {said}");
    Ok(())
}
