//! The result: what was planned, done and failed, the bytes and the time,
//! each failure with its reason, and where the audit is; or, when asked for,
//! every record and what was not touched.

use bamboozle_run::{Glyphs, Mark};
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Wrap};
use ratatui::Frame;

use crate::applying::working;
use crate::call::Call;
use crate::stands::Stands;
use crate::view::View;
use crate::wrapped::wrapped;

/// What a dry run that ended well says in place of the usual sentence.
const DRY_DONE: &str = "Done. This was a dry run: nothing was written.";
/// How the changes that went through are counted: by a run that wrote
/// them, and by a dry run.
const DID: [&str; 2] = ["done", "would be done"];

/// The sentence of a run that ended well, when it was a dry run.
pub(crate) fn ended(view: &View) -> (Option<String>, String, bool) {
    let dry = view.manner.dry_run.then(|| DRY_DONE.to_string());
    (dry, String::new(), false)
}

/// Draws the result, or the records behind it when the person asked.
pub(crate) fn ending(view: &View, body: Rect, frame: &mut Frame) {
    let size = (usize::from(body.width), usize::from(body.height));
    let lines = if view.details {
        records(view, size.0)
    } else {
        summary(view, size)
    };
    let lines: Vec<Line> = lines.into_iter().map(Line::from).collect();
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), body);
}

/// The lines of the work as they ended, and below them the counts, which
/// add up, the totals, each failure that is no change, and the audit file.
fn summary(view: &View, size: (usize, usize)) -> Vec<String> {
    let (wide, tall) = size;
    let bytes: u64 = view.calls.iter().map(|call| call.bytes).sum();
    let millis: u64 = view.calls.iter().map(|call| call.millis).sum();
    let cross = view.manner.marks.mark(Mark::Failed);
    let mut told = vec![counts(view), format!("{bytes} B in {millis} ms")];
    let reasons = view.failed.iter();
    told.extend(reasons.map(|(name, why)| format!("{cross} {name}: {why}")));
    told.push(format!("Audit: {}", view.audit));
    let below: Vec<String> = told.iter().flat_map(|line| wrapped(line, wide)).collect();
    if view.work.is_empty() {
        return below;
    }
    let apart = vec![String::new()];
    let room = tall.saturating_sub(below.len() + apart.len());
    [working(view, (wide, room)), apart, below].concat()
}

/// How many changes were planned, done, failed and, when any, not tried.
fn counts(view: &View) -> String {
    let ended = |stands: Stands| {
        view.work
            .iter()
            .filter(|work| work.stands == stands)
            .count()
    };
    let (planned, done) = (view.work.len(), ended(Stands::Done));
    let failed = ended(Stands::Failed) + view.failed.len();
    let dot = view.manner.marks.mark(Mark::Dot);
    let did = DID[usize::from(view.manner.dry_run)];
    let counts = format!("{planned} planned {dot} {done} {did} {dot} {failed} failed");
    let untried = ended(Stands::NotTried);
    let rest = [String::new(), format!(" {dot} {untried} not tried")];
    counts + &rest[usize::from(untried > usize::MIN)]
}

/// Every record of the run, and what the run left alone.
fn records(view: &View, width: usize) -> Vec<String> {
    let calls = view.calls.iter();
    let mut lines: Vec<String> = calls.map(|call| record(call, width)).collect();
    lines.push(format!("Not touched: {}", view.untouched));
    lines
}

/// One call as a line as wide as the body: its sentence at the left, its
/// bytes and milliseconds at the right edge.
fn record(call: &Call, width: usize) -> String {
    let figures = format!("{} B  {} ms", call.bytes, call.millis);
    let room = width.saturating_sub(figures.chars().count());
    format!("{:<room$}{figures}", call.says)
}
