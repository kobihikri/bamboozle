//! The guided screen on a machine that cannot reach the first manufacturer's
//! site: the page of that manufacturer says that its list is a copy.
#![cfg(unix)]

use std::io;
use std::ops::Range;

use super::offline::{NOWHERE, THROUGH};
use super::scratch;
use super::screen::{asking, in_terminal, typed, ONCE, WHOLE_RUN};

/// Open the first area, its first action and the first manufacturer; leave.
const LOOKS_AND_LEAVES: &str = "\r\r\rq";
/// The words that would give the program that manufacturer's files.
const GIVEN: Range<usize> = 3..5;
/// Words of what is said of a copy; only what changes is drawn, so they come
/// one by one.
const CALLED: &str = "copy ago";

// contract: CMD-21
#[test]
fn a_copy_is_called_one_on_the_screen() -> io::Result<()> {
    let around = scratch("the-screen-dates-a-list")?;
    let (_, mut words) = asking(&around)?;
    words.drain(GIVEN);
    let mut command = in_terminal(WHOLE_RUN, &words);
    command.env(THROUGH, NOWHERE);

    let (ended, drew) = typed(command, ONCE, LOOKS_AND_LEAVES)?;

    let said = CALLED.split_whitespace().all(|word| drew.contains(word));
    assert!(said, "said to be one, and its age: {drew}");
    assert!(ended, "and left well: {drew}");
    Ok(())
}
