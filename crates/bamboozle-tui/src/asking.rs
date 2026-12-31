//! Asking: one question, and a row for each answer with what it means.

use bamboozle_run::{Glyphs, Mark, State};
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::view::View;

const NOT_HERE: &str = " ";
const NAME_WIDTH: usize = 30;

/// Draws a row for each answer, the cursor's one marked. What an answer
/// means is left out where the row has no room for it whole.
pub(crate) fn asking(view: &View, body: Rect, frame: &mut Frame) {
    let wide = usize::from(body.width);
    let (_, here) = view.cursor;
    let rows = view.asked.answers.iter().enumerate();
    let lines = rows.map(|(place, (name, means))| {
        let cursor = [NOT_HERE, view.manner.marks.mark(Mark::Here)][usize::from(place == here)];
        let whole = format!("{cursor} {name:<NAME_WIDTH$} {means}");
        let fits = whole.chars().count() <= wide;
        let bare = format!("{cursor} {name}");
        Line::from([bare, whole][usize::from(fits)].clone())
    });
    frame.render_widget(Paragraph::new(lines.collect::<Vec<_>>()), body);
}

/// The step a question is, in place of the state's usual one.
pub(crate) fn step<'a>(view: &'a View, usual: &'a str) -> &'a str {
    let own = Some(view.asked.step.as_str());
    let own = own.filter(|step| view.state == State::Asking && !step.is_empty());
    own.unwrap_or(usual)
}

/// The question, when one is put.
pub(crate) fn question(view: &View) -> Option<String> {
    let question = &view.asked.question;
    (!question.is_empty()).then(|| question.clone())
}
