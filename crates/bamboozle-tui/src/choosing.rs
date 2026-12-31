//! Choosing: families as headings with counts, their filaments as rows that
//! tick, nozzle sizes on a ticked row, and the list narrowed by what is typed.

use bamboozle_run::{Glyphs, Mark};
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::family::Family;
use crate::left_out::left_out;
use crate::marks::Marks;
use crate::row::Row;
use crate::small::{tightness, NO_UNTICKED};
use crate::view::View;

const NOT_HERE: &str = " ";
/// The nozzle size, in millimetres, that is on until the person picks another.
const USUAL: f32 = 0.4;
const NAME_WIDTH: usize = 28;
const HEADING_INDENT: usize = 2;
const LAST_ROW: usize = 1;
const NO_SCROLL: u16 = 0;
const NOTHING: usize = 0;
/// What the sentence begins with while the person finds a filament.
const FIND: &str = "Find: ";
/// What stands on the row of a filament that is there already.
const THERE: &str = "added before";

/// The question, with the vendor and the printer in it; or, while the
/// person finds a filament, what they typed so far; or, once they went on,
/// how much of what they ticked came.
pub(crate) fn question(view: &View) -> Option<String> {
    let (vendor, printer) = (&view.vendor, &view.printer);
    let on = [format!(" on your {printer}"), String::new()];
    let on = &on[usize::from(printer.is_empty())];
    let adding = format!("Which {vendor} filaments do you want{on}?");
    let asked = removal(view).unwrap_or(adding);
    let count = |(came, all)| format!("Getting what you ticked: {came} of {all}.");
    let getting = view.getting.map(count);
    let finding = view.find.as_ref().map(|typed| format!("{FIND}{typed}"));
    getting
        .or(finding)
        .or((!vendor.is_empty()).then_some(asked))
}

/// The question while removing: which to remove, or that there are none.
fn removal(view: &View) -> Option<String> {
    let none = format!("I have added no {} filaments here.", view.vendor);
    let which = format!("Which {} filaments shall I remove?", view.vendor);
    let asked = [which, none][usize::from(view.families.is_empty())].clone();
    view.removing.then_some(asked)
}

/// What the ticks would change, or nothing when they change nothing.
pub(crate) fn changes(view: &View) -> String {
    let rows = || view.families.iter().flat_map(|family| family.rows.iter());
    let adding = rows().filter(|row| wanted(row) && !row.installed).count();
    let goes = |row: &&Row| row.installed && wanted(row) == view.removing;
    let removing = rows().filter(goes).count();
    let dot = view.manner.marks.mark(Mark::Dot);
    let told = format!("{adding} to add {dot} {removing} to remove");
    let any = adding + removing != NOTHING;
    any.then_some(told).into_iter().collect()
}

/// Draws the list, scrolled so the cursor's row is in view, and who
/// was left out below it.
pub(crate) fn choosing(view: &View, body: Rect, frame: &mut Frame) {
    let body = left_out(view, body, frame);
    let roomy = tightness(frame.area().width) < NO_UNTICKED;
    let room = (usize::from(body.width), roomy);
    let entries: Vec<(String, bool)> = (view.families.iter().enumerate())
        .flat_map(|numbered| group(view, numbered, room))
        .collect();
    let at = entries.iter().position(|(_, here)| *here);
    let below = (at.unwrap_or_default() + LAST_ROW).saturating_sub(usize::from(body.height));
    let scroll = u16::try_from(below).unwrap_or(u16::MAX);
    let lines: Vec<Line> = entries.into_iter().map(|entry| entry.0.into()).collect();
    frame.render_widget(Paragraph::new(lines).scroll((scroll, NO_SCROLL)), body);
}

/// One family's heading and the rows of it that show, each with whether the
/// cursor is on it; nothing when a search leaves the family empty.
fn group(view: &View, numbered: (usize, &Family), room: (usize, bool)) -> Vec<(String, bool)> {
    let (place, family) = numbered;
    let rows: Vec<(String, bool)> = (family.rows.iter().enumerate())
        .filter(|(_, row)| shown(view, family, row))
        .map(|(number, row)| {
            line(
                (row, view.removing),
                view.cursor == (place, number),
                (room.1, view.manner.marks),
            )
        })
        .collect();
    if rows.is_empty() && view.find.is_some() {
        return Vec::new();
    }
    let title = heading(family, room.0);
    let mut all = vec![(title, false)];
    all.extend(rows);
    all
}

/// Whether a row shows: while finding, when it matches what was typed;
/// otherwise when its family is open.
fn shown(view: &View, family: &Family, row: &Row) -> bool {
    match &view.find {
        Some(typed) => row.name.to_lowercase().contains(&typed.to_lowercase()),
        None => family.open,
    }
}

/// Whether the filament is wanted: what the person said, or, until they
/// say, whether it is installed.
fn wanted(row: &Row) -> bool {
    row.ticked.unwrap_or(row.installed)
}

fn heading(family: &Family, width: usize) -> String {
    let ticked = family.rows.iter().filter(|row| wanted(row)).count();
    let count = format!("{ticked} of {}", family.rows.len());
    let room = width.saturating_sub(count.len() + HEADING_INDENT);
    let name = &family.name;
    format!("{NOT_HERE}{NOT_HERE}{name:<room$}{count}")
}

fn line(shown: (&Row, bool), here: bool, room: (bool, Marks)) -> (String, bool) {
    let (row, removing) = shown;
    let cursor = if here {
        room.1.mark(Mark::Here)
    } else {
        NOT_HERE
    };
    let (tick, name) = (mark(wanted(row), room.1), &row.name);
    let there = ["", THERE][usize::from(row.installed)];
    let sizes = [format!("{}  {there}", sizes(row, room)), String::new()];
    let sizes = sizes[usize::from(removing)].trim_end();
    (format!("{cursor} {tick} {name:<NAME_WIDTH$}{sizes}"), here)
}

/// The nozzle sizes of a wanted row, the usual one on until another is
/// picked; a row not wanted shows none.
/// In a list narrower than the roomy one, the sizes that are off go too.
fn sizes(row: &Row, room: (bool, Marks)) -> String {
    let (roomy, marks) = room;
    let usual = |size: &String| row.picked.is_empty() && size.parse() == Ok(USUAL);
    let on = |size: &String| row.picked.contains(size) || usual(size);
    let each = |size: &String| format!("{} {size}", mark(on(size), marks));
    let published = row.nozzles.iter().filter(|_| wanted(row));
    let published = published.filter(|size| roomy || on(size));
    let all: Vec<String> = published.map(each).collect();
    all.join("  ")
}

fn mark(on: bool, marks: Marks) -> &'static str {
    if on {
        marks.mark(Mark::Ticked)
    } else {
        marks.mark(Mark::Unticked)
    }
}
