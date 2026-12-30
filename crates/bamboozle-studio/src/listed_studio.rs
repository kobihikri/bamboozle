//! Bambu Studio on Windows and Linux, known only through the process list:
//! each system is asked in its own way whether Studio runs. Quitting and
//! reopening it are not offered there, and say so.

use crate::data_dir::{MACOS, WINDOWS};
use crate::mac_studio::{ran, MacStudio, EXACT_NAME};
use crate::process::StudioProcess;
use crate::system_tool::SystemTool;
use std::io;

/// Windows' shell and what it is run with: it ends with success exactly
/// when a process of Studio's name is listed.
const WINDOWS_ASKED: (&str, &[&str]) = (
    "powershell",
    &[
        "-NoProfile",
        "-Command",
        "exit [int](-not (Get-Process bambu-studio -ErrorAction SilentlyContinue))",
    ],
);
/// Studio's executable as Linux's process list names it.
const LINUX_EXECUTABLE: &str = "bambu-studio";
/// What a quit or a reopen is refused as.
const NO_RESTART: &str = "a restart is not offered on this system; close it yourself";

/// Studio on a system whose process list is the only thing asked.
/// Contract: docs/contracts/studio-locator.md
pub struct ListedStudio {
    run: SystemTool,
    asked: (&'static str, &'static [&'static str]),
}

impl ListedStudio {
    /// Studio on the named system, reached through a runner of its tools:
    /// Windows by name, any other system as Linux, whose process list is
    /// asked for the executable by its exact name.
    pub fn through(run: SystemTool, system: &str) -> Self {
        let linux = ("pgrep", &[EXACT_NAME, LINUX_EXECUTABLE] as &[&str]);
        let asked = if system == WINDOWS {
            WINDOWS_ASKED
        } else {
            linux
        };
        Self { run, asked }
    }

    /// Studio on the machine the command runs on, by the system's name:
    /// macOS its own way, every other system through its process list.
    pub fn on(system: &str) -> Box<dyn StudioProcess> {
        if system == MACOS {
            return Box::new(MacStudio::on_this_machine());
        }
        Box::new(Self::through(Box::new(ran), system))
    }
}

impl StudioProcess for ListedStudio {
    fn running(&self) -> bool {
        let listed = (self.run)(self.asked.0, self.asked.1);
        listed.unwrap_or(false)
    }

    fn quit(&self) -> io::Result<()> {
        Err(io::Error::other(NO_RESTART))
    }

    fn reopen(&self) -> io::Result<()> {
        Err(io::Error::other(NO_RESTART))
    }
}
