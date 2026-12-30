use ratatui::Frame;

use crate::chrome::chrome;
use crate::view::View;

/// Draws one state of the run onto a frame of any size, whole, reading the
/// size from the frame. Contract: docs/contracts/screen.md
pub fn draw(view: &View, frame: &mut Frame) {
    chrome(view.state, frame);
}
