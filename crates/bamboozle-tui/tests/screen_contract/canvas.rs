//! The screen shown on a terminal, reached through the terminal's writer.

use std::cell::RefCell;
use std::io::{self, Write};
use std::rc::Rc;

use bamboozle_run::State;
use bamboozle_tui::{Canvas, View};

use super::{drawn, rows};

/// The usual window, and a smaller one.
const SIZES: [(u16, u16); 2] = [(80, 24), (64, 18)];

/// What every screen opens with: the first word of the usual drawing.
fn wordmark() -> String {
    let header = rows(&drawn(&View::at(State::Choosing))).into_iter().next();
    let header = header.unwrap_or_default();
    header
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_string()
}

/// A terminal's writer that keeps what it was sent.
#[derive(Clone, Default)]
struct Sent(Rc<RefCell<Vec<u8>>>);

impl Write for Sent {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.borrow_mut().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Sent {
    /// Whether what was sent since the last look carries the wordmark.
    fn whole(&self) -> bool {
        let sent = std::mem::take(&mut *self.0.borrow_mut());
        String::from_utf8_lossy(&sent).contains(&wordmark())
    }
}

// contract: SCR-21
#[test]
fn a_view_shown_on_a_terminal_is_sent_whole_and_again_at_a_new_size() -> io::Result<()> {
    let (sent, view) = (Sent::default(), View::at(State::Choosing));
    let [usual, smaller] = SIZES;
    let mut canvas = Canvas::on(sent.clone())?;
    let mut shown = |size| canvas.show(&view, size).map(|()| sent.whole());

    let seen = [shown(usual), shown(usual), shown(smaller)];

    let whole: Vec<bool> = seen.into_iter().flatten().collect();
    assert_eq!(whole, [true, false, true]);
    Ok(())
}
