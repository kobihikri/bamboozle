//! The screen on a terminal, reached through the terminal's writer: a view
//! is drawn whole, and only what changed since the last one is sent. At a
//! new size the terminal is wiped and everything is sent again. The size is
//! always the one given: ratatui's own resize asks the terminal for its size,
//! which fails where there is none to ask, so a new size is laid out anew.

use std::io::{self, Write};

use ratatui::backend::{Backend, ClearType, CrosstermBackend};
use ratatui::layout::Rect;
use ratatui::widgets::ListState;
use ratatui::{Frame, Terminal, TerminalOptions, Viewport};

use crate::draw::draw;
use crate::draw_page::draw_page;
use crate::shared::Shared;
use crate::view::View;

/// The screen on the terminal behind a writer.
/// Contract: docs/contracts/screen.md
pub struct Canvas<W: Write> {
    out: Shared<W>,
    terminal: Terminal<CrosstermBackend<Shared<W>>>,
    /// The size the last view was laid out for.
    laid: Rect,
    /// How far the list of the page shown was scrolled.
    list: ListState,
}

/// The terminal behind this writer, laid out for this area.
fn laid_out<W: Write>(
    out: &Shared<W>,
    area: Rect,
) -> io::Result<Terminal<CrosstermBackend<Shared<W>>>> {
    let viewport = Viewport::Fixed(area);
    let backend = CrosstermBackend::new(out.again());
    Terminal::with_options(backend, TerminalOptions { viewport })
}

/// Draws the page a view holds, or the state it stands in when it holds none.
fn pictured(view: &View, list: &mut ListState, frame: &mut Frame) {
    match &view.page {
        Some(page) => draw_page(page, list, frame),
        None => draw(view, frame),
    }
}

impl<W: Write> Canvas<W> {
    /// The screen on the terminal this writer reaches.
    pub fn on(out: W) -> io::Result<Self> {
        let (out, laid) = (Shared::of(out), Rect::default());
        let terminal = laid_out(&out, laid)?;
        Ok(Self {
            out,
            terminal,
            laid,
            list: ListState::default(),
        })
    }

    /// Shows a view on a terminal of this many columns and rows.
    pub fn show(&mut self, view: &View, size: (u16, u16)) -> io::Result<()> {
        let (columns, rows) = size;
        let area = Rect::new(u16::MIN, u16::MIN, columns, rows);
        if area != self.laid {
            self.terminal = laid_out(&self.out, area)?;
            self.terminal.backend_mut().clear_region(ClearType::All)?;
            self.laid = area;
        }
        let list = &mut self.list;
        let drawn = self.terminal.draw(|frame| pictured(view, list, frame));
        drawn.map(drop)
    }
}
