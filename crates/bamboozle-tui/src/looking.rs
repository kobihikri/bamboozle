//! Looking: the hosts to be contacted, whose files they hold, and each call
//! as a sentence with its bytes and time.

use bamboozle_run::{Glyphs, Mark};
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Wrap};
use ratatui::Frame;

use crate::call::Call;
use crate::marks::Marks;
use crate::view::View;

const CONTACT: &str = "I will contact:";
/// A call shorter than this is told only once it has finished.
const SHORT: u64 = 150;
const MILLIS_A_SECOND: u64 = 1000;
const KILO: u64 = 1000;

/// Draws what Looking adds below the sentence.
pub(crate) fn looking(view: &View, body: Rect, frame: &mut Frame) {
    let mut lines = contacted(&view.hosts);
    lines.push(view.whose.clone());
    lines.push(String::new());
    lines.extend(
        view.calls
            .iter()
            .filter_map(|call| told(call, view.manner.marks)),
    );
    let lines: Vec<Line> = lines.into_iter().map(Line::from).collect();
    let whole = Paragraph::new(lines).wrap(Wrap { trim: false });
    frame.render_widget(whole, body);
}

/// The hosts to be contacted under their heading, or nothing without a host.
fn contacted(hosts: &[String]) -> Vec<String> {
    let heading = hosts.first().map(|_| CONTACT.to_string());
    let named = hosts.iter().map(|host| format!("  {host}"));
    heading.into_iter().chain(named).collect()
}

/// One call as a line, or nothing while a short call is still running.
fn told(call: &Call, marks: Marks) -> Option<String> {
    let (done, active) = (marks.mark(Mark::Chosen), marks.mark(Mark::Here));
    let working = marks.mark(Mark::Working);
    let (says, millis) = (&call.says, call.millis);
    if call.finished {
        let size = size(call.bytes);
        return Some(format!("{done} {says}   {size}   {millis} ms"));
    }
    let (moved, seconds) = (moved(call), millis / MILLIS_A_SECOND);
    let line = format!("{active} {says} {working}   {moved}   {seconds} s");
    (millis >= SHORT).then_some(line)
}

/// The bytes so far, against the total when it is known.
fn moved(call: &Call) -> String {
    let so_far = size(call.bytes);
    match call.total {
        Some(total) => format!("{so_far} of {}", size(total)),
        None => so_far,
    }
}

/// A count of bytes as a person reads it.
pub(crate) fn size(bytes: u64) -> String {
    if bytes < KILO {
        return format!("{bytes} B");
    }
    format!("{} kB", bytes / KILO)
}
