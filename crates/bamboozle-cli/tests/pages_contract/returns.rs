//! Going on from how a run ended: PAG-11.

use std::cell::RefCell;

use bamboozle_cli::{Guided, Known};
use bamboozle_run::{Face, Outcome, Plan, Record, State};
use bamboozle_tui::View;

use crate::work::outcome;
use crate::{makers, places, pressing, IN_FILAMENTS, IN_IMPORT, LEAVE, ON_INSTALLED, SECOND};

const ADDED: &str = "Returns Suite Satin";
const WHY: &str = "the returns suite site was refused";
/// The keys that open the first manufacturer.
const BEGIN: &str = "enter enter enter";
/// Esc on the result, then up to Filaments and onto Installed.
const BACK_AND_UP: &str = "esc esc down";
/// The key that goes back, and the one that leaves.
const ENDS: &str = "esc q";
/// The pages up to the result: the three walked through, and the result.
const SHOWN: usize = 4;

/// How a run ended that changed nothing.
fn unchanged(ended: State) -> Outcome {
    Outcome {
        ended,
        plan: Plan::default(),
        failed: Vec::new(),
        fates: Vec::new(),
        ..outcome()
    }
}

// contract: PAG-11
#[test]
fn a_finished_run_returns() {
    let installed = RefCell::new(Vec::new());
    let known = || Known {
        installed: installed.borrow().clone(),
        ..Known::default()
    };
    let walked = |face: Guided| {
        let face = face.knowing(&known);
        face.ask(&makers());
        installed.borrow_mut().push(ADDED.to_string());
        face.result(&outcome());
        let returned = face.went_back();
        face.ask(&makers());
        returned
    };
    let (returned, pages) = pressing(&[BEGIN, BACK_AND_UP].join(" "), walked);

    let after = places(&pages[SHOWN..]);
    assert!(returned);
    assert_eq!(after, [IN_IMPORT, IN_FILAMENTS, ON_INSTALLED]);
    let counted = pages.last().map(|page| page.items[SECOND].note.clone());
    assert_eq!(counted, Some(installed.borrow().len().to_string()));
}

// contract: PAG-11
#[test]
fn one_key_goes_back_from_a_run_that_failed_or_leaves_it() {
    let failed = |face: Guided| {
        face.ask(&makers());
        let again = face.retry(WHY);
        face.result(&unchanged(State::Failed));
        (again, face.went_back())
    };
    let ended = ENDS
        .split(' ')
        .map(|key| pressing(&[BEGIN, key].join(" "), failed).0);
    let ended: Vec<(bool, bool)> = ended.collect();

    assert_eq!(ended, [(false, true), (false, false)]);
}

// contract: PAG-11
#[test]
fn leaving_before_anything_was_changed_shows_no_result() {
    let left = |face: Guided| {
        face.ask(&makers());
        face.result(&unchanged(State::Left));
        face.went_back()
    };
    let (returned, pages) = pressing(LEAVE, left);

    assert!(!returned);
    assert_eq!(pages.len(), SECOND, "Home alone");
}

// contract: PAG-1
#[test]
fn what_the_run_finds_before_it_looks_keeps_the_page() {
    let views = RefCell::new(Vec::new());
    let show = |view: &View| views.borrow_mut().push(!view.page.path.is_empty());
    let keys = RefCell::new(BEGIN.split_whitespace());
    let key = || keys.borrow_mut().next().unwrap_or(LEAVE).to_string();
    let face = Guided::new(&show, &key);

    face.ask(&makers());
    face.show(&Record::default());
    face.announce(&[], WHY);

    assert!(views.borrow().iter().all(|page| *page));
}
