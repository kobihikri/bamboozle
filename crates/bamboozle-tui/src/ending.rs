//! The result: what was planned, done and failed, the bytes and the time,
//! each failure with its reason, and where the audit is; or, when asked for,
//! every record and what was not touched.

use bamboozle_run::{Glyphs, Mark};
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Wrap};
use ratatui::Frame;

use crate::applying::record;
use crate::view::View;

/// Draws the result, or the records behind it when the person asked.
pub(crate) fn ending(view: &View, body: Rect, frame: &mut Frame) {
    let lines = if view.details {
        records(view, usize::from(body.width))
    } else {
        summary(view)
    };
    let lines: Vec<Line> = lines.into_iter().map(Line::from).collect();
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), body);
}

/// The counts, which add up, the totals, each failure, and the audit file.
fn summary(view: &View) -> Vec<String> {
    let marks = view.manner.marks;
    let (planned, failed) = (view.planned, view.failed.len());
    let done = planned.saturating_sub(failed);
    let bytes: u64 = view.calls.iter().map(|call| call.bytes).sum();
    let millis: u64 = view.calls.iter().map(|call| call.millis).sum();
    let (dot, cross) = (marks.mark(Mark::Dot), marks.mark(Mark::Failed));
    let counts = format!("{planned} planned {dot} {done} done {dot} {failed} failed");
    let mut lines = vec![counts, format!("{bytes} B in {millis} ms"), String::new()];
    let reasons = view.failed.iter();
    lines.extend(reasons.map(|(name, why)| format!("{cross} {name}: {why}")));
    lines.push(format!("Audit: {}", view.audit));
    lines
}

/// Every record of the run, and what the run left alone.
fn records(view: &View, width: usize) -> Vec<String> {
    let calls = view.calls.iter();
    let mut lines: Vec<String> = calls.map(|call| record(call, width)).collect();
    lines.push(format!("Not touched: {}", view.untouched));
    lines
}
