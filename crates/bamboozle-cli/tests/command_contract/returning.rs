//! Going back from a run that ended, in a pseudo-terminal: clause PAG-11.
#![cfg(unix)]

use std::io;

use super::scratch;
use super::screen::{asking, in_terminal, typed, ONCE, WHOLE_RUN};

/// Go down to the second manufacturer, whose file was not brought, end the
/// wait for it, go back from how that ended, and leave. Two escapes sent together are one Esc.
const FAIL_AND_RETURN: &str = "\r\r\u{1b}[B\r\u{1b}\u{1b}\u{1b}\u{1b}q";
/// A folder of downloads that is not there.
const NOTHING_SAVED: &str = "nothing-saved";
/// A word of the path of a result, and how the first manufacturer's
/// files arrive, which the list then says.
const ENDED: &str = "went";
const LISTED: &str = "fetch";

// contract: PAG-11
#[test]
fn a_run_that_failed_goes_back_to_the_manufacturers() -> io::Result<()> {
    let around = scratch("guided-returns")?;
    let (_, mut words) = asking(&around)?;
    words.pop();
    words.push(around.join(NOTHING_SAVED).into());

    let (_, drew) = typed(in_terminal(WHOLE_RUN, &words), ONCE, FAIL_AND_RETURN)?;

    let after = drew.rsplit_once(ENDED).map(|(_, after)| after);
    let listed = after.is_some_and(|after| after.contains(LISTED));
    assert!(listed, "the manufacturers are listed again: {drew}");
    Ok(())
}
