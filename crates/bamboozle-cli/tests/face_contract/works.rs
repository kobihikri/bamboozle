//! What the guided face shows of the work itself: clauses FACE-16 to
//! FACE-18.

use std::cell::RefCell;
use std::path::Path;

use bamboozle_cli::Guided;
use bamboozle_run::{Chosen, Face, Record, State};
use bamboozle_tui::View;

use crate::{finished, offers, outcome, plan, FIRST, FOLDER, GO_AHEAD, LEAVE, WHY};

/// The key that stops the work.
pub(crate) const STOP: &str = "esc";
/// The arrow that goes back where nothing is being written.
const LEFT: &str = "left";
/// The port that works, what it does to write a change and to check all.
const WORK: &str = "writer apply verify";
/// How many calls the work and what came before it make.
const EVERY_CALL: usize = 3;

// contract: FACE-16
#[test]
fn a_missing_package_is_shown_with_its_reason_while_choosing() {
    let views = RefCell::new(Vec::new());
    let show = |view: &View| views.borrow_mut().push(view.clone());
    let key = || LEAVE.to_string();
    let face = Guided::new(&show, &key);
    let missing = Record {
        answered: false,
        reason: Some(WHY.to_string()),
        ..finished()
    };

    face.show(&finished());
    face.show(&missing);
    let left = face.choose(&offers(), &[]);

    let views = views.borrow();
    let shown = views.last().map(|view| view.failed.clone());
    assert_eq!(left, Chosen::Left);
    assert_eq!(shown, Some(vec![(String::new(), WHY.to_string())]));
}

// contract: FACE-16
#[test]
fn a_missing_package_of_an_earlier_look_is_not_shown_again() {
    let views = RefCell::new(Vec::new());
    let show = |view: &View| views.borrow_mut().push(view.clone());
    let keys = RefCell::new(vec![LEAVE, GO_AHEAD]);
    let key = || keys.borrow_mut().pop().unwrap_or(LEAVE).to_string();
    let face = Guided::new(&show, &key);

    let again = face.retry(WHY);
    let left = face.choose(&offers(), &[]);

    let views = views.borrow();
    assert_eq!((again, left), (true, Chosen::Left));
    assert!(views.last().is_some_and(|view| view.failed.is_empty()));
}

/// The finished calls of the work: a change written, then the check.
fn worked() -> Vec<Record> {
    let mut words = WORK.split_whitespace();
    let port = words.next().unwrap_or_default();
    let call = |operation| Record {
        port,
        operation,
        ..finished()
    };
    words.map(call).collect()
}

// contract: FACE-17
#[test]
fn the_work_is_shown_from_approval_with_its_changes_alone() {
    let views = RefCell::new(Vec::new());
    let show = |view: &View| views.borrow_mut().push(view.clone());
    let keys = RefCell::new(vec![LEAVE, GO_AHEAD, GO_AHEAD]);
    let key = || keys.borrow_mut().pop().unwrap_or(LEAVE).to_string();
    let face = Guided::new(&show, &key);
    let at = |back: usize| views.borrow().iter().nth_back(back).cloned();

    face.show(&finished());
    face.review(&plan(), Path::new(FOLDER));
    let approved = at(FIRST);
    face.close_studio();
    worked().iter().for_each(|record| face.show(record));
    let written = at(FIRST);
    face.result(&outcome());

    let told =
        |view: Option<View>| view.map(|view| (view.state, view.work.len(), view.calls.len()));
    let changes = plan().changes.len();
    assert_eq!(told(approved), Some((State::Applying, changes, FIRST)));
    assert_eq!(told(written), Some((State::Applying, changes, FIRST)));
    assert_eq!(at(FIRST).map(|view| view.calls.len()), Some(EVERY_CALL));
}

// contract: FACE-18
#[test]
fn esc_while_applying_stops_the_work_and_no_other_key_does() {
    let waiting = RefCell::new(Vec::new());
    let now = || waiting.borrow_mut().pop().map(str::to_string);
    let (show, key) = (|_: &View| {}, || LEAVE.to_string());
    let face = Guided::new(&show, &key).hearing(&now);
    let stops = |keys: &[&'static str]| {
        waiting.replace(keys.to_vec());
        face.stopped()
    };

    assert!(!stops(&[]), "no key is waiting");
    assert!(!stops(&[LEFT, GO_AHEAD]), "keys that mean nothing here");
    assert!(stops(&[STOP, LEFT]), "esc, after a key that means nothing");
    assert!(!Guided::new(&show, &key).stopped(), "none is ever heard");
    let kept = Guided::new(&show, &key).hearing(&now);
    waiting.replace(vec![GO_AHEAD]);
    assert!(!kept.stopped() && kept.retry(WHY), "a key kept for later");
}
