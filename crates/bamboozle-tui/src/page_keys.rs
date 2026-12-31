//! The last row of a page: what is selected at the left, the keys at the
//! right, and as many of them as have room.

use ratatui::layout::Rect;
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::chrome::{right, BETWEEN_KEYS, SPACE};
use crate::page::Page;

/// The keys that show whatever the room: back, help and out.
const KEPT: usize = 3;
/// The one that goes next stands right before them.
const LAST: usize = 1;

/// Draws the status and the keys. The least needed go first when there is no
/// room for all.
pub(crate) fn keys(page: &Page, area: Rect, frame: &mut Frame) {
    let between = SPACE.repeat(BETWEEN_KEYS);
    let taken = page.status.chars().count() + BETWEEN_KEYS;
    let room = usize::from(area.width).saturating_sub(taken);
    let mut keys = page.keys.clone();
    while keys.join(&between).chars().count() > room && keys.len() > KEPT {
        keys.remove(keys.len() - KEPT - LAST);
    }
    frame.render_widget(Paragraph::new(page.status.clone()), area);
    frame.render_widget(right(keys.join(&between)), area);
}
