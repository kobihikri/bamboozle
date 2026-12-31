//! Adding against removing on the guided face: clause FACE-23.

use std::cell::RefCell;

use bamboozle_cli::Guided;
use bamboozle_run::{Chosen, Face, Maker};
use bamboozle_tui::View;

use crate::{offers, ticked, ADDED, FIRST, HOST, LEAVE, SECOND};

/// The keys of a person who imports, tries to untick what is installed, and
/// ticks the filament after it.
const ADD: &str = "enter enter enter space down space enter";
/// The keys of a person who removes and goes on with nothing ticked, and of
/// one who ticks the first filament listed.
const REMOVE_NONE: &str = "enter down enter enter";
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
    views.retain(|view| !view.families.is_empty());
    (chosen, views)
}

/// Of each row listed, whether it is installed and whether it is ticked.
fn listed(view: &View) -> Vec<(bool, Option<bool>)> {
    let rows = view.families.iter().flat_map(|family| family.rows.iter());
    rows.map(|row| (row.installed, row.ticked)).collect()
}

// contract: FACE-23
#[test]
fn adding_never_removes_what_is_installed() {
    let (chosen, views) = chose(ADD);

    let there = views
        .iter()
        .all(|view| listed(view)[FIRST] == (true, Some(true)));
    assert_eq!(chosen, Chosen::Ticks(vec![ticked(FIRST), ticked(SECOND)]));
    assert!(there, "shown as there, whatever is pressed");
    assert!(views
        .iter()
        .all(|view| view.vendor == HOST && !view.removing));
}

// contract: FACE-23
#[test]
fn removing_lists_only_what_is_installed() {
    let (kept, _) = chose(REMOVE_NONE);
    let (removed, views) = chose(REMOVE_ONE);

    let opening = views.first().map(listed);
    assert_eq!(opening, Some(vec![(true, Some(false))]), "none ticked");
    assert_eq!(kept, Chosen::Ticks(vec![ticked(FIRST)]));
    assert_eq!(removed, Chosen::Ticks(Vec::new()));
    assert!(views.iter().all(|view| view.removing));
}
