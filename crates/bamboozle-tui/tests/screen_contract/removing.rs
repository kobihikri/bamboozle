//! Removing, and what is there already while adding: clause SCR-32.

use bamboozle_tui::{Row, View};

use crate::choosing::{choosing, family, line_with, said, MATTE, RIGID, SILK, USUAL_ON, VENDOR};

const REMOVES: &str = "remove?";
const TO_REMOVE: &str = "0 to add · 2 to remove";
const BEFORE: &str = " before";
const NONE: &str = "I have added no";
const ON: &str = " on your ";

/// Two installed filaments, both ticked.
fn installed(removing: bool) -> View {
    let there = |name: &str, ticked: bool| Row {
        installed: true,
        ..said(name, ticked)
    };
    let rows = vec![there(MATTE, true), there(SILK, true)];
    View {
        removing,
        ..choosing(vec![family(RIGID, true, rows)])
    }
}

// contract: SCR-32
#[test]
fn removing_asks_which_to_remove_and_counts_the_ticked_ones() {
    let view = installed(true);
    let none = View {
        families: Vec::new(),
        ..view.clone()
    };

    assert!(line_with(&view, REMOVES).contains(VENDOR));
    assert!(!line_with(&view, TO_REMOVE).is_empty());
    assert!(
        line_with(&view, MATTE).ends_with(MATTE),
        "no size: {view:?}"
    );
    assert!(line_with(&none, NONE).contains(VENDOR));
}

// contract: SCR-32
#[test]
fn adding_says_what_was_added_before_and_names_a_printer_only_when_given() {
    let view = installed(false);
    let nowhere = View {
        printer: String::new(),
        ..view.clone()
    };

    let row = line_with(&view, MATTE);

    assert!(row.contains(USUAL_ON) && row.ends_with(BEFORE));
    assert!(!line_with(&view, ON).is_empty());
    assert!(line_with(&nowhere, ON).is_empty());
    assert!(!line_with(&nowhere, VENDOR).is_empty());
}
