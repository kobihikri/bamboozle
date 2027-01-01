//! Whose Bambu Studio a run writes to, as the guided screen says it.
#![cfg(unix)]

use std::io;

use super::scratch;
use super::screen::{asking, in_terminal, typed, LEAVE, ONCE, WHOLE_RUN};

const NOT_YOURS: &str = "own Bambu Studio)";

// contract: CMD-22
#[test]
fn the_result_says_whose_studio_from_the_first_page_on() -> io::Result<()> {
    let (_, words) = asking(&scratch("guided-elsewhere")?)?;

    let (ended, drew) = typed(in_terminal(WHOLE_RUN, &words), ONCE, LEAVE)?;

    assert!(drew.contains(NOT_YOURS), "said on the first page: {drew}");
    assert!(ended, "then it ends well: {drew}");
    Ok(())
}
