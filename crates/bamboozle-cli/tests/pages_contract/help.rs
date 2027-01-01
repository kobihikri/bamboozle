//! The keys of the page a person is on: PAG-12.

use std::cell::RefCell;
use std::path::Path;

use bamboozle_cli::Guided;
use bamboozle_run::{Chosen, Face, Offer, Plan, Verdict};
use bamboozle_tui::{Page, View};

use crate::{makers, pressing, FIRST, SECOND, THIRD};

const HELP: &str = "?";
/// What a page's last row says that key does.
const NAMED: &str = " help";
/// Ask for the keys, then press one that means something else on a page.
const ASK_AND_RETURN: &str = "? enter";
/// Find what holds a question mark; then end what is open and leave, as
/// often as it takes.
const FIND: &str = "/ ?";
const END_AND_LEAVE: &str = "enter q";
const MATERIAL: &str = "Help Suite What?";

fn offers() -> Vec<Offer> {
    let offer = Offer {
        material: MATERIAL.to_string(),
        adapted: Vec::new(),
        nozzles: vec![NAMED.to_string()],
        printer: String::new(),
        family: String::new(),
    };
    vec![offer]
}

/// What a face is asked that shows one page.
type Asked = fn(&Guided) -> bool;

/// Every page on which a person is waited for.
const PAGES: [Asked; 5] = [
    |face| face.ask(&makers()).is_some(),
    |face| face.choose(&offers(), &[]) == Chosen::Left,
    |face| face.review(&Plan::default(), Path::new(MATERIAL)) == Verdict::Quit,
    |face| face.close_studio(),
    |face| face.retry(MATERIAL),
];

/// The page, the one shown when its keys are asked for, and the next.
fn helped(asked: &Asked) -> Vec<Page> {
    let (_, pages) = pressing(ASK_AND_RETURN, |face| asked(&face));
    pages
}

// contract: PAG-12
#[test]
fn help_names_every_key() {
    for pages in PAGES.iter().map(helped) {
        let [page, help, after] = [FIRST, SECOND, THIRD].map(|at| &pages[at]);
        let listed = |key: &String| {
            help.items
                .iter()
                .any(|item| key == &[item.name.as_str(), item.note.as_str()].join(" "))
        };

        assert!(
            page.keys.iter().any(|key| key == &[HELP, NAMED].concat()),
            "{page:?}"
        );
        assert!(page.keys.iter().all(listed), "{help:?}");
        assert_ne!(page, help);
        assert_eq!(page, after, "any key returns to the page");
    }
}

// contract: PAG-12
#[test]
fn a_question_mark_typed_in_a_find_is_a_letter() {
    let views = RefCell::new(Vec::new());
    let show = |view: &View| views.borrow_mut().push(view.page.status.clone());
    let ends = END_AND_LEAVE.split_whitespace().cycle();
    let keys = RefCell::new(FIND.split_whitespace().chain(ends));
    let key = || keys.borrow_mut().next().unwrap_or_default().to_string();
    let left = Guided::new(&show, &key).choose(&offers(), &[]);

    assert_eq!(left, Chosen::Left);
    assert!(views.borrow().iter().any(|said| said.ends_with(HELP)));
}
