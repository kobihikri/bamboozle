//! Asking: one question, and a row for each answer with what it means.

use bamboozle_run::{Brought, Glyphs, Mark, State};
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Wrap};
use ratatui::Frame;

use crate::chrome::{BACK, QUIT};
use crate::view::View;

const NOT_HERE: &str = " ";
const NAME_WIDTH: usize = 30;
/// What stands above the file to bring, its page and its folder.
const PLACES: [&str; 3] = ["The file:", "From this page:", "Into this folder:"];
/// The keys while the person is told which file to bring.
const LOOKING_KEYS: &[&str] = &["enter look for it", BACK, QUIT];

/// Draws a row for each answer, the cursor's one marked. What an answer
/// means is left out where the row has no room for it whole.
pub(crate) fn asking(view: &View, body: Rect, frame: &mut Frame) {
    if let Some(brought) = &view.asked.brought {
        return pointing(brought, body, frame);
    }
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

/// Draws the file to bring, its page and its folder, each whole on as many
/// rows as it needs.
fn pointing(brought: &Brought, body: Rect, frame: &mut Frame) {
    let places = [&brought.file, &brought.page, &brought.folder];
    let named = PLACES.iter().zip(places);
    let lines = named.flat_map(|(name, place)| [Line::from(*name), Line::from(place.as_str())]);
    let lines: Vec<Line> = lines.collect();
    let whole = Paragraph::new(lines).wrap(Wrap { trim: true });
    frame.render_widget(whole, body);
}

/// The keys a question offers, in place of the state's usual ones.
pub(crate) fn keys<'a>(view: &View, usual: &'a [&'a str]) -> &'a [&'a str] {
    let pointing = view.state == State::Asking && view.asked.brought.is_some();
    [usual, LOOKING_KEYS][usize::from(pointing)]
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
