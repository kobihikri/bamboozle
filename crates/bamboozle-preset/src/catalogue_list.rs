//! The catalogue's checkbox list as a plain terminal shows it: one line a
//! row, each with its box and its number, and the numbers a user types
//! toggling those rows. Nothing here reads a key or moves a cursor, so the
//! list works wherever lines can be printed and typed.
//!
//! One pass over the rows; each row is looked up among the numbers typed.

/// What a box holds when its row is ticked, and when it is not.
const TICKED: char = 'x';
const CLEAR: char = ' ';
/// The number the first row is shown under.
const FIRST_ROW: usize = 1;

/// The rows as lines: each row's box, its number counted from one, its name.
pub fn listed(rows: &[(String, bool)]) -> Vec<String> {
    let numbered = rows.iter().zip(FIRST_ROW..);
    numbered.map(|(row, number)| line(row, number)).collect()
}

/// One row as its line.
fn line((name, ticked): &(String, bool), number: usize) -> String {
    let mark = [CLEAR, TICKED][usize::from(*ticked)];
    format!("[{mark}] {number} {name}")
}

/// The ticks after a user typed row numbers apart by spaces: each row typed
/// changes over, every other row stands. A number that names no row, and a
/// word that is no number, change nothing.
pub fn toggled(ticks: &[bool], typed: &str) -> Vec<bool> {
    let words = typed.split_whitespace();
    let asked: Vec<usize> = words.filter_map(|word| word.parse().ok()).collect();
    let numbered = ticks.iter().zip(FIRST_ROW..);
    let changed = numbered.map(|(tick, number)| tick ^ asked.contains(&number));
    changed.collect()
}
