//! How the end of a run is told to whoever started the command.

use std::process::ExitCode;

use bamboozle_run::{Outcome, State};

const FAILED: u8 = 1;
const STUDIO_OPEN: u8 = 2;
/// The code for arguments the command does not understand.
pub const NOT_UNDERSTOOD: u8 = 3;

/// The exit code of a run: success when everything was done or the person
/// left, its own code when they left because Studio stayed open, and
/// failure otherwise.
pub fn code(outcome: &Outcome) -> ExitCode {
    let waited = outcome.visited.contains(&State::WaitingForStudio);
    match outcome.ended {
        State::Left if waited => ExitCode::from(STUDIO_OPEN),
        State::Done | State::Left => ExitCode::SUCCESS,
        _ => ExitCode::from(FAILED),
    }
}
