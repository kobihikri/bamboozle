//! Bambu Studio on macOS, driven through the system's own tools, each named
//! by its full path. A quit is watched a bounded number of times.

use crate::data_dir::DATA_FOLDER as EXECUTABLE;
use crate::process::StudioProcess;
use crate::system_tool::SystemTool;
use std::io;
use std::process::Command;
use std::thread;
use std::time::Duration;

/// The process list, asked for one executable by its exact name.
const PROCESS_LIST: &str = "/usr/bin/pgrep";
pub(crate) const EXACT_NAME: &str = "-x";
/// The scripting tool a quit is asked through, as the user's own quit is.
const SCRIPTING: &str = "/usr/bin/osascript";
const ONE_LINE: &str = "-e";
/// The launcher, asked for the application by its bundle identifier.
const LAUNCHER: &str = "/usr/bin/open";
const BY_BUNDLE: &str = "-b";
const BUNDLE: &str = "com.bambulab.bambu-studio";
/// How long a quit is given: this many looks at the process list, this far apart.
const QUIT_LOOKS: usize = 50;
const QUIT_PAUSE: Duration = Duration::from_millis(200);
const STILL_RUNNING: &str = "it was asked to quit and is still running";
const NOT_LAUNCHED: &str = "the system would not open it";

/// Studio as macOS runs it, reached through a runner of the system's tools
/// that answers whether the tool succeeded.
/// Contract: docs/contracts/studio-locator.md
pub struct MacStudio {
    run: SystemTool,
    pause: Duration,
}

pub(crate) fn ran(program: &str, arguments: &[&str]) -> io::Result<bool> {
    let ended = Command::new(program).args(arguments).output()?;
    Ok(ended.status.success())
}

fn done(succeeded: bool, failure: &str) -> io::Result<()> {
    let failed = || io::Error::other(failure);
    succeeded.then_some(()).ok_or_else(failed)
}

impl MacStudio {
    /// Studio on the machine the command runs on.
    pub fn on_this_machine() -> Self {
        Self {
            run: Box::new(ran),
            pause: QUIT_PAUSE,
        }
    }

    /// Studio reached through stand-in tools, with no pause between looks.
    pub fn through(run: SystemTool) -> Self {
        let pause = Duration::ZERO;
        Self { run, pause }
    }

    /// Whether Studio is gone from the process list, looked at after a pause.
    fn left(&self) -> bool {
        thread::sleep(self.pause);
        !self.running()
    }
}

impl StudioProcess for MacStudio {
    fn running(&self) -> bool {
        let listed = (self.run)(PROCESS_LIST, &[EXACT_NAME, EXECUTABLE]);
        listed.unwrap_or(false)
    }

    fn quit(&self) -> io::Result<()> {
        let script = format!("tell application id \"{BUNDLE}\" to quit");
        let asked = (self.run)(SCRIPTING, &[ONE_LINE, &script])?;
        let gone = asked && (usize::MIN..QUIT_LOOKS).any(|_| self.left());
        done(gone, STILL_RUNNING)
    }

    fn reopen(&self) -> io::Result<()> {
        let opened = (self.run)(LAUNCHER, &[BY_BUNDLE, BUNDLE])?;
        done(opened, NOT_LAUNCHED)
    }
}
