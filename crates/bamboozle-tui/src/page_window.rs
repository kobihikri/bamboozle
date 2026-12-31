//! Where the list and the details stand, by how wide and tall the room is.

use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::widgets::Borders;

/// The shares of the list and the details, even.
const EVEN: [Constraint; 2] = [Constraint::Fill(1), Constraint::Fill(1)];

/// The room of the list, and the room of the details with the edge that
/// parts them, when there is any for them.
pub(crate) struct Panes {
    pub(crate) list: Rect,
    pub(crate) side: Option<(Rect, Borders)>,
}

/// Lays the two out side by side.
pub(crate) fn panes(room: Rect, _tall: impl Fn(u16) -> u16) -> Panes {
    let [list, side] = Layout::horizontal(EVEN).areas(room);
    let side = Some((side, Borders::LEFT));
    Panes { list, side }
}
