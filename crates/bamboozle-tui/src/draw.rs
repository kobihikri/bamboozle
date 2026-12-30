use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::view::View;

const WORDMARK: &str = "bamboozle";

/// Draws one state of the run onto a frame of any size, whole, reading the
/// size from the frame. Contract: docs/contracts/screen.md
pub fn draw(_view: &View, frame: &mut Frame) {
    frame.render_widget(Paragraph::new(WORDMARK), frame.area());
}
