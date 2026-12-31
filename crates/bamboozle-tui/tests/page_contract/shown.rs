//! A page on a terminal, reached through the terminal's writer: PAG-13.

use std::cell::RefCell;
use std::io::{self, Write};
use std::rc::Rc;

use bamboozle_run::Mark;
use bamboozle_tui::{Canvas, Page, View};

use crate::{item, shelf, CONTEXT, DEEP, LONG_LIST, USUAL};

/// What every move of the terminal's cursor to a cell ends with, and the most
/// of them it takes to move the mark one row in a list that stands still.
const MOVED_TO: char = 'H';
const FEW: usize = 8;

/// A terminal's writer that keeps what it was sent.
#[derive(Clone, Default)]
struct Kept(Rc<RefCell<Vec<u8>>>);

impl Write for Kept {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.borrow_mut().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A list longer than its room, the cursor on this row of it.
fn at(cursor: usize) -> View {
    let numbered = |number: usize| item(&number.to_string(), Mark::Unticked);
    let page = Page {
        items: (usize::MIN..LONG_LIST).map(numbered).collect(),
        cursor,
        ..shelf()
    };
    View {
        page: Some(page),
        ..View::default()
    }
}

// contract: PAG-13
#[test]
fn a_view_with_a_page_shows_it_and_its_list_stands_still() -> io::Result<()> {
    let kept = Kept::default();
    let mut canvas = Canvas::on(kept.clone())?;
    let mut sent = |view: &View| {
        let shown = canvas.show(view, USUAL);
        let bytes = std::mem::take(&mut *kept.0.borrow_mut());
        shown.map(|()| String::from_utf8_lossy(&bytes).into_owned())
    };

    let whole = sent(&at(DEEP))?;
    let moved = sent(&at(DEEP - usize::from(true)))?;

    assert!(whole.contains(CONTEXT), "the page itself: {whole:?}");
    let moves = moved.matches(MOVED_TO).count();
    assert!(moves < FEW, "only the mark moves: {moved:?}");
    Ok(())
}
