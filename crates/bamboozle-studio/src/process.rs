//! Bambu Studio as a running program: whether it runs, and how it is quit
//! and reopened. Each platform answers in its own way behind this port.

use std::io;

/// What is asked of the Studio program on this machine.
/// Contract: docs/contracts/studio-locator.md
pub trait StudioProcess {
    /// Whether Studio is running now.
    fn running(&self) -> bool;
    /// Asks Studio to quit and answers once it has.
    fn quit(&self) -> io::Result<()>;
    /// Opens Studio again.
    fn reopen(&self) -> io::Result<()>;
}
