//! Adding against removing on the guided face: clause FACE-23.

use std::cell::RefCell;

use bamboozle_cli::Guided;
use bamboozle_run::{Chosen, Face, Maker, Mark};
use bamboozle_tui::{Item, View};

use crate::{offers, ticked, ADDED, FIRST, HOST, LEAVE, SECOND};

/// The keys of a person who imports, tries to untick what is installed, and
/// ticks the filament after it.
const ADD: &str = "enter enter enter space down space enter";
/// The keys of a person who removes what the cursor is on with nothing ticked,
/// and of one who ticks the first filament listed.
const REMOVE_HERE: &str = "enter down enter enter";
const REMOVE_ONE: &str = "enter down enter space enter";

/// What the person's keys chose once the first offer is installed, and
/// every view of the list.
fn chose(keys: &str) -> (Chosen, Vec<View>) {
    let views = RefCell::new(Vec::new());
    let show = |view: &View| views.borrow_mut().push(view.clone());
    let keys = RefCell::new(keys.split_whitespace());
    let key = || keys.borrow_mut().next().unwrap_or(LEAVE).to_string();
    let face = Guided::new(&show, &key);
    let name = HOST.to_string();
    let brought = None;
    face.ask(&[Maker { name, brought }]);
    let chosen = face.choose(&offers(), &[ADDED.to_string()]);
    let mut views = views.take();
    views.retain(|view| view.page.items.iter().any(|item| item.mark.is_some()));
    (chosen, views)
}

/// Of each filament listed, whether its row says something of it, and
/// whether it is ticked.
fn listed(view: &View) -> Vec<(bool, bool)> {
    let rows = view.page.items.iter().filter(|item| !item.heading);
    let of = |item: &Item| (!item.note.is_empty(), item.mark == Some(Mark::Ticked));
    rows.map(of).collect()
}

/// Whether the page of a view is of the manufacturer's filaments.
fn of_the_maker(view: &View) -> bool {
    view.page.path.last().is_some_and(|place| place == HOST)
}

// contract: FACE-23
#[test]
fn adding_never_removes_what_is_installed() {
    let (chosen, views) = chose(ADD);

    let there = views.iter().all(|view| listed(view)[FIRST] == (true, true));
    assert_eq!(chosen, Chosen::Ticks(vec![ticked(FIRST), ticked(SECOND)]));
    assert!(there, "shown as there, whatever is pressed");
    assert!(views.iter().all(of_the_maker));
}

// contract: FACE-23
#[test]
fn removing_lists_only_what_is_installed() {
    let (here, _) = chose(REMOVE_HERE);
    let (removed, views) = chose(REMOVE_ONE);

    let opening = views.first().map(listed);
    assert_eq!(opening, Some(vec![(true, false)]), "none ticked");
    assert_eq!(here, removed, "the one under the cursor");
    assert_eq!(removed, Chosen::Gone(vec![ADDED.to_string()]));
    assert!(!views.iter().any(of_the_maker));
}
