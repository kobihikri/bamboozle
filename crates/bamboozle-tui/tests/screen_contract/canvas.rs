//! The screen shown on a terminal, reached through the terminal's writer.

use std::cell::RefCell;
use std::io::{self, Write};
use std::rc::Rc;

use bamboozle_tui::{Canvas, Manner, View};

use super::{page, NAME};

/// The usual window, and a smaller one.
const SIZES: [(u16, u16); 2] = [(80, 24), (64, 18)];

/// The end of the sequence that wipes a whole terminal.
const SWEEP: &str = "[2J";

/// The page of the suite as a view.
fn view() -> View {
    View {
        page: page(Manner::default()),
        ..View::default()
    }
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
    /// What was sent since the last look.
    fn text(&self) -> String {
        let sent = std::mem::take(&mut *self.0.borrow_mut());
        String::from_utf8_lossy(&sent).into_owned()
    }
    /// Whether what was sent since the last look carries the page.
    fn whole(&self) -> bool {
        self.text().contains(NAME)
    }
    /// How often the whole terminal was wiped since the last look.
    fn wipes(&self) -> usize {
        self.text().matches(SWEEP).count()
    }
}

// contract: SCR-21
#[test]
fn a_view_shown_on_a_terminal_is_sent_whole_and_again_at_a_new_size() -> io::Result<()> {
    let (sent, view) = (Sent::default(), view());
    let [usual, smaller] = SIZES;
    let mut canvas = Canvas::on(sent.clone())?;
    let mut shown = |size| canvas.show(&view, size).map(|()| sent.whole());

    let seen = [shown(usual), shown(usual), shown(smaller)];

    let whole: Vec<bool> = seen.into_iter().flatten().collect();
    assert_eq!(whole, [true, false, true]);
    Ok(())
}

// contract: SCR-21
#[test]
fn each_new_size_wipes_the_terminal_in_one_sweep() -> io::Result<()> {
    let (sent, view) = (Sent::default(), view());
    let [usual, smaller] = SIZES;
    let mut canvas = Canvas::on(sent.clone())?;
    let mut wiped = |size| {
        let shown = canvas.show(&view, size);
        shown.map(|()| sent.wipes())
    };

    let seen = [usual, usual, smaller, usual].map(&mut wiped);

    let seen: Vec<usize> = seen.into_iter().flatten().collect();
    let (once, never) = (usize::from(true), usize::MIN);
    assert_eq!(seen, [once, never, once, once]);
    Ok(())
}
