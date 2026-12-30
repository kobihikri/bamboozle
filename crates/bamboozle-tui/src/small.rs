//! How much room the window gives: what collapses as it narrows, and the one
//! sentence shown when it is too small to use.

use ratatui::widgets::{Paragraph, Wrap};
use ratatui::Frame;

const ASKS: &str = "Please make this window larger.";
/// The smallest window the screen is laid out in.
const NARROWEST: u16 = 60;
const SHORTEST: u16 = 16;
/// The width at which nothing has collapsed, and the cells lost per collapse.
const ROOMY: u16 = 80;
const A_COLLAPSE: u16 = 4;

/// How many collapses deep the window is: at each of these and past it, the
/// named thing is gone.
pub(crate) const NO_HELPER: u16 = 1;
pub(crate) const NO_CHANGES: u16 = 2;
pub(crate) const NO_MARGIN: u16 = 3;
pub(crate) const NO_UNTICKED: u16 = 4;

/// How many collapses deep a window of this width is.
pub(crate) fn tightness(wide: u16) -> u16 {
    ROOMY.saturating_sub(wide).div_ceil(A_COLLAPSE)
}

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
