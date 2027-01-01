//! Every printer there is, on the page that lists them: PAG-26 and PAG-27.

use bamboozle_cli::Known;
use bamboozle_run::{Mark, Printer};
use bamboozle_tui::Page;

use super::known::{ended, TO_PRINTERS};
use super::{names, FIRST, SECOND};

const OWN: &str = "Pages Suite Owned";
const OTHER: &str = "Pages Suite Unowned";
const MANY: [&str; 4] = [OWN, OTHER, "Pages Suite Fourth", "Pages Suite Fifth"];
const COUNTED: &str = "4 printers";
const SIZES: [&str; 2] = ["0.15", "0.85"];
const DOWN: &str = " down";

pub(super) fn printer(name: &str) -> Printer {
    Printer {
        name: name.to_string(),
        nozzles: SIZES.map(String::from).to_vec(),
    }
}

/// What is known when these are chosen, of two printers of which the first
/// is set up.
pub(super) fn choosing(chosen: &[&str]) -> Known {
    Known {
        studio: Some(false),
        printers: chosen.iter().map(|name| printer(name)).collect(),
        every: [OWN, OTHER].map(printer).to_vec(),
        set_up: vec![OWN.to_string()],
        ..Known::default()
    }
}

pub(super) fn marks(page: &Page) -> Vec<Option<Mark>> {
    page.items.iter().map(|item| item.mark).collect()
}

// contract: PAG-26
#[test]
fn every_printer_is_among_the_printers_listed() {
    let known = || choosing(&[OWN]);
    let first = ended(&known, TO_PRINTERS);
    let second = ended(&known, &[TO_PRINTERS, DOWN].concat());

    assert_eq!(names(&first), [OWN, OTHER].join(" "));
    assert_eq!(marks(&first), [Mark::Ticked, Mark::Unticked].map(Some));
    let notes = [FIRST, SECOND].map(|row| first.items[row].note.is_empty());
    assert_eq!(notes, [false, true], "{first:?}");
    let sized = |page: &Page| {
        page.details
            .iter()
            .any(|(_, what)| what.contains(SIZES[FIRST]))
    };
    assert!(sized(&first) && sized(&second));
    assert!(second.details.len() > first.details.len(), "{second:?}");
}

// contract: PAG-27
#[test]
fn the_first_row_counts_many_printers_listed() {
    let [few, many] = [&MANY[..SECOND], &MANY[..]].map(|chosen| {
        let known = || choosing(chosen);
        ended(&known, "").context
    });

    assert!(few.ends_with(OWN), "{few}");
    assert!(many.ends_with(COUNTED) && !many.contains(OWN), "{many}");
}
