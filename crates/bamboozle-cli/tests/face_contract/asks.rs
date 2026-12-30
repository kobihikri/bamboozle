//! What each face asks of a person: clauses FACE-8 and FACE-9.

use std::cell::RefCell;
use std::collections::VecDeque;

use bamboozle_cli::{Guided, Plain};
use bamboozle_run::{Face, State};
use bamboozle_tui::View;

use crate::{sentences, AGAIN, GO_AHEAD, LEAVE, WHY};

// contract: FACE-8, FACE-9
#[test]
fn each_face_asks_to_close_studio_and_to_try_again() {
    let (lines, views) = (RefCell::new(Vec::new()), RefCell::new(Vec::new()));
    let say = |line: &str| lines.borrow_mut().push(line.to_string());
    let show = |view: &View| views.borrow_mut().push(view.clone());
    let keys = RefCell::new(VecDeque::from([GO_AHEAD, AGAIN]));
    let key = || keys.borrow_mut().pop_front().unwrap_or(LEAVE).to_string();
    let (plain, guided) = (Plain::new(Vec::new(), true, &say), Guided::new(&show, &key));

    let plainly = (plain.close_studio(), plain.retry(WHY));
    let guidedly = (guided.close_studio(), guided.retry(WHY));
    let left = (guided.close_studio(), guided.retry(WHY));

    let states: Vec<State> = views.borrow().iter().map(|view| view.state).collect();
    let (asked, no) = ([State::WaitingForStudio, State::Failed], (false, false));
    let why = WHY.to_string();
    assert_eq!((plainly, guidedly, left), (no, (true, true), no));
    assert_eq!(states, [asked, asked].concat());
    assert!(lines.borrow().iter().any(|line| line.contains(WHY)));
    assert!(views
        .borrow()
        .iter()
        .any(|view| sentences(view).contains(&why)));
}
