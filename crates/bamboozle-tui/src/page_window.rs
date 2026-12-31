//! Where the list and the details stand, by how wide and tall the room is.

use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::widgets::Borders;

/// The narrowest window the two stand side by side in, and the narrowest in
/// which the details take the greater part.
const BESIDE: u16 = 76;
const WIDE: u16 = 100;
/// The fewest rows between the rules that hold the details below the list,
/// and the rows the list keeps then.
const BELOW: u16 = 15;
const LIST_KEEPS: u16 = 6;
const EDGE: u16 = 1;
/// The shares of the list and the details, even and in a wide window.
const EVEN: [Constraint; 2] = [Constraint::Fill(1), Constraint::Fill(1)];
const DETAILED: [Constraint; 2] = [Constraint::Fill(2), Constraint::Fill(3)];

/// The room of the list, and the room of the details with the edge that
/// parts them, when there is any for them.
pub(crate) struct Panes {
    pub(crate) list: Rect,
    pub(crate) side: Option<(Rect, Borders)>,
}

/// Lays the two out; `tall` answers how many rows the details need at a
/// width, so that below the list they take no more.
pub(crate) fn panes(room: Rect, tall: impl Fn(u16) -> u16) -> Panes {
    if room.width >= BESIDE {
        let shares = [EVEN, DETAILED][usize::from(room.width >= WIDE)];
        let [list, side] = Layout::horizontal(shares).areas(room);
        let side = Some((side, Borders::LEFT));
        return Panes { list, side };
    }
    if room.height < BELOW {
        return Panes {
            list: room,
            side: None,
        };
    }
    let needs = Constraint::Max(tall(room.width) + EDGE);
    let [list, side] = Layout::vertical([Constraint::Min(LIST_KEEPS), needs]).areas(room);
    let side = Some((side, Borders::TOP));
    Panes { list, side }
}
