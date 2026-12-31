//! The details of a page: a title, and what stands at each name below it.

use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::chrome::bold;
use crate::page::Page;
use crate::wrapped::wrapped;

/// The cells between a name and what stands at it.
const GAP: usize = 2;
/// The cells before every line, off the edge of the pane.
const INSET: usize = 1;

/// Draws what the row under the cursor is.
pub(crate) fn details(page: &Page, area: Rect, frame: &mut Frame) {
    let lines = lines(page, usize::from(area.width));
    let mut lines: Vec<Line> = lines.into_iter().map(Line::from).collect();
    if let Some(title) = lines.first_mut() {
        title.style = bold();
    }
    frame.render_widget(Paragraph::new(lines), area);
}

/// How many rows the details need at this width.
pub(crate) fn tall(page: &Page, wide: u16) -> u16 {
    let lines = lines(page, usize::from(wide));
    u16::try_from(lines.len()).unwrap_or(u16::MAX)
}

/// Every line at this width: the names in a column of their own, and what
/// stands at each wrapped beside it.
fn lines(page: &Page, wide: usize) -> Vec<String> {
    let names = page.details.iter().map(|(name, _)| name.chars().count());
    let column = names.max().unwrap_or_default() + GAP;
    let line = |(name, what): &(String, String)| {
        let from = column * usize::from(!name.is_empty());
        let said = wrapped(what, wide.saturating_sub(from + INSET));
        let heads = [name.as_str(), ""];
        let said = said.into_iter().enumerate();
        let said = said.map(move |(place, words)| {
            let head = heads[usize::from(place > usize::MIN)];
            format!(" {head:<from$}{words}")
        });
        said.collect::<Vec<String>>()
    };
    page.details.iter().flat_map(line).collect()
}
