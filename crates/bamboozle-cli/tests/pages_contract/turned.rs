//! Choosing a printer with Space: PAG-28.

use std::cell::RefCell;

use bamboozle_cli::Guided;
use bamboozle_run::{Face, Mark};
use bamboozle_tui::Page;

use super::every::{choosing, marks};
use super::{makers, pressing, FIRST, SECOND};

/// The keys that press Space on Home, and then on the second printer.
const ON_BOTH: &str = "space down enter down space";
const SPACE: &str = "space ";
const WHY: &str = "the pages suite file was not written";

/// Presses these keys while a turn is kept, or refused with a reason, and
/// answers the printers turned and the pages shown.
fn turning(refused: Option<&str>) -> (Vec<String>, Vec<Page>) {
    let turned = RefCell::new(Vec::new());
    let known = || {
        let kept = turned.borrow();
        let kept = kept.iter().filter(|_| refused.is_none());
        choosing(&kept.map(String::as_str).collect::<Vec<&str>>())
    };
    let turn = |name: &str| {
        turned.borrow_mut().push(name.to_string());
        refused.map(str::to_string)
    };
    let ask = |face: Guided| face.knowing(&known).turning(&turn).ask(&makers());
    let (_, pages) = pressing(ON_BOTH, ask);
    (turned.take(), pages)
}

// contract: PAG-28
#[test]
fn space_on_a_printer_chooses_it() {
    let (turned, pages) = turning(None);

    let ended = pages.last().cloned().unwrap_or_default();
    assert_eq!(turned, [ended.items[SECOND].name.clone()]);
    assert_eq!(marks(&ended), [Mark::Unticked, Mark::Ticked].map(Some));
    assert_eq!(ended.cursor, SECOND);
    let named = |page: &Page| page.keys.iter().any(|key| key.starts_with(SPACE));
    assert_eq!([&pages[FIRST], &ended].map(named), [false, true]);
}

// contract: PAG-28
#[test]
fn space_on_a_printer_not_kept_says_why() {
    let (_, pages) = turning(Some(WHY));

    let ended = pages.last().cloned().unwrap_or_default();
    assert_eq!(marks(&ended), [Mark::Unticked, Mark::Unticked].map(Some));
    assert_eq!(ended.status, WHY);
}
