//! The vendors a run passed over, each with why, below the list of what the
//! others offer.

use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Wrap};
use ratatui::Frame;

use crate::view::View;

const NONE: u16 = 0;
/// The room a reason may need beyond its length, since lines end at words.
const SPARE: usize = 1;

/// Draws why each vendor was left out at the foot of the body, and answers
/// what is left for the list: all of it when nobody was left out, or when
/// the reasons would take more than half.
pub(crate) fn left_out(view: &View, body: Rect, frame: &mut Frame) -> Rect {
    let whys = view
        .failed
        .iter()
        .map(|(_, why)| format!("Left out: {why}"));
    let whys: Vec<String> = whys.collect();
    let wide = usize::from(body.width).max(SPARE);
    let tall = whys
        .iter()
        .map(|why| why.chars().count().div_ceil(wide) + SPARE);
    let tall = u16::try_from(tall.sum::<usize>()).unwrap_or(u16::MAX);
    if tall > body.height.saturating_sub(tall) {
        return body;
    }
    let parts = [Constraint::Min(NONE), Constraint::Length(tall)];
    let [list, foot] = Layout::vertical(parts).areas(body);
    let lines: Vec<Line> = whys.into_iter().map(Line::from).collect();
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), foot);
    list
}
