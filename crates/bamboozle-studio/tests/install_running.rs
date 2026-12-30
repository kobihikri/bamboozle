//! Nothing is written while Studio runs; when a restart is asked for,
//! Studio is quit before the write and reopened after it.

use bamboozle_preset::Refusal;
use bamboozle_studio::{while_closed, StudioProcess};
use std::cell::RefCell;
use std::io;

const QUIT: &str = "quit";
const WRITE: &str = "write";
const OPEN: &str = "open";

/// A Studio that is running or not, and a record of what was done around it.
struct Probe {
    running: bool,
    done: RefCell<Vec<&'static str>>,
}

impl Probe {
    fn reporting(running: bool) -> Self {
        let done = RefCell::new(Vec::new());
        Self { running, done }
    }

    fn note(&self, act: &'static str) -> io::Result<()> {
        self.done.borrow_mut().push(act);
        Ok(())
    }

    /// What was done when a write was attempted, and how the attempt ended.
    fn attempt(&self, restart: bool) -> (Vec<&'static str>, Result<(), Refusal>) {
        let write = || {
            self.note(WRITE)
                .map_err(|error| Refusal::of(WRITE, &error.to_string()))
        };
        let ended = while_closed(self, restart, write);
        (self.done.borrow().clone(), ended)
    }
}

impl StudioProcess for Probe {
    fn running(&self) -> bool {
        self.running
    }

    fn quit(&self) -> io::Result<()> {
        self.note(QUIT)
    }

    fn reopen(&self) -> io::Result<()> {
        self.note(OPEN)
    }
}

#[test]
fn install_running_is_refused() {
    let (while_running, refused) = Probe::reporting(true).attempt(false);
    let (while_closed, written) = Probe::reporting(false).attempt(false);

    assert!(refused.is_err(), "a running Studio refuses the install");
    assert!(
        while_running.is_empty(),
        "and nothing is done: {while_running:?}"
    );
    assert_eq!(
        (while_closed, written),
        (vec![WRITE], Ok(())),
        "a closed Studio is written to"
    );
}

#[test]
fn install_running_restart_orders_quit_write_open() {
    let (done, ended) = Probe::reporting(true).attempt(true);

    assert_eq!(done, [QUIT, WRITE, OPEN], "quit first, reopened last");
    assert_eq!(ended, Ok(()), "a restart is no refusal");
}
