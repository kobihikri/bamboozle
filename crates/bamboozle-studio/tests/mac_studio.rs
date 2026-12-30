//! Bambu Studio on macOS, driven through the system's own tools: whether it
//! runs is read from the process list, a quit is waited on until the process
//! is gone, and it is reopened by its bundle.

use bamboozle_studio::{MacStudio, StudioProcess};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::io;
use std::path::Path;
use std::rc::Rc;

const LISTING: &str = "pgrep";

/// A Studio whose tools are stand-ins: the process list answers from a
/// queue and then with one last answer for ever; every tool run is noted.
fn studio(listed: &[bool], after: bool) -> (MacStudio, Rc<RefCell<Vec<String>>>) {
    let noted = Rc::new(RefCell::new(Vec::new()));
    let (notes, queue) = (
        Rc::clone(&noted),
        RefCell::new(VecDeque::from(listed.to_vec())),
    );
    let run = move |program: &str, _: &[&str]| {
        let tool = Path::new(program).file_name().unwrap_or_default();
        let tool = tool.to_string_lossy().into_owned();
        let listing = tool == LISTING;
        notes.borrow_mut().push(tool);
        let answer = listing.then(|| queue.borrow_mut().pop_front()).flatten();
        Ok(answer.unwrap_or(after || !listing))
    };
    (MacStudio::through(Box::new(run)), noted)
}

fn tools(named: &[&str]) -> Vec<String> {
    named.iter().map(|tool| (*tool).to_string()).collect()
}

// contract: LOC-10
#[test]
fn mac_studio_reads_running_from_the_process_list() {
    let (listed, _) = studio(&[true], false);
    let unlisted = MacStudio::through(Box::new(|_, _| Err(io::Error::other(LISTING))));

    let answers = [listed.running(), listed.running(), unlisted.running()];

    assert_eq!(
        answers,
        [true, false, false],
        "listed, gone, and no list to read"
    );
}

// contract: LOC-13
#[test]
fn mac_studio_quit_waits_until_gone() {
    let (leaving, noted) = studio(&[true, true], false);
    let (staying, _) = studio(&[], true);

    let left = leaving.quit().and_then(|()| leaving.reopen());

    let expected = tools(&["osascript", LISTING, LISTING, LISTING, "open"]);
    assert!(
        left.is_ok(),
        "a Studio that leaves is quit and reopened: {left:?}"
    );
    assert_eq!(
        *noted.borrow(),
        expected,
        "asked once, watched until gone, opened"
    );
    assert!(
        staying.quit().is_err(),
        "a Studio that never leaves is not quit"
    );
}
