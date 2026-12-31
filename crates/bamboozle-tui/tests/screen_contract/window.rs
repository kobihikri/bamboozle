//! The window: clauses SCR-15 to SCR-17 and SCR-26.

use std::collections::BTreeSet;

use bamboozle_run::State;
use bamboozle_tui::{draw, Call, Family, Row, Stands, View, Work};
use ratatui::backend::TestBackend;
use ratatui::Terminal;

use crate::rows;

const HUGE: (u16, u16) = (200, 60);
const USUAL: (u16, u16) = (80, 24);
const SMALLEST: (u16, u16) = (60, 16);
const TOO_NARROW: (u16, u16) = (59, 16);
const TOO_SHORT: (u16, u16) = (60, 15);
const TALL: u16 = 24;
/// Window widths at which, one after another, something more has collapsed.
const ROOMY: u16 = 80;
const NO_HELPER: u16 = 78;
const NO_CHANGES: u16 = 74;
const NO_MARGIN: u16 = 70;
const NO_UNTICKED: u16 = 66;
/// The margin and the widest column: no cell past it is drawn on.
const COLUMN_END: usize = 78;
const RULE: char = '─';
const BLANK: char = ' ';
const NAME: &str = "Acme Pearl @Printer Nine 0.4 nozzle";

/// The rows of a view drawn in a window of the given width and height.
fn text_at(view: &View, size: (u16, u16)) -> Vec<String> {
    let Ok(mut terminal) = Terminal::new(TestBackend::new(size.0, size.1));
    if let Err(failure) = terminal.draw(|frame| draw(view, frame)) {
        panic!("{failure}");
    }
    rows(terminal.backend().buffer())
}

/// Every word drawn, the rule left out: its length follows the window.
fn words(view: &View, size: (u16, u16)) -> BTreeSet<String> {
    let text = text_at(view, size).join("\n");
    let ruled = |word: &&str| word.chars().all(|cell| cell == RULE);
    let kept = text.split_whitespace().filter(|word| !ruled(word));
    kept.map(String::from).collect()
}

/// What a run has gathered by the time it ends, in one family and one call.
fn gathered() -> (Call, Family) {
    let call = Call {
        says: "Wrote Acme Pearl".to_string(),
        finished: true,
        ..Call::default()
    };
    let row = Row {
        name: "Plain Pearl".to_string(),
        ticked: Some(true),
        nozzles: ["0.4", "0.6"].map(String::from).to_vec(),
        ..Row::default()
    };
    let family = Family {
        name: "Rigid Ones".to_string(),
        open: true,
        rows: vec![row],
    };
    (call, family)
}

/// A change that failed, with its reason.
fn refused() -> Work {
    Work {
        name: NAME.to_string(),
        stands: Stands::Failed,
        reason: "the folder was full".to_string(),
        ..Work::default()
    }
}

/// A state with everything a run could have gathered by then.
pub(crate) fn full(state: State) -> View {
    let (call, family) = gathered();
    View {
        hosts: vec!["files.pearl.example".to_string()],
        whose: "The maker's own files, from the maker's own site.".to_string(),
        calls: vec![call],
        vendor: "Acme Pearls".to_string(),
        printer: "Printer Ten".to_string(),
        families: vec![family],
        adds: vec![NAME.to_string()],
        folder: "/home/someone/BambuStudio/user/default".to_string(),
        work: vec![refused()],
        failed: vec![(NAME.to_string(), "the folder was read-only".to_string())],
        audit: "/home/someone/bamboozle/audit-of-it.jsonl".to_string(),
        ..View::at(state)
    }
}

/// Whether a state keeps to the column and cuts no word at any size.
fn fits(state: State) -> bool {
    let view = full(state);
    let whole = words(&view, HUGE);
    let within = |size| words(&view, size).is_subset(&whole);
    let past = |row: &String| row.chars().skip(COLUMN_END).any(|cell| cell != BLANK);
    let spills = text_at(&view, HUGE).iter().any(past);
    within(USUAL) && within(SMALLEST) && !spills
}

/// Whether a view drawn at a width shows the text.
pub(crate) fn shows(view: &View, wide: u16, text: &str) -> bool {
    let drawn = text_at(view, (wide, TALL));
    drawn.iter().any(|row| row.contains(text))
}

/// Whether the text is there at the first width and gone at the second.
fn goes(view: &View, widths: (u16, u16), text: &str) -> bool {
    shows(view, widths.0, text) && !shows(view, widths.1, text)
}

/// Everything a window of that size says, row by row.
fn said(size: (u16, u16)) -> Vec<String> {
    let drawn = text_at(&full(State::Choosing), size).into_iter();
    let trimmed = drawn.map(|row| row.trim().to_string());
    trimmed.filter(|row| !row.is_empty()).collect()
}

// contract: SCR-15
#[test]
fn every_state_fits_three_window_sizes_without_cutting_a_word() {
    let cut: Vec<State> = State::ALL
        .into_iter()
        .filter(|state| !fits(*state))
        .collect();

    assert_eq!(cut, []);
}

// contract: SCR-16
#[test]
fn narrowing_collapses_the_helper_the_changes_the_margin_then_the_sizes() {
    let (applying, choosing) = (full(State::Applying), full(State::Choosing));

    assert!(goes(&applying, (ROOMY, NO_HELPER), "Nothing is lost"));
    assert!(goes(&choosing, (NO_HELPER, NO_CHANGES), "to add"));
    assert!(goes(&choosing, (NO_CHANGES, NO_MARGIN), "  bamboozle"));
    assert!(goes(&choosing, (NO_MARGIN, NO_UNTICKED), "□ 0.6"));
    assert!(shows(&choosing, NO_UNTICKED, "■ 0.4"));
}

// contract: SCR-17
#[test]
fn a_window_too_small_asks_for_a_larger_one() {
    let asks = "Please make this window larger.";

    assert_eq!(said(TOO_NARROW), [asks]);
    assert_eq!(said(TOO_SHORT), [asks]);
    assert_ne!(said(SMALLEST), [asks]);
}

// contract: SCR-26
#[test]
fn a_window_too_short_for_who_is_left_out_keeps_the_list() {
    let mut view = full(State::Choosing);
    let listed = &view.families[usize::MIN].rows[usize::MIN].name.clone();
    let why = &view.failed[usize::MIN].1.clone();
    let holds = |view: &View, text: &str| {
        let rows = text_at(view, SMALLEST);
        rows.iter().any(|row| row.contains(text))
    };

    assert!(holds(&view, listed) && holds(&view, why), "room for both");

    view.failed = vec![view.failed[usize::MIN].clone(); usize::from(TALL)];
    assert!(holds(&view, listed) && !holds(&view, why), "the list alone");
}
