//! The one sentence shown when the window is too small to use.

use ratatui::widgets::{Paragraph, Wrap};
use ratatui::Frame;

const ASKS: &str = "Please make this window larger.";
/// The smallest window the screen is laid out in.
const NARROWEST: u16 = 60;
const SHORTEST: u16 = 16;
/// Whether the window is too small to lay the screen out in.
pub(crate) fn too_small(frame: &Frame) -> bool {
    let window = frame.area();
    window.width < NARROWEST || window.height < SHORTEST
}

/// Draws the one sentence asking for a larger window.
pub(crate) fn ask(frame: &mut Frame) {
    let asks = Paragraph::new(ASKS).wrap(Wrap { trim: true });
    frame.render_widget(asks, frame.area());
}
