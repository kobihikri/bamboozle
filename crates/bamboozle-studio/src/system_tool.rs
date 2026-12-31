//! How a platform's Studio reaches the system's own tools, and the one place
//! in this crate where a real tool of this machine is started. No test runs
//! what starts one, so this file is left out of the coverage measure.

use crate::data_dir::MACOS;
use crate::listed_studio::ListedStudio;
use crate::mac_studio::MacStudio;
use crate::process::StudioProcess;
use std::io;
use std::process::{Command, Stdio};
use std::time::Duration;

/// One of the system's tools run with its arguments: whether it succeeded.
/// Contract: docs/contracts/studio-locator.md
pub type SystemTool = Box<dyn Fn(&str, &[&str]) -> io::Result<bool>>;

/// How far apart the looks at the process list are while a quit is awaited.
const QUIT_PAUSE: Duration = Duration::from_millis(200);

/// Runs one of this machine's own tools and answers whether it succeeded.
fn ran(program: &str, arguments: &[&str]) -> io::Result<bool> {
    let ended = Command::new(program).args(arguments).output()?;
    Ok(ended.status.success())
}

/// Starts a program and leaves it to itself: it is not waited for, and what it
/// says does not reach the terminal.
pub(crate) fn begun(program: &str, arguments: &[&str]) -> io::Result<bool> {
    let mut command = Command::new(program);
    command.args(arguments).stdin(Stdio::null());
    command.stdout(Stdio::null()).stderr(Stdio::null());
    command.spawn().map(|_| true)
}

/// Studio on the machine the command runs on, by the system's name: macOS
/// its own way, every other system through its process list.
pub(crate) fn studio_on(system: &str) -> Box<dyn StudioProcess> {
    if system == MACOS {
        let (run, pause): (SystemTool, _) = (Box::new(ran), QUIT_PAUSE);
        return Box::new(MacStudio { run, pause });
    }
    Box::new(ListedStudio::through(Box::new(ran), system))
}
