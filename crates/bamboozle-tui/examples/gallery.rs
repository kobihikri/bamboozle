//! Prints the guided screen as text, state after state: one made-up run
//! through the whole path, for reading the screens as they are today.
//!
//! `gallery [wide] [tall] [state]`: the window's size, 80 by 24 unless
//! given, and a state's name to print that one alone.
//!
//! `gallery page`: the page kept at `docs/design/screens.md`, every state
//! at the usual and the smallest size, and the states that name the vendor
//! once more for the second vendor.

use std::env::args;

use bamboozle_run::State;
use bamboozle_tui::{draw, View};
use ratatui::backend::TestBackend;
use ratatui::buffer::Cell;
use ratatui::Terminal;

#[path = "sample/made_up.rs"]
mod made_up;

use made_up::{sample, vendor};

const USUAL: (u16, u16) = (80, 24);
const SMALLEST: (u16, u16) = (60, 16);
const AFTER_THE_PROGRAM: usize = 1;
const AFTER_THE_SIZE: usize = 3;
const ONE_CELL: usize = 1;
const PAGE: &str = "page";
const FENCE: &str = "```";
const TITLE: &str = "# The guided screen, state by state

Printed by `sh scripts/check-gallery.sh --write` from the code that draws the
screen, and held equal to it by `sh scripts/check-gallery.sh`. The data is
made up; nothing here was fetched or written. Each state is shown at 80 by
24 and at 60 by 16, the smallest window the screen is laid out in; the
states that name the vendor are shown once more for eSUN.";

/// The states whose screen names the vendor.
const WITH_THE_VENDOR: [State; 3] = [State::Looking, State::Choosing, State::Reviewing];

fn main() {
    let mut asked = args().skip(AFTER_THE_PROGRAM);
    if asked.next().as_deref() == Some(PAGE) {
        return page();
    }
    let numbers = args().skip(AFTER_THE_PROGRAM);
    let mut numbers = numbers.filter_map(|size| size.parse().ok());
    let wide = numbers.next().unwrap_or(USUAL.0);
    let size = (wide, numbers.next().unwrap_or(USUAL.1));
    let only = args().nth(AFTER_THE_SIZE).unwrap_or_default();
    let states = State::ALL.into_iter().map(|state| (name(state), state));
    for (name, state) in states.filter(|(name, _)| name.contains(&only)) {
        println!("{name}");
        let rows = drawn(&sample(state, false), size);
        rows.iter().for_each(|row| line(row));
    }
}

/// Prints one row of a drawing.
fn line(row: &str) {
    println!("{row}");
}

/// Prints the page: a heading for each state, and each drawing in a fence.
fn page() {
    println!("{TITLE}");
    for state in State::ALL {
        println!("\n## {}", name(state));
        shot(state, false, USUAL);
        shot(state, false, SMALLEST);
        let again = WITH_THE_VENDOR.contains(&state);
        [USUAL]
            .into_iter()
            .filter(|_| again)
            .for_each(|size| shot(state, true, size));
    }
}

/// Prints one drawing of a state under its own small heading.
fn shot(state: State, second: bool, size: (u16, u16)) {
    let (vendor, (wide, tall)) = (vendor(second), size);
    println!("\n### {vendor}, {wide} by {tall}\n\n{FENCE}text");
    let rows = drawn(&sample(state, second), size);
    rows.iter().for_each(|row| line(row.trim_end()));
    println!("{FENCE}");
}

fn name(state: State) -> String {
    format!("{state:?}")
}

/// One view drawn in a window of that size, as rows of text.
fn drawn(view: &View, size: (u16, u16)) -> Vec<String> {
    let Ok(mut terminal) = Terminal::new(TestBackend::new(size.0, size.1));
    if let Err(failure) = terminal.draw(|frame| draw(view, frame)) {
        return vec![failure.to_string()];
    }
    let wide = usize::from(size.0).max(ONE_CELL);
    let text = |row: &[Cell]| row.iter().map(Cell::symbol).collect();
    let rows = terminal.backend().buffer().content.chunks(wide);
    rows.map(text).collect()
}
