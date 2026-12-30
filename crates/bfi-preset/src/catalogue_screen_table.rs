//! The checkbox screen drawn as a table: a heading, then the page of rows
//! that holds the cursor, each row's boxes standing in columns whatever the
//! length of a filament's name.
//!
//! A draw is one pass over the rows for the widest name and one over a page.

use super::{Screen, ELSEWHERE, HERE, OFF, ON, ONE};
use crate::catalogue_rows::ScreenRow;
use std::iter;

/// The blank columns every line opens with, and those between two columns
/// of the table.
const MARGIN: usize = 2;
/// The room a box takes before its label, its pointer included: the
/// pointer, two brackets, the mark and a space.
const BOX: usize = 5;

impl Screen {
    /// The heading and the page of rows that holds the cursor, as lines: at
    /// most this many.
    pub fn table(&self, height: usize) -> Vec<String> {
        let page = height.saturating_sub(ONE).max(ONE);
        let names = self.rows.iter().map(|row| row.name.chars().count());
        let width = names.max().unwrap_or_default();
        let top = self.row / page * page;
        let shown = self.rows.iter().enumerate().skip(top).take(page);
        let rows = shown.map(|(at, row)| self.aligned(at, row, width));
        iter::once(heading(width)).chain(rows).collect()
    }

    /// One row as its line, its name filled out to the widest.
    fn aligned(&self, at: usize, row: &ScreenRow, width: usize) -> String {
        let here = |column: usize| at == self.row && column == self.column;
        let pointer = |column: usize| [ELSEWHERE, HERE][usize::from(here(column))];
        let mark = |on: bool| [OFF, ON][usize::from(on)];
        let gap = blank(MARGIN);
        let boxes = row.sizes.iter().zip(ONE..);
        let sizes = boxes.map(|((size, on, _), column)| {
            format!("{gap}{}[{}] {size}", pointer(column), mark(*on))
        });
        let (own, name) = (pointer(usize::MIN), &row.name);
        let filament = format!("{gap}{own}[{}] {name:<width$}", mark(row.ticked));
        filament + &sizes.collect::<String>()
    }
}

/// This many blank columns.
fn blank(columns: usize) -> String {
    ELSEWHERE.to_string().repeat(columns)
}

/// The line that names the columns, each name over where its column's
/// labels begin, and the nozzle sizes over their boxes.
fn heading(width: usize) -> String {
    let (lead, filament) = (blank(MARGIN + BOX), "Filament");
    let between = blank(MARGIN + ONE);
    format!("{lead}{filament:<width$}{between}Nozzle")
}
