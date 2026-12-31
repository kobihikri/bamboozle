//! Choosing: clauses SCR-6 to SCR-9, SCR-22, SCR-23 and
//! SCR-26.

use bamboozle_run::State;
use bamboozle_tui::{Family, Row, View};

use crate::{drawn, rows};

pub(crate) const VENDOR: &str = "Acme Filaments";
const PRINTER: &str = "Printer Nine";
pub(crate) const RIGID: &str = "Rigid";
const FLEXIBLE: &str = "Flexible";
pub(crate) const MATTE: &str = "Plain Matte";
pub(crate) const SILK: &str = "Shiny Silk";
const TOUGH: &str = "Hard Tough";
pub(crate) const USUAL_ON: &str = "■ 0.4";
const FIRST: usize = 0;
const MANY: usize = 40;
const LAST: usize = 39;
/// What the sentence begins with while the person finds, and what they typed.
const FINDING: &str = "Find:";
const TYPED: &str = "shi";
/// The first key the footer offers while choosing, the word of the last,
/// and the mark of a key nothing hears.
const TICKS: &str = "space";
const LEAVES: &str = "quit";
const UNHEARD: char = '?';

/// Why a vendor is left out, longer than a line, and what says so.
const MISSING: &str = "the folder of downloads holds no file named acme.zip; \
    download it from https://acme.example/parameters";
const LEFT_OUT: &str = "Left out:";

/// A filament the vendor publishes for two nozzle sizes, not yet touched.
fn row(name: &str) -> Row {
    Row {
        name: name.to_string(),
        nozzles: ["0.4", "0.6"].map(String::from).to_vec(),
        ..Row::default()
    }
}

/// The same filament, said by the person to be wanted or not.
pub(crate) fn said(name: &str, wanted: bool) -> Row {
    Row {
        ticked: Some(wanted),
        ..row(name)
    }
}

pub(crate) fn family(name: &str, open: bool, rows: Vec<Row>) -> Family {
    Family {
        name: name.to_string(),
        open,
        rows,
    }
}

pub(crate) fn choosing(families: Vec<Family>) -> View {
    View {
        vendor: VENDOR.to_string(),
        printer: PRINTER.to_string(),
        families,
        ..View::at(State::Choosing)
    }
}

/// Every drawn row holding the text, trimmed.
fn lines_with(view: &View, text: &str) -> Vec<String> {
    let all = rows(&drawn(view)).into_iter();
    let holding = all.filter(|row| row.contains(text));
    holding.map(|row| row.trim().to_string()).collect()
}

/// The one drawn row holding the text, or nothing when none or several do.
pub(crate) fn line_with(view: &View, text: &str) -> String {
    let mut found = lines_with(view, text);
    let one = found.pop().filter(|_| found.is_empty());
    one.unwrap_or_default()
}

// contract: SCR-6
#[test]
fn choosing_groups_filaments_under_families_with_counts() {
    let open = family(RIGID, true, vec![said(MATTE, true), row(SILK)]);
    let closed = family(FLEXIBLE, false, vec![row(TOUGH)]);
    let view = choosing(vec![open, closed]);

    assert!(line_with(&view, VENDOR).contains(PRINTER));
    assert!(line_with(&view, RIGID).ends_with("1 of 2"));
    assert!(line_with(&view, FLEXIBLE).ends_with("0 of 1"));
    assert!(!line_with(&view, SILK).is_empty());
    assert!(line_with(&view, TOUGH).is_empty());
}

// contract: SCR-7
#[test]
fn choosing_shows_ticks_and_nozzle_sizes_with_the_usual_one_on() {
    let installed = Row {
        installed: true,
        ..row(SILK)
    };
    let rows = vec![said(MATTE, true), installed, row(TOUGH)];
    let view = choosing(vec![family(RIGID, true, rows)]);

    assert!(line_with(&view, MATTE).ends_with("■ 0.4  □ 0.6"));
    assert!(line_with(&view, SILK).contains(USUAL_ON));
    assert!(line_with(&view, TOUGH).ends_with(TOUGH));
}

// contract: SCR-8
#[test]
fn choosing_narrows_the_list_as_the_person_types() {
    let closed = family(RIGID, false, vec![row(MATTE), row(SILK)]);
    let open = family(FLEXIBLE, true, vec![row(TOUGH)]);
    let all = choosing(vec![closed, open]);
    let finding = View {
        find: Some("silk".to_string()),
        ..all.clone()
    };

    assert!(!line_with(&finding, SILK).is_empty());
    assert!(line_with(&finding, MATTE).is_empty());
    assert!(line_with(&finding, FLEXIBLE).is_empty());
    assert!(!line_with(&all, TOUGH).is_empty());
}

// contract: SCR-9
#[test]
fn choosing_keeps_the_cursor_in_view_and_counts_what_will_change() {
    let numbered = |number: usize| row(&format!("{MATTE} {number}"));
    let mut rows: Vec<Row> = (FIRST..MANY).map(numbered).collect();
    rows.push(said(SILK, true));
    rows.push(Row {
        installed: true,
        ..said(TOUGH, false)
    });
    let view = View {
        cursor: (FIRST, LAST),
        ..choosing(vec![family(RIGID, true, rows)])
    };

    assert!(line_with(&view, &format!("{MATTE} {LAST}")).starts_with('›'));
    assert!(!line_with(&view, "1 to add · 1 to remove").is_empty());
}

// contract: SCR-22
#[test]
fn choosing_shows_what_was_typed_to_find() {
    let all = choosing(vec![family(RIGID, true, vec![row(MATTE), row(SILK)])]);
    let finding = View {
        find: Some(TYPED.to_string()),
        ..all.clone()
    };

    assert!(line_with(&finding, FINDING).ends_with(TYPED));
    assert!(line_with(&all, FINDING).is_empty());
}

// contract: SCR-23
#[test]
fn choosing_offers_only_the_keys_that_are_heard() {
    let view = choosing(vec![family(RIGID, true, vec![row(MATTE)])]);

    let footer = line_with(&view, TICKS);

    assert!(footer.ends_with(LEAVES), "the way out is offered: {footer}");
    assert!(!footer.contains(UNHEARD), "no key nothing hears: {footer}");
}

// contract: SCR-26
#[test]
fn choosing_says_which_vendor_is_left_out_and_why() {
    let all = choosing(vec![family(RIGID, true, vec![row(MATTE)])]);
    let without = View {
        failed: vec![(String::new(), MISSING.to_string())],
        ..all.clone()
    };

    let shown = rows(&drawn(&without)).join(" ");
    let words: Vec<&str> = shown.split_whitespace().collect();

    assert!(words.join(" ").contains(MISSING), "whole, on two lines");
    assert!(!line_with(&without, LEFT_OUT).is_empty());
    assert!(!line_with(&without, MATTE).is_empty(), "beside the list");
    assert!(line_with(&all, LEFT_OUT).is_empty());
}
