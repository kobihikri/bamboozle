//! The checkbox screen as a cursor over rows and their boxes: a row's first
//! box is the filament's own, the boxes after it its nozzle sizes. The
//! cursor moves within what there is, toggles the box it stands on, and the
//! rows are drawn a page at a time. Nothing here touches a terminal.
//!
//! A move and a toggle are constant work; a draw is one pass over a page.

use crate::catalogue_rows::ScreenRow;

#[path = "catalogue_screen_frame.rs"]
mod frame;
#[path = "catalogue_screen_table.rs"]
mod table;

/// What a box holds when it is on, and when it is not.
const ON: char = 'x';
const OFF: char = ' ';
/// What stands before the box the cursor is on, and before every other.
const HERE: char = '>';
const ELSEWHERE: char = ' ';
/// One row, one box, and the least a page holds.
const ONE: usize = 1;

/// The rows and where the cursor stands among them: its row, and its box
/// counted from the filament's own.
pub struct Screen {
    rows: Vec<ScreenRow>,
    row: usize,
    column: usize,
}

impl Screen {
    /// The screen over these rows, the cursor on the first filament's box.
    pub fn over(rows: Vec<ScreenRow>) -> Self {
        let (row, column) = (usize::MIN, usize::MIN);
        Self { rows, row, column }
    }

    /// The cursor moved by rows down and boxes right, held within the rows
    /// and within the boxes of the row it lands on.
    pub fn moved(mut self, (down, right): (isize, isize)) -> Self {
        let last = self.rows.len().saturating_sub(ONE);
        self.row = self.row.saturating_add_signed(down).min(last);
        let sizes = self.rows.get(self.row).map(|row| row.sizes.len());
        let reach = self.column.saturating_add_signed(right);
        self.column = reach.min(sizes.unwrap_or_default());
        self
    }

    /// The box under the cursor changed over: the filament's own tick, or a
    /// nozzle size, which ticks its filament when it is turned on.
    pub fn toggled(mut self) -> Self {
        let column = self.column;
        let Some(ScreenRow { ticked, sizes, .. }) = self.rows.get_mut(self.row) else {
            return self;
        };
        let size = column.checked_sub(ONE).and_then(|at| sizes.get_mut(at));
        match size {
            Some((_, on, _)) => {
                *on ^= true;
                *ticked |= *on;
            }
            None => *ticked ^= true,
        }
        self
    }

    /// The page of rows that holds the cursor, as lines: at most this many.
    pub fn lines(&self, height: usize) -> Vec<String> {
        let page = height.max(ONE);
        let top = self.row / page * page;
        let shown = self.rows.iter().enumerate().skip(top).take(page);
        shown.map(|(at, row)| self.line(at, row)).collect()
    }

    /// One row as its line: each box with its mark, the cursor's box pointed at.
    fn line(&self, at: usize, row: &ScreenRow) -> String {
        let here = |column: usize| at == self.row && column == self.column;
        let pointer = |column: usize| [ELSEWHERE, HERE][usize::from(here(column))];
        let mark = |on: bool| [OFF, ON][usize::from(on)];
        let boxes = row.sizes.iter().zip(ONE..);
        let sizes = boxes
            .map(|((size, on, _), column)| format!("  {}[{}] {size}", pointer(column), mark(*on)));
        let own = format!("{}[{}] {}", pointer(usize::MIN), mark(row.ticked), row.name);
        own + &sizes.collect::<String>()
    }

    /// The rows as they now stand.
    pub fn into_rows(self) -> Vec<ScreenRow> {
        self.rows
    }
}
