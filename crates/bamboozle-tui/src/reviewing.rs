//! Reviewing: the folder, every addition and removal by name, and the
//! promise that nothing else is touched; and what is said while Studio runs.

use bamboozle_run::{Glyphs, Mark};
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Wrap};
use ratatui::Frame;

use crate::view::View;

const NOTHING_ELSE: &str = "Nothing else in Bambu Studio is touched.";
const NOTHING_CHANGES: &str = "Nothing will change.";
const CHECKING: &str = "I am checking again every few seconds.";
const NOTHING: usize = 0;

/// The sentence in place of the usual one when the plan is empty, the
/// counts of what will change, and whether there is anything to write.
pub(crate) fn words(view: &View) -> (Option<String>, String, bool) {
    let (adds, removes) = (view.adds.len(), view.removes.len());
    let dot = view.manner.marks.mark(Mark::Dot);
    if adds + removes == NOTHING {
        let nothing = Some(NOTHING_CHANGES.to_string());
        return (nothing, String::new(), false);
    }
    (
        None,
        format!("{adds} to add {dot} {removes} to remove"),
        true,
    )
}

/// Draws the plan as it will be carried out.
pub(crate) fn reviewing(view: &View, body: Rect, frame: &mut Frame) {
    let named = |mark: &'static str| move |name: &String| format!("{mark} {name}");
    let marks = view.manner.marks;
    let mut lines = vec![format!("In {}", view.folder), String::new()];
    lines.extend(view.adds.iter().map(named(marks.mark(Mark::Added))));
    lines.extend(view.removes.iter().map(named(marks.mark(Mark::Removed))));
    lines.push(String::new());
    lines.push(NOTHING_ELSE.to_string());
    let lines: Vec<Line> = lines.into_iter().map(Line::from).collect();
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), body);
}

/// Draws what is said while Bambu Studio is still open.
pub(crate) fn waiting(_view: &View, body: Rect, frame: &mut Frame) {
    frame.render_widget(Paragraph::new(CHECKING), body);
}
