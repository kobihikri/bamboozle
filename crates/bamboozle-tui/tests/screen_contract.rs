//! The screen contract suite: `docs/contracts/screen.md`, held through `draw`
//! alone, onto a frame kept in memory.

use bamboozle_run::State;
use bamboozle_tui::{draw, View};
use ratatui::backend::TestBackend;
use ratatui::buffer::{Buffer, Cell};
use ratatui::style::Modifier;
use ratatui::Terminal;

const WIDE: u16 = 80;
const TALL: u16 = 24;
const MOST_HINTS: usize = 4;
const ONCE: usize = 1;
const GAP_WIDTH: usize = 2;
const RULE: char = '─';
const PANE_EDGE: char = '│';

/// One state drawn at the usual window size.
pub(crate) fn drawn(view: &View) -> Buffer {
    let Ok(mut terminal) = Terminal::new(TestBackend::new(WIDE, TALL));
    if let Err(failure) = terminal.draw(|frame| draw(view, frame)) {
        panic!("{failure}");
    }
    terminal.backend().buffer().clone()
}

/// The cells of each row, top to bottom.
fn cells(buffer: &Buffer) -> impl Iterator<Item = &[Cell]> {
    buffer.content.chunks(usize::from(buffer.area.width))
}

/// The text of each row, top to bottom.
pub(crate) fn rows(buffer: &Buffer) -> Vec<String> {
    let text = |row: &[Cell]| row.iter().map(Cell::symbol).collect();
    cells(buffer).map(text).collect()
}

/// How many rows hold at least one bold cell.
fn bold_rows(buffer: &Buffer) -> usize {
    let bold = |cell: &Cell| cell.modifier.contains(Modifier::BOLD);
    cells(buffer).filter(|row| row.iter().any(bold)).count()
}

/// Whether the header carries the wordmark and then a step, and one row
/// alone is bold: the question or the status sentence.
fn asks_one_question(state: State) -> bool {
    let wordmark = "bamboozle";
    let buffer = drawn(&View::at(state));
    let header = rows(&buffer).first().cloned().unwrap_or_default();
    let step = header.trim().trim_start_matches(wordmark).trim();
    header.trim().starts_with(wordmark) && !step.is_empty() && bold_rows(&buffer) == ONCE
}

/// Whether the screen has one rule, one to four hints and no pane edge.
fn stays_one_column(state: State) -> bool {
    let gap = " ".repeat(GAP_WIDTH);
    let text = rows(&drawn(&View::at(state)));
    let rules = text.iter().filter(|row| row.contains(RULE)).count();
    let footer = text.last().map(|row| row.trim()).unwrap_or_default();
    let hints = footer.split(&gap).filter(|hint| !hint.is_empty()).count();
    let panes = text.iter().any(|row| row.contains(PANE_EDGE));
    rules == ONCE && (ONCE..=MOST_HINTS).contains(&hints) && !panes
}

// contract: SCR-1
#[test]
fn every_state_shows_the_wordmark_its_step_and_one_sentence() {
    let failing: Vec<State> = State::ALL
        .into_iter()
        .filter(|state| !asks_one_question(*state))
        .collect();

    assert_eq!(failing, []);
}

// contract: SCR-2
#[test]
fn no_state_shows_more_than_four_hints_or_a_second_rule() {
    let failing: Vec<State> = State::ALL
        .into_iter()
        .filter(|state| !stays_one_column(*state))
        .collect();

    assert_eq!(failing, []);
}

#[path = "screen_contract/asking.rs"]
mod asking;
#[path = "screen_contract/canvas.rs"]
mod canvas;
#[path = "screen_contract/choosing.rs"]
mod choosing;
#[path = "screen_contract/colour.rs"]
mod colour;
#[path = "screen_contract/ending.rs"]
mod ending;
#[path = "screen_contract/getting.rs"]
mod getting;
#[path = "screen_contract/looking.rs"]
mod looking;
#[path = "screen_contract/removing.rs"]
mod removing;
#[path = "screen_contract/reviewing.rs"]
mod reviewing;
#[path = "screen_contract/window.rs"]
mod window;
