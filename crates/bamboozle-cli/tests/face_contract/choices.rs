//! Which offers each face lets a person choose among: clauses FACE-10,
//! FACE-11 and FACE-15.

use std::cell::RefCell;
use std::collections::VecDeque;

use bamboozle_cli::{Flags, Guided, Plain};
use bamboozle_run::{Chosen, Face, Offer, Tick};
use bamboozle_tui::View;

use crate::{asking, offers, ticked, under, ADDED, FIRST, LEAVE, NOZZLE, SECOND};

/// Another family, or another printer, than the suite's offers name.
const ELSEWHERE: &str = "Another face suite shelf";
/// A key that means nothing here, then the keys of a person who goes down
/// to the second family, ticks there and goes on; and how often that is
/// drawn: at the start, and once for each key that changes it.
const KEYS: &str = "tab down space enter";
const DRAWN: usize = 3;
/// A nozzle size that is not the first a filament comes in.
const WIDE: &str = "0.65 mm";
/// The keys of a person who ticks the second filament and goes back up.
const MOVES: &str = "space down space up enter";
/// The keys of a person who ticks both filaments, takes the first tick back
/// and goes on.
const TAKEN_BACK: &str = "space down space up space enter";
/// The keys of a person who goes on from the size the second
/// filament is installed at.
const FROM_THE_SECOND: &str = "down right down enter";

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
    assert_eq!(chosen, Chosen::Ticks(vec![ticked(SECOND)]));
    assert!(views
        .last()
        .is_some_and(|last| under(last).name == under(&views[SECOND]).name));
    assert_ne!(under(&views[FIRST]).name, under(&views[SECOND]).name);
    assert_eq!(
        views.len(),
        DRAWN,
        "drawn at the start and for each key heard"
    );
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

    assert_eq!(there, Chosen::Ticks(vec![ticked(SECOND)]));
    assert_eq!(nowhere, Chosen::Ticks(Vec::new()));
}

/// Two offers, the second for another printer and installed there at a size
/// that is not its first, with the tick that keeps it.
fn installed_elsewhere() -> (Vec<Offer>, Vec<String>, Vec<Tick>) {
    let mut shelves = offers();
    let shelf = &mut shelves[SECOND];
    shelf.printer = ELSEWHERE.to_string();
    shelf.nozzles.push(WIDE.to_string());
    let material = &shelf.material;
    let installed = vec![format!("{material} @{ELSEWHERE} {WIDE} nozzle")];
    let kept = Tick {
        nozzle: WIDE.to_string(),
        ..ticked(SECOND)
    };
    (shelves, installed, vec![kept])
}

// contract: FACE-15
#[test]
fn what_is_installed_stays_ticked_at_its_size_in_both_faces() {
    let (shelves, installed, kept) = installed_elsewhere();
    let (say, show) = (|_: &str| {}, |_: &View| {});
    let keys = RefCell::new(FROM_THE_SECOND.split_whitespace());
    let key = || keys.borrow_mut().next().unwrap_or(LEAVE).to_string();
    let flags = Flags {
        printer: Some(LEAVE.to_string()),
        nozzle: Some(NOZZLE.to_string()),
        ..asking(&[], true)
    };

    let plainly = Plain::new(flags, &say).choose(&shelves, &installed);
    let guided = Guided::new(&show, &key).choose(&shelves, &installed);

    assert_eq!(
        plainly,
        Chosen::Ticks(kept.clone()),
        "whatever the flags name"
    );
    assert_eq!(guided, Chosen::Ticks(kept));
}

// contract: FACE-15
#[test]
fn what_is_installed_stays_ticked_unless_removed_on_its_own_printer() {
    let (shelves, installed, kept) = installed_elsewhere();
    let say = |_: &str| {};
    let removing = |printer: &str| Flags {
        remove: vec![shelves[SECOND].material.clone()],
        printer: Some(printer.to_string()),
        ..asking(&[], true)
    };

    let there = Plain::new(removing(ELSEWHERE), &say).choose(&shelves, &installed);
    let nowhere = Plain::new(removing(LEAVE), &say).choose(&shelves, &installed);

    assert_eq!(there, Chosen::Ticks(Vec::new()), "asked away");
    assert_eq!(
        nowhere,
        Chosen::Ticks(kept),
        "asked away on another printer"
    );
}

// contract: FACE-2
#[test]
fn the_guided_face_moves_ticks_and_leaves_by_its_keys() {
    let views = RefCell::new(Vec::new());
    let show = |view: &View| views.borrow_mut().push(view.clone());
    let keys = RefCell::new(MOVES.split_whitespace().collect::<VecDeque<_>>());
    let key = || keys.borrow_mut().pop_front().unwrap_or(LEAVE).to_string();
    let installed = [ADDED.to_string()];

    let both = Guided::new(&show, &key).choose(&offers(), &installed);
    let left = Guided::new(&show, &key).choose(&offers(), &installed);

    let views = views.borrow();
    let rows = views[FIRST].page.items.iter().filter(|item| !item.heading);
    let opening: Vec<bool> = rows.map(|item| item.note == "installed").collect();
    let names: Vec<&str> = views.iter().map(|view| under(view).name.as_str()).collect();
    let materials: Vec<String> = offers().into_iter().map(|offer| offer.material).collect();
    let [first, second] = [&materials[FIRST], &materials[SECOND]];
    assert_eq!(both, Chosen::Ticks(vec![ticked(FIRST), ticked(SECOND)]));
    assert_eq!(left, Chosen::Left);
    assert_eq!(opening, [true, false]);
    assert!(names.contains(&second.as_str()));
    assert_eq!(names.last(), Some(&first.as_str()));
}

// contract: FACE-2
#[test]
fn a_tick_is_taken_back_by_the_key_that_set_it() {
    let show = |_: &View| {};
    let keys = RefCell::new(TAKEN_BACK.split_whitespace().collect::<VecDeque<_>>());
    let key = || keys.borrow_mut().pop_front().unwrap_or(LEAVE).to_string();

    let chosen = Guided::new(&show, &key).choose(&offers(), &[]);

    assert_eq!(chosen, Chosen::Ticks(vec![ticked(SECOND)]));
}
