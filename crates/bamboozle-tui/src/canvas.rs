//! The screen on a terminal, reached through the terminal's writer: a view
//! is drawn whole, and only what changed since the last one is sent. At a
//! new size the terminal is cleared and everything is sent again.

use std::io::{self, Write};

use ratatui::backend::CrosstermBackend;
use ratatui::layout::Rect;
use ratatui::{Terminal, TerminalOptions, Viewport};

use crate::draw::draw;
use crate::view::View;

/// The screen on the terminal behind a writer.
/// Contract: docs/contracts/screen.md
pub struct Canvas<W: Write> {
    terminal: Terminal<CrosstermBackend<W>>,
    /// The size the last view was laid out for.
    laid: Rect,
}

impl<W: Write> Canvas<W> {
    /// The screen on the terminal this writer reaches.
    pub fn on(out: W) -> io::Result<Self> {
        let laid = Rect::default();
        let viewport = Viewport::Fixed(laid);
        let options = TerminalOptions { viewport };
        let terminal = Terminal::with_options(CrosstermBackend::new(out), options)?;
        Ok(Self { terminal, laid })
    }

    /// Shows a view on a terminal of this many columns and rows.
    pub fn show(&mut self, view: &View, size: (u16, u16)) -> io::Result<()> {
        let (columns, rows) = size;
        let area = Rect::new(u16::MIN, u16::MIN, columns, rows);
        if area != self.laid {
            self.terminal.resize(area)?;
            self.laid = area;
        }
        self.terminal.draw(|frame| draw(view, frame)).map(drop)
    }
}
