//! Finding a filament by typing, in a pseudo-terminal: clause CMD-16.
#![cfg(unix)]

use std::io;

use super::screen::{asking, in_terminal, typed, ONCE, WHOLE_RUN};
use super::{files, scratch, WRITTEN};

/// Go down to the first manufacturer, start a find, type the letter that leaves
/// when nothing is typed and erase it, type three letters of the one
/// filament's name, end the typing, tick what was found, go on, approve,
/// and leave the result.
const FIND_AND_INSTALL: &str = "\r\r\r/q\u{7f}pro\r \r\rq";

// contract: CMD-16
#[test]
fn letters_typed_after_the_find_key_reach_the_screen_as_letters() -> io::Result<()> {
    let around = scratch("guided-find")?;
    let (studio, words) = asking(&around)?;

    let (ended, drew) = typed(in_terminal(WHOLE_RUN, &words), ONCE, FIND_AND_INSTALL)?;

    let written = files(&studio);
    assert!(ended, "the find and the steps after it end well: {drew}");
    let found = written.iter().any(|(name, _)| name == WRITTEN);
    assert!(found, "the filament found is installed: {drew}");
    Ok(())
}
