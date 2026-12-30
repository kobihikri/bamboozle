//! Bambu Studio on Windows and Linux: whether it runs is read from that
//! system's own process list, and a restart is refused, not pretended.

use bamboozle_studio::{ListedStudio, StudioProcess, LINUX, WINDOWS};
use std::cell::RefCell;
use std::io;
use std::rc::Rc;

const UNREADABLE: &str = "no process list";
const WINDOWS_ROW: usize = 0;
const LINUX_ROW: usize = 1;

/// A Studio on one system whose process list answers as told; every tool
/// run is noted with its arguments.
fn studio(system: &str, listed: bool) -> (ListedStudio, Rc<RefCell<Vec<String>>>) {
    let noted = Rc::new(RefCell::new(Vec::new()));
    let notes = Rc::clone(&noted);
    let run = move |program: &str, arguments: &[&str]| {
        notes
            .borrow_mut()
            .push(format!("{program} {}", arguments.join(" ")));
        Ok(listed)
    };
    (ListedStudio::through(Box::new(run), system), noted)
}

// contract: LOC-10
#[test]
fn listed_studio_reads_running_from_each_systems_process_list() {
    let (windows, asked_of_windows) = studio(WINDOWS, true);
    let (linux, asked_of_linux) = studio(LINUX, true);
    let (closed, _) = studio(WINDOWS, false);

    let answers = [windows.running(), linux.running(), closed.running()];

    assert_eq!(
        answers,
        [true, true, false],
        "listed on each system, and not listed"
    );
    let asked = [
        asked_of_windows.borrow().concat(),
        asked_of_linux.borrow().concat(),
    ];
    assert!(
        asked[WINDOWS_ROW].starts_with("powershell -NoProfile -Command exit ")
            && asked[WINDOWS_ROW].contains("(Get-Process bambu-studio "),
        "Windows is asked its own way: {asked:?}"
    );
    assert!(
        asked[LINUX_ROW] == "pgrep -x bambu-studio",
        "Linux is asked its own way: {asked:?}"
    );
}

// contract: LOC-11
#[test]
fn listed_studio_takes_no_list_as_not_running() {
    let unlisted = ListedStudio::through(Box::new(|_, _| Err(io::Error::other(UNREADABLE))), LINUX);

    assert!(
        !unlisted.running(),
        "a process list that cannot be read names no Studio"
    );
}

// contract: LOC-12
#[test]
fn listed_studio_refuses_a_restart() {
    let (running, noted) = studio(WINDOWS, true);

    let asked = (running.quit(), running.reopen());

    assert!(
        asked.0.is_err() && asked.1.is_err(),
        "neither quit nor reopened: {asked:?}"
    );
    assert!(noted.borrow().is_empty(), "and no tool is run for it");
}
