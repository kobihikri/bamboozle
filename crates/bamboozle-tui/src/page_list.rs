//! The list of a page: ratatui's own list, which keeps the row under the
//! cursor in view, and a scrollbar when it is longer than its room.

use bamboozle_run::{Glyphs, Mark};
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::{
    HighlightSpacing, List, ListItem, ListState, Paragraph, Scrollbar, ScrollbarOrientation,
    ScrollbarState, Wrap,
};
use ratatui::Frame;

use crate::chrome::{bold, tint};
use crate::item::Item;
use crate::page::Page;
use crate::wrapped::wrapped;

/// The cells the cursor's mark takes with the gap after it.
const CURSOR: usize = 2;
/// The cells kept at the right edge for the scrollbar.
const BAR: u16 = 1;
/// How many rows stay in sight above and below the cursor.
const IN_SIGHT: usize = 1;

/// Draws the rows, or what is said when there are none.
pub(crate) fn listed(page: &Page, place: (&mut ListState, Rect), frame: &mut Frame) {
    let (list, area) = place;
    if page.items.is_empty() {
        let said = Paragraph::new(page.empty.clone()).wrap(Wrap { trim: true });
        return frame.render_widget(said, area);
    }
    let room = Rect {
        width: area.width.saturating_sub(BAR),
        ..area
    };
    list.select(Some(page.cursor));
    frame.render_stateful_widget(rows(page, room), room, list);
    if page.items.len() > usize::from(area.height) {
        scrolled(page, area, frame);
    }
}

/// The rows as ratatui's list, the cursor's one marked and bold.
fn rows(page: &Page, room: Rect) -> List<'static> {
    let wide = usize::from(room.width).saturating_sub(CURSOR);
    let rows = page.items.iter().map(|item| row(item, page, wide));
    List::new(rows.collect::<Vec<ListItem>>())
        .highlight_symbol(before(page, Mark::Here))
        .highlight_spacing(HighlightSpacing::Always)
        .highlight_style(bold().patch(tint(page.manner)))
        .scroll_padding(IN_SIGHT)
}

/// A mark with the gap after it.
fn before(page: &Page, mark: Mark) -> String {
    [page.manner.marks.mark(mark), " "].concat()
}

/// One row: its mark and name, and its note at the right edge when both have
/// room. A name too long for the row goes on below.
fn row(item: &Item, page: &Page, wide: usize) -> ListItem<'static> {
    let mark = item.mark.map(|mark| before(page, mark));
    let name = [mark.unwrap_or_default(), item.name.clone()].concat();
    let room = wide.saturating_sub(item.note.chars().count());
    let lines = if name.chars().count() < room {
        vec![format!("{name:<room$}{}", item.note)]
    } else {
        wrapped(&name, wide)
    };
    let lines: Vec<Line> = lines.into_iter().map(Line::from).collect();
    let style = [Style::new(), bold()][usize::from(item.heading)];
    ListItem::new(lines).style(style)
}

/// Where in the list the cursor is, at the right edge.
fn scrolled(page: &Page, area: Rect, frame: &mut Frame) {
    let bar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
        .begin_symbol(None)
        .end_symbol(None)
        .track_symbol(None)
        .thumb_symbol(page.manner.marks.mark(Mark::Filled));
    let mut at = ScrollbarState::new(page.items.len()).position(page.cursor);
    frame.render_stateful_widget(bar, area, &mut at);
}
