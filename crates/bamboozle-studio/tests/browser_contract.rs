//! A page opened for the person: with the program of their system, or with
//! the one they named. Every program here is a stand-in; none is started.

use bamboozle_studio::{Browser, LINUX, MACOS, WINDOWS};
use std::cell::RefCell;
use std::io;
use std::rc::Rc;

const PAGE: &str = "https://vendor.example/download";
/// The systems, and what opens a page on each, in the same order.
const SYSTEMS: [&str; 3] = [MACOS, WINDOWS, LINUX];
const OPENERS: &str = "/open explorer xdg-open";
/// A program the person named, which is nowhere on this machine.
const OWN: &str = "bamboozle-no-such-browser";
const BETWEEN: char = ' ';

/// What a stand-in was run with: each time the program and its arguments.
type Ran = Rc<RefCell<Vec<String>>>;

fn browser(system: &str, named: Option<&str>) -> (Browser, Ran) {
    let ran = Ran::default();
    let notes = Rc::clone(&ran);
    let run = move |program: &str, arguments: &[&str]| {
        let line = [&[program], arguments].concat();
        notes.borrow_mut().push(line.join(&BETWEEN.to_string()));
        Ok(true)
    };
    let named = named.map(str::to_string);
    (Browser::through(Box::new(run), (system, named)), ran)
}

// contract: BRW-1
#[test]
fn a_page_opens_with_what_each_system_opens_pages_with() {
    for (system, opener) in SYSTEMS.iter().zip(OPENERS.split_whitespace()) {
        let (browser, ran) = browser(system, None);

        assert!(browser.open(PAGE), "opened on {system}");
        let ran = ran.borrow().join(PAGE);
        let whole = format!("{opener}{BETWEEN}{PAGE}");
        assert!(ran.ends_with(&whole), "on {system}: {ran}");
    }
}

// contract: BRW-2
#[test]
fn a_page_opens_with_the_program_the_person_named() {
    let (own, ran) = browser(MACOS, Some(OWN));
    let (unset, system) = browser(LINUX, Some(Default::default()));

    assert!(own.open(PAGE) && unset.open(PAGE), "both are opened");
    assert_eq!(*ran.borrow(), [format!("{OWN}{BETWEEN}{PAGE}")]);
    let ran = system.borrow().concat();
    assert!(!ran.starts_with(BETWEEN), "nothing names no program: {ran}");
}

// contract: BRW-3
#[test]
fn a_page_opens_or_is_answered_as_not_opened() {
    let refuse = |_: &str, _: &[&str]| Err(io::Error::other(OWN));
    let refused = Browser::through(Box::new(refuse), (MACOS, None));
    let missing = Browser::on(MACOS, Some(OWN.to_string()));

    assert!(!refused.open(PAGE), "the system would not");
    assert!(!missing.open(PAGE), "no such program is here");
}
