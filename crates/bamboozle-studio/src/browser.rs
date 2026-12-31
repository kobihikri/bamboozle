//! The person's browser: a page is handed to what their system opens pages
//! with, or to the program they named, and not waited for.

use crate::data_dir::{MACOS, WINDOWS};
use crate::mac_studio::LAUNCHER;
use crate::system_tool::{begun, SystemTool};

/// What opens a page on Windows, and on every system but it and macOS.
const EXPLORER: &str = "explorer";
const DESKTOP: &str = "xdg-open";

/// What opens a page for the person.
/// Contract: docs/contracts/browser.md
pub struct Browser {
    run: SystemTool,
    opener: String,
}

/// What this system opens a page with.
fn opener(system: &str) -> &'static str {
    match system {
        MACOS => LAUNCHER,
        WINDOWS => EXPLORER,
        _ => DESKTOP,
    }
}

impl Browser {
    /// The browser of the named system, or the program the person named,
    /// reached through a runner of programs.
    pub fn through(run: SystemTool, (system, named): (&str, Option<String>)) -> Self {
        let named = named.filter(|named| !named.is_empty());
        let opener = named.unwrap_or_else(|| opener(system).to_string());
        Self { run, opener }
    }

    /// The browser of the machine the command runs on.
    pub fn on(system: &str, named: Option<String>) -> Self {
        Self::through(Box::new(begun), (system, named))
    }

    /// Hands this page over, and answers whether something took it.
    pub fn open(&self, page: &str) -> bool {
        (self.run)(&self.opener, &[page]).unwrap_or_default()
    }
}
