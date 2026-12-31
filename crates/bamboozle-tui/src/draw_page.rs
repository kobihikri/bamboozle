//! A page: one frame that never moves. The context and the path above, the
//! list and the details between two rules, the keys below. It is laid out
//! afresh from the frame's own size: rows of one cell for the frame, and
//! what grows shares the rest.

use bamboozle_run::{Glyphs, Mark};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::widgets::{Block, Borders, ListState, Paragraph};
use ratatui::Frame;

use crate::chrome::{right, tint, wordmark};
use crate::page::Page;
use crate::page_details::{details, tall};
use crate::page_keys::keys;
use crate::page_list::listed;
use crate::page_window::{panes, Panes};
use crate::small::{ask, too_small};

const ONE_ROW: Constraint = Constraint::Length(1);
const THE_REST: Constraint = Constraint::Fill(1);
/// The places a shortened path always keeps: the first, and with it the last.
const FIRST: usize = 1;
const ENDS: usize = 2;

/// Draws a page onto a frame of any size, whole, reading the size from the
/// frame; `list` keeps how far the list was scrolled between frames.
/// Contract: docs/contracts/pages.md
pub fn draw_page(page: &Page, list: &mut ListState, frame: &mut Frame) {
    if too_small(frame) {
        return ask(frame);
    }
    let rows = Layout::vertical([ONE_ROW, ONE_ROW, THE_REST, ONE_ROW]);
    let [context, path, body, foot] = rows.areas(frame.area());
    let name = Paragraph::new(wordmark(page.manner)).style(tint(page.manner));
    frame.render_widget(name, context);
    frame.render_widget(right(page.context.clone()), context);
    frame.render_widget(way(page, path.width), path);
    let ruled = ruled(page, Borders::TOP | Borders::BOTTOM);
    let inner = ruled.inner(body);
    frame.render_widget(ruled, body);
    filled(page, (list, inner), frame);
    keys(page, foot, frame);
}

/// The list and the details, as the room left between the rules lays them.
fn filled(page: &Page, place: (&mut ListState, Rect), frame: &mut Frame) {
    let (list, inner) = place;
    let Panes { list: left, side } = panes(inner, |wide| tall(page, wide));
    listed(page, (list, left), frame);
    if let Some((area, edge)) = side {
        let pane = ruled(page, edge);
        let told = pane.inner(area);
        frame.render_widget(pane, area);
        details(page, told, frame);
    }
}

/// A block whose edges are drawn with the page's own marks.
fn ruled(page: &Page, edges: Borders) -> Block<'static> {
    Block::new()
        .borders(edges)
        .border_set(page.manner.marks.edges())
}

/// The path from Home; when it has no room, what stands between its first
/// place and its last ones goes, and a mark says so.
fn way(page: &Page, wide: u16) -> Paragraph<'static> {
    let marks = page.manner.marks;
    let between = format!(" {} ", marks.mark(Mark::Here));
    let gap = [marks.mark(Mark::Working).to_string()];
    let first = page.path.iter().take(FIRST);
    let without = |gone: usize| {
        let cut = gap.iter().take(gone);
        let rest = page.path.iter().skip(FIRST + gone);
        let kept: Vec<String> = first
            .clone()
            .chain(cut.take(FIRST))
            .chain(rest)
            .cloned()
            .collect();
        kept.join(&between)
    };
    let most = page.path.len().saturating_sub(ENDS);
    let fits = |path: &String| path.chars().count() <= usize::from(wide);
    let whole = (usize::MIN..most).map(without).find(fits);
    Paragraph::new(whole.unwrap_or_else(|| without(most)))
}
