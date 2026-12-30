//! Which offers each face lets a person choose among: clauses FACE-10 and
//! FACE-11.

use std::cell::RefCell;
use std::collections::VecDeque;

use bamboozle_cli::{Flags, Guided, Plain};
use bamboozle_run::Face;
use bamboozle_tui::View;

use crate::{asking, offers, ticked, FIRST, LEAVE, SECOND};

/// Another family, or another printer, than the suite's offers name.
const ELSEWHERE: &str = "Another face suite shelf";
/// A key that means nothing here, then the keys of a person who goes down
/// to the second family and ticks there; and how often that is drawn.
const KEYS: &str = "tab down space enter";
const DRAWN: usize = 3;

// contract: FACE-10
#[test]
fn the_cursor_crosses_families_and_a_key_that_means_nothing_is_passed_over() {
    let views = RefCell::new(Vec::new());
    let show = |view: &View| views.borrow_mut().push(view.clone());
    let keys = RefCell::new(KEYS.split_whitespace().collect::<VecDeque<_>>());
    let key = || keys.borrow_mut().pop_front().unwrap_or(LEAVE).to_string();
    let mut shelves = offers();
    shelves[SECOND].family = ELSEWHERE.to_string();

    let chosen = Guided::new(&show, &key).choose(&shelves, &[]);

    let views = views.borrow();
    assert_eq!(chosen, Some(vec![ticked(SECOND)]));
    assert_eq!(views.last().map(|view| view.cursor), Some((SECOND, FIRST)));
    assert_eq!(views.len(), DRAWN, "drawn at the start and for each move");
}

// contract: FACE-11
#[test]
fn plain_lines_tick_only_on_the_printer_the_flags_name() {
    let say = |_: &str| {};
    let mut shelves = offers();
    shelves[SECOND].printer = ELSEWHERE.to_string();
    let materials: Vec<String> = shelves.iter().map(|shown| shown.material.clone()).collect();
    let wanted: Vec<&str> = materials.iter().map(String::as_str).collect();
    let on = |printer: &str| Flags {
        printer: Some(printer.to_string()),
        ..asking(&wanted, true)
    };

    let there = Plain::new(on(ELSEWHERE), &say).choose(&shelves, &[]);
    let nowhere = Plain::new(on(LEAVE), &say).choose(&shelves, &[]);

    assert_eq!(there, Some(vec![ticked(SECOND)]));
    assert_eq!(nowhere, Some(Vec::new()));
}
