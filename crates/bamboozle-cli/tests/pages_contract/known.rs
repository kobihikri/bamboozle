//! Printers, History and the first row of every page: PAG-1 and PAG-7.

use bamboozle_cli::{Guided, Known};
use bamboozle_run::{Face, PastRun, Printer};
use bamboozle_tui::Page;

use crate::{makers, names, pressing, FIRST, SECOND, THIRD};

/// What the names of the keys that open and that move begin with.
const ENTER: &str = "enter ";
const MOVE: &str = "arrows ";
const PRINTER: &str = "Pages Suite Printer";
const NOZZLES: [&str; 2] = ["0.35", "0.65"];
const ADDED: &str = "Pages Suite Satin";
const REMOVED: &str = "Pages Suite Gloss";
const WHY: &str = "the pages suite writer was refused";
/// The keys that open Printers, and those that open History and go to its
/// second run.
pub(super) const TO_PRINTERS: &str = "down enter";
const TO_HISTORY: &str = "down down enter down";
/// What a page says of a Studio that is not there.
const FOUND: &str = "not found";
/// What it says is missing when Studio is there and holds none.
const PRINTERS: &str = "No printer";
/// This moment; a run three hours before it; one two days before it.
const NOW: u64 = 1_798_000_000;
const HOURS_AGO: u64 = 1_797_989_200;
const DAYS_AGO: u64 = 1_797_827_200;
const AGES: [&str; 2] = ["3 hours ago", "2 days ago"];

fn runs() -> Vec<PastRun> {
    let newer = PastRun {
        begun: HOURS_AGO,
        removed: vec![REMOVED.to_string()],
        ..PastRun::default()
    };
    let older = PastRun {
        begun: DAYS_AGO,
        added: vec![ADDED.to_string()],
        failed: vec![WHY.to_string()],
        ..PastRun::default()
    };
    vec![newer, older]
}

fn known() -> Known {
    let printer = Printer {
        name: PRINTER.to_string(),
        nozzles: NOZZLES.map(String::from).to_vec(),
    };
    Known {
        studio: Some(false),
        printers: vec![printer.clone()],
        every: vec![printer],
        installed: vec![ADDED.to_string()],
        runs: runs(),
        now: NOW,
        ..Known::default()
    }
}

/// The last page shown when this is known and these keys are pressed.
pub(super) fn ended(known: &dyn Fn() -> Known, keys: &str) -> Page {
    let asked = |face: Guided| face.knowing(known).ask(&makers());
    let (_, mut pages) = pressing(keys, asked);
    pages.pop().unwrap_or_default()
}

fn told(page: &Page, wanted: &[&str]) -> bool {
    let said = |one: &&str| page.details.iter().any(|(_, what)| what.contains(*one));
    wanted.iter().all(said)
}

// contract: PAG-7
#[test]
fn printers_and_history_are_places() {
    let printers = ended(&known, TO_PRINTERS);
    let history = ended(&known, TO_HISTORY);

    assert_eq!(names(&printers), PRINTER);
    assert!(told(&printers, &NOZZLES), "{printers:?}");
    assert_eq!(names(&history), AGES.join(" "));
    let notes = [FIRST, SECOND].map(|row| history.items[row].note.clone());
    assert_ne!(notes[FIRST], notes[SECOND]);
    assert!(told(&history, &[ADDED, WHY]), "{history:?}");
}

// contract: PAG-7
#[test]
fn an_empty_place_says_what_would_fill_it() {
    let closed = || Known {
        studio: Some(false),
        ..Known::default()
    };
    let none = [TO_PRINTERS, TO_HISTORY].map(|keys| ended(&closed, keys));
    let unfound = ended(&Known::default, TO_PRINTERS);

    assert!(none.iter().all(|page| page.items.is_empty()));
    let said = none.map(|page| page.empty);
    let said = [&said[FIRST], &said[SECOND], &unfound.empty];
    assert!(said.iter().all(|sentence| !sentence.is_empty()));
    let names = |place: usize, word: &str| said[place].contains(word);
    assert!(names(FIRST, PRINTERS) && !names(SECOND, PRINTERS));
    assert!(names(THIRD, FOUND) && !names(FIRST, FOUND));
}

// contract: PAG-5
#[test]
fn a_page_names_only_the_keys_that_do_something_on_it() {
    let opens = |page: &Page| page.keys.iter().any(|key| key.starts_with(ENTER));
    let moves = |page: &Page| page.keys.iter().any(|key| key.starts_with(MOVE));

    let [home, printers] = ["", TO_PRINTERS].map(|keys| ended(&known, keys));
    let empty = ended(&Known::default, TO_HISTORY);

    assert_eq!([&home, &printers, &empty].map(opens), [true, false, false]);
    assert_eq!([&home, &printers, &empty].map(moves), [true, true, false]);
}

// contract: PAG-1
#[test]
fn the_first_row_says_what_is_known_of_studio_and_the_printer() {
    let open = || Known {
        studio: Some(true),
        ..known()
    };

    let [shut, open, unfound] = [&known as &dyn Fn() -> Known, &open, &Known::default]
        .map(|known| ended(known, "").context);

    assert!([&shut, &open].iter().all(|row| row.ends_with(PRINTER)));
    assert!(shut != open && open != unfound && !unfound.is_empty());
}
