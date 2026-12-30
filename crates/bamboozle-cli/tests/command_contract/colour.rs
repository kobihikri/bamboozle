//! The guided screen without colour, in a pseudo-terminal: clause CMD-17.
#![cfg(unix)]

use std::io;
use std::path::Path;

use super::scratch;
use super::screen::{asking, in_terminal, typed, LEAVE, ONCE, WHOLE_RUN};

/// The variable that asks for no colour, what it is set to, and what a
/// terminal is sent before the number of a colour.
const NO_COLOUR: &str = "NO_COLOR";
const ASKED: &str = "1";
const A_COLOUR: &str = "[38;5;";

/// Whether the screen was left well, and whether it sent any colour, with
/// the variable set to this or not set at all.
fn coloured(around: &Path, asked: Option<&str>) -> io::Result<(bool, bool)> {
    let (_, words) = asking(around)?;
    let mut command = in_terminal(WHOLE_RUN, &words);
    command.env_remove(NO_COLOUR);
    command.envs(asked.map(|held| (NO_COLOUR, held)));
    let (ended, drew) = typed(command, ONCE, LEAVE)?;
    Ok((ended, drew.contains(A_COLOUR)))
}

// contract: CMD-17
#[test]
fn the_screen_sends_no_colour_where_none_is_asked_for() -> io::Result<()> {
    let around = scratch("guided-no-colour")?;

    let usual = coloured(&around.join("usual"), None)?;
    let bare = coloured(&around.join("bare"), Some(ASKED))?;

    assert_eq!(usual, (true, true), "left well, in colour as usual");
    assert_eq!(bare, (true, false), "left well, with not one colour");
    Ok(())
}
