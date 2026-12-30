//! Applying: one bar for the whole plan, and one line per call with its
//! bytes and milliseconds at the right edge.

use bamboozle_run::{Glyphs, Mark};
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::call::Call;
use crate::view::View;

const BAR_WIDTH: usize = 30;

/// Draws how far the plan has come and each call made for it.
pub(crate) fn applying(view: &View, body: Rect, frame: &mut Frame) {
    let width = usize::from(body.width);
    let mut lines = vec![bar(view), String::new()];
    lines.extend(view.calls.iter().map(|call| record(call, width)));
    let lines: Vec<Line> = lines.into_iter().map(Line::from).collect();
    frame.render_widget(Paragraph::new(lines), body);
}

/// The share of the planned changes that have finished, as a bar and a count.
fn bar(view: &View) -> String {
    let (planned, calls) = (view.planned, view.calls.iter());
    let marks = view.manner.marks;
    let done = calls.filter(|call| call.finished).count();
    let share = (done * BAR_WIDTH).checked_div(planned);
    let filled = share.unwrap_or_default().min(BAR_WIDTH);
    let (full, rest) = (
        marks.mark(Mark::Filled).repeat(filled),
        marks.mark(Mark::Empty).repeat(BAR_WIDTH - filled),
    );
    format!("{full}{rest}  {done} of {planned}")
}

/// One call as a line as wide as the body: its sentence at the left, its
/// bytes and milliseconds at the right edge.
pub(crate) fn record(call: &Call, width: usize) -> String {
    let figures = format!("{} B  {} ms", call.bytes, call.millis);
    let room = width.saturating_sub(figures.chars().count());
    format!("{:<room$}{figures}", call.says)
}
