//! Bambu Studio as a running program: whether it runs, and how it is quit
//! and reopened. Each platform answers in its own way behind this port.

use bamboozle_preset::Refusal;
use std::io;

/// The name a refusal about the program itself is filed under.
const STUDIO: &str = "Bambu Studio";
/// What each refusal reads as.
const RUNNING: &str =
    "is running, and it reads presets only when it starts; quit it, or ask for a restart";
const NOT_QUIT: &str = "could not be quit";
const NOT_REOPENED: &str = "could not be reopened";

/// What the guard needs of the Studio program on this machine.
pub trait StudioProcess {
    /// Whether Studio is running now.
    fn running(&self) -> bool;
    /// Asks Studio to quit and answers once it has.
    fn quit(&self) -> io::Result<()>;
    /// Opens Studio again.
    fn reopen(&self) -> io::Result<()>;
}

/// Runs a write only while Studio is closed: refused while it runs, unless
/// a restart was asked for, in which case Studio is quit first and reopened after.
pub fn while_closed<W>(process: &dyn StudioProcess, restart: bool, write: W) -> Result<(), Refusal>
where
    W: FnOnce() -> Result<(), Refusal>,
{
    if process.running() {
        around_restart(process, restart, write)
    } else {
        write()
    }
}

/// Quits a running Studio, writes, and reopens it whether or not the write
/// was refused; the write's own refusal is the one answered.
fn around_restart<W>(process: &dyn StudioProcess, restart: bool, write: W) -> Result<(), Refusal>
where
    W: FnOnce() -> Result<(), Refusal>,
{
    let asked = restart.then_some(());
    asked.ok_or_else(|| Refusal::of(STUDIO, RUNNING))?;
    process.quit().map_err(|error| caused(NOT_QUIT, &error))?;
    let written = write();
    let reopened = process
        .reopen()
        .map_err(|error| caused(NOT_REOPENED, &error));
    written.and(reopened)
}

fn caused(what: &str, error: &io::Error) -> Refusal {
    Refusal::of(STUDIO, &format!("{what}: {error}"))
}
