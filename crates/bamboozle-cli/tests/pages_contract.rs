//! The pages as a person goes through them: `docs/contracts/pages.md`, PAG-5
//! to PAG-12. Each test presses keys and reads the page that follows.

use std::cell::RefCell;

use bamboozle_cli::Guided;
use bamboozle_run::{Brought, Chosen, Face, Maker};
use bamboozle_tui::{Page, View};

#[path = "pages_contract/adapted.rs"]
mod adapted;
#[path = "pages_contract/arrows.rs"]
mod arrows;
#[path = "pages_contract/counted.rs"]
mod counted;
#[path = "pages_contract/dated.rs"]
mod dated;
#[path = "pages_contract/every.rs"]
mod every;
#[path = "pages_contract/filaments.rs"]
mod filaments;
#[path = "pages_contract/gathered.rs"]
mod gathered;
#[path = "pages_contract/help.rs"]
mod help;
#[path = "pages_contract/installed.rs"]
mod installed;
#[path = "pages_contract/kept.rs"]
mod kept;
#[path = "pages_contract/known.rs"]
mod known;
#[path = "pages_contract/printers.rs"]
mod printers;
#[path = "pages_contract/returns.rs"]
mod returns;
#[path = "pages_contract/told.rs"]
mod told;
#[path = "pages_contract/turned.rs"]
mod turned;
#[path = "pages_contract/work.rs"]
mod work;

const FETCHED: &str = "Pages Suite Fetched";
const BROUGHT: &str = "Pages Suite Brought";
const FILE: &str = "pages-suite-package.bbsflmt";
const SITE: &str = "https://pages-suite.example/package";
const FOLDER: &str = "/pages-suite/downloads";
const LEAVE: &str = "q";
/// The names on Home and in Filaments, in their order.
const AREAS: &str = "Filaments Printers History";
const ACTIONS: &str = "Import Installed";
/// The keys that go down to the manufacturers and take the second, and those
/// that go down two levels and up again, then into the second area and back.
const TO_THE_SECOND: &str = "enter enter down enter";
const DOWN_AND_UP: &str = "enter down esc enter enter esc esc down enter esc q";
const THERE_AND_BACK: &str = "enter enter down enter esc";
const TO_INSTALLED: &str = "enter down enter";
/// The keys that move past both ends of Home.
const PAST_THE_ENDS: &str = "up down down down down q";

/// Where a person is: how many places the path names, and the row.
const ON_HOME: (usize, usize) = (1, 0);
const IN_FILAMENTS: (usize, usize) = (2, 0);
const ON_INSTALLED: (usize, usize) = (2, 1);
const ON_PRINTERS: (usize, usize) = (1, 1);
const IN_PRINTERS: (usize, usize) = (2, 0);
const IN_IMPORT: (usize, usize) = (3, 0);
const ON_THE_SECOND: (usize, usize) = (3, 1);
const FIRST: usize = 0;
const SECOND: usize = 1;
const THIRD: usize = 2;

/// A manufacturer the tool fetches from, then one whose file a person brings.
fn makers() -> Vec<Maker> {
    let brought = Brought {
        file: FILE.to_string(),
        page: SITE.to_string(),
        folder: FOLDER.to_string(),
    };
    let both = [(FETCHED, None), (BROUGHT, Some(brought))];
    let maker = |(name, brought): (&str, Option<Brought>)| Maker {
        name: name.to_string(),
        brought,
    };
    both.map(maker).to_vec()
}

/// Has the person press these keys, then leave, and answers what `act` made
/// of it with every page shown.
fn pressing<T>(keys: &str, act: impl FnOnce(Guided) -> T) -> (T, Vec<Page>) {
    let pages = RefCell::new(Vec::new());
    let show = |view: &View| pages.borrow_mut().push(view.page.clone());
    let keys = RefCell::new(keys.split_whitespace());
    let key = || keys.borrow_mut().next().unwrap_or(LEAVE).to_string();
    let made = act(Guided::new(&show, &key));
    (made, pages.take())
}

fn names(page: &Page) -> String {
    let names = page.items.iter().map(|item| item.name.as_str());
    names.collect::<Vec<&str>>().join(" ")
}

/// How deep below Home each page stands, and the row the cursor is on.
fn places(pages: &[Page]) -> Vec<(usize, usize)> {
    let place = |page: &Page| (page.path.len(), page.cursor);
    pages.iter().map(place).collect()
}

// contract: PAG-5
#[test]
fn home_opens_on_the_areas() {
    let (left, pages) = pressing(DOWN_AND_UP, |face| face.ask(&makers()));

    assert_eq!(left, None);
    assert_eq!(pages.first().map(names).as_deref(), Some(AREAS));
    let walked = [
        ON_HOME,
        IN_FILAMENTS,
        ON_INSTALLED,
        ON_HOME,
        IN_FILAMENTS,
        IN_IMPORT,
        IN_FILAMENTS,
        ON_HOME,
        ON_PRINTERS,
        IN_PRINTERS,
        ON_PRINTERS,
    ];
    assert_eq!(places(&pages), walked);
}

// contract: PAG-5
#[test]
fn the_cursor_stops_at_both_ends_and_the_details_follow_it() {
    let (_, pages) = pressing(PAST_THE_ENDS, |face| face.ask(&makers()));

    let rows: Vec<usize> = pages.iter().map(|page| page.cursor).collect();
    assert_eq!(rows, [FIRST, FIRST, SECOND, THIRD, THIRD, THIRD]);
    let titled = |page: &Page| {
        let title = page.details.first().map(|(_, what)| what.clone());
        title == page.items.get(page.cursor).map(|item| item.name.clone())
    };
    assert!(pages.iter().all(titled), "{pages:?}");
}

// contract: PAG-6
#[test]
fn import_lists_the_manufacturers_and_what_a_person_brings() {
    let (taken, pages) = pressing(TO_THE_SECOND, |face| face.ask(&makers()));

    assert_eq!(taken, Some(vec![SECOND]));
    let [actions, import] = [&pages[SECOND], &pages[THIRD]];
    assert_eq!(names(actions), ACTIONS);
    assert_eq!(names(import), [FETCHED, BROUGHT].join(" "));
    assert_ne!(import.items[FIRST].note, import.items[SECOND].note);
    let told = pages.last().map(|page| page.details.clone());
    let told: Vec<String> = told.into_iter().flatten().map(|(_, what)| what).collect();
    assert!([FILE, SITE, FOLDER]
        .iter()
        .all(|one| told.iter().any(|said| said == one)));
}

// contract: PAG-6
#[test]
fn installed_is_asked_of_no_manufacturer() {
    let (taken, _) = pressing(TO_INSTALLED, |face| face.ask(&makers()));

    assert_eq!(taken, Some(Vec::new()));
}

// contract: PAG-5
#[test]
fn going_back_from_the_filaments_opens_where_the_person_was() {
    let there_and_back = |face: Guided| {
        let taken = face.ask(&makers());
        (taken, face.choose(&[], &[]), face.ask(&makers()))
    };

    let (made, pages) = pressing(THERE_AND_BACK, there_and_back);

    assert_eq!(made, (Some(vec![SECOND]), Chosen::Back, None));
    assert_eq!(places(&pages).last(), Some(&ON_THE_SECOND));
}
