//! The review, the wait for Studio, the work and its result: PAG-10.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use bamboozle_cli::Guided;
use bamboozle_run::{Change, Face, Fate, Outcome, Plan, Record, Refusal, State};
use bamboozle_tui::{Page, View};

use crate::{makers, names, pressing, FETCHED, FIRST, LEAVE, SECOND};

const GOING: &str = "Work Suite Going @Work Suite Printer 0.15 nozzle";
const STAYING: &str = "Work Suite Staying @Work Suite Printer 0.15 nozzle";
const BOTH: &str = "Work Suite Going Work Suite Staying";
const FOLDER: &str = "work-suite-folder";
const AUDIT: &str = "work-suite-audit.jsonl";
const WHY: &str = "the work suite writer was refused";
/// The port and the operation of the one call the run makes.
const WROTE: (&str, &str) = ("writer of the work suite", "write");
/// The keys that open the first manufacturer, approve, go on once Studio is
/// closed, move down the result, open its records and leave.
const KEYS: &str = "enter enter enter enter enter down d q";
/// The keys that approve the plan and try again.
const TRY_AGAIN: &str = "enter r";
/// The operation that writes a change, and its port.
const WRITING: &str = "apply writer";
/// The places from Home to the page the work was begun from.
const DEEP: usize = 4;

pub(super) fn outcome() -> Outcome {
    let refusal = Refusal {
        reason: WHY.to_string(),
        way_on: None,
    };
    Outcome {
        ended: State::PartlyDone,
        visited: Vec::new(),
        held: Vec::new(),
        failed: vec![(STAYING.to_string(), refusal.clone())],
        plan: plan(),
        fates: vec![Fate::Done, Fate::Failed(refusal)],
        audit: Some(PathBuf::from(AUDIT)),
    }
}

fn plan() -> Plan {
    let changes = [GOING, STAYING].map(|name| Change::Remove(name.to_string()));
    Plan {
        changes: changes.to_vec(),
    }
}

/// Every view from the approval asked for to the result left.
fn worked() -> Vec<View> {
    let views = RefCell::new(Vec::new());
    let show = |view: &View| views.borrow_mut().push(view.clone());
    let keys = RefCell::new(KEYS.split_whitespace());
    let key = || keys.borrow_mut().next().unwrap_or(LEAVE).to_string();
    let face = Guided::new(&show, &key);
    let (port, operation) = WROTE;
    let wrote = Record {
        port,
        operation,
        answered: true,
        ..Record::default()
    };
    face.ask(&makers());
    views.borrow_mut().clear();
    face.review(&plan(), Path::new(FOLDER));
    face.close_studio();
    face.show(&wrote);
    face.result(&outcome());
    views.take()
}

fn told(page: &Page, wanted: &str) -> bool {
    page.details.iter().any(|(_, what)| what.contains(wanted))
}

// contract: PAG-10
#[test]
fn the_review_and_the_work_are_pages() {
    let views = worked();

    let pages: Vec<Page> = views.iter().filter_map(|view| view.page.clone()).collect();
    assert_eq!(pages.len(), views.len(), "every view is a page");
    let begun = |page: &Page| page.path.get(DEEP - SECOND).map(String::as_str) == Some(FETCHED);
    assert!(pages
        .iter()
        .all(|page| begun(page) && page.path.len() > DEEP));
    let review = &pages[FIRST];
    assert_eq!(names(review), BOTH);
    assert!(told(review, FOLDER), "{review:?}");
}

// contract: PAG-10
#[test]
fn a_result_tells_each_change_and_opens_its_records() {
    let pages: Vec<Page> = worked().into_iter().filter_map(|view| view.page).collect();

    let moved = pages.iter().rfind(|page| names(page) == BOTH);
    let moved = moved.cloned().unwrap_or_default();
    assert_eq!(moved.cursor, SECOND);
    assert!(told(&moved, WHY) && told(&moved, AUDIT), "{moved:?}");
    let records = pages.last().map(|page| page.items.len());
    assert_eq!(records, Some(SECOND), "the one call the run made");
}

// contract: FACE-17
#[test]
fn trying_again_what_failed_shows_the_work_again() {
    let (operation, port) = WRITING.split_once(' ').unwrap_or_default();
    let refused = Record {
        port,
        operation,
        ..Record::default()
    };
    let (again, pages) = pressing(TRY_AGAIN, |face| {
        face.review(&plan(), Path::new(FOLDER));
        face.show(&refused);
        face.show(&refused);
        face.retry(WHY)
    });

    let paths: Vec<&[String]> = pages.iter().map(|page| page.path.as_slice()).collect();
    let working = paths.get(SECOND).copied();
    assert!(again);
    assert_eq!(paths.last().copied(), working, "the page of the work");
    assert_ne!(paths.iter().rev().nth(SECOND).copied(), working);
}
