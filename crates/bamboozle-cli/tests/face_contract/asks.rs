//! What each face asks of a person, and the manner it is shown in.

use std::cell::RefCell;
use std::collections::VecDeque;

use bamboozle_cli::{Guided, Plain};
use bamboozle_run::{Face, Maker, State};
use bamboozle_tui::{Manner, View};

use crate::{asking, outcome, sentences, FIRST, GO_AHEAD, HOST, LEAVE, SECOND, WHY};

/// How many states the face is asked to show.
const SHOWN: usize = 2;
/// The keys of a person who asks for every record, presses a key that
/// means nothing, puts the records away, and leaves.
const RECORDS_AND_BACK: &str = "d tab d q";

/// What the records say was not touched.
const SPARED: &str = "every other preset";

// contract: FACE-8, FACE-9, FACE-26
#[test]
fn each_face_asks_to_close_studio_and_to_try_again() {
    let (lines, views) = (RefCell::new(Vec::new()), RefCell::new(Vec::new()));
    let say = |line: &str| lines.borrow_mut().push(line.to_string());
    let show = |view: &View| views.borrow_mut().push(view.clone());
    let keys = RefCell::new(VecDeque::from([GO_AHEAD, GO_AHEAD]));
    let key = || keys.borrow_mut().pop_front().unwrap_or(LEAVE).to_string();
    let flags = asking(&[], true);
    let (plain, guided) = (Plain::new(flags, &say), Guided::new(&show, &key));

    let plainly = (plain.close_studio(), plain.retry(WHY));
    let guidedly = (guided.close_studio(), guided.retry(WHY));
    let left = (guided.close_studio(), guided.retry(WHY));

    let states: Vec<State> = views.borrow().iter().map(|view| view.state).collect();
    let (waits, fails, no) = (State::WaitingForStudio, State::Failed, (false, false));
    let shown: Vec<String> = views.borrow().iter().flat_map(sentences).collect();
    assert_eq!((plainly, guidedly, left), (no, (true, true), no));
    assert_eq!(states, [waits, State::Applying, fails, waits, fails]);
    assert!(lines.borrow().iter().any(|line| line.contains(WHY)));
    assert!(shown.iter().any(|said| said == WHY));
}

// contract: FACE-12
#[test]
fn the_guided_face_shows_every_state_in_its_manner() {
    let views = RefCell::new(Vec::new());
    let show = |view: &View| views.borrow_mut().push(view.clone());
    let key = || LEAVE.to_string();
    let manner = Manner {
        dry_run: true,
        ..Manner::default()
    };
    let face = Guided::new(&show, &key).shown_as(manner);

    let left = (face.close_studio(), face.retry(WHY));

    let views = views.borrow();
    assert_eq!(left, (false, false));
    assert_eq!(views.len(), SHOWN);
    assert!(views.iter().all(|view| view.manner == manner));
}

// contract: FACE-13
#[test]
fn the_guided_result_shows_every_record_when_asked_and_the_summary_again() {
    let views = RefCell::new(Vec::new());
    let show = |view: &View| views.borrow_mut().push(view.clone());
    let keys = RefCell::new(RECORDS_AND_BACK.split_whitespace().collect::<VecDeque<_>>());
    let key = || keys.borrow_mut().pop_front().unwrap_or(LEAVE).to_string();

    Guided::new(&show, &key).result(&outcome());

    let views = views.borrow();
    let spared = |view: &View| sentences(view).iter().any(|said| said.contains(SPARED));
    let asked: Vec<bool> = views.iter().map(spared).collect();
    assert_eq!(asked, [false, true, false]);
}

// contract: FACE-20
#[test]
fn plain_lines_ask_nothing_and_answer_with_every_vendor() {
    let said = RefCell::new(Vec::new());
    let say = |line: &str| said.borrow_mut().push(line.to_string());
    let makers = [WHY, HOST].map(|name| Maker {
        name: name.to_string(),
        brought: None,
    });

    let answered = Plain::new(asking(&[], true), &say).ask(&makers);

    assert_eq!(answered, Some(vec![FIRST, SECOND]));
    assert!(said.borrow().is_empty(), "nothing is asked");
}
