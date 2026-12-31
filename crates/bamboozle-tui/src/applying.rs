//! The work: one bar for the whole plan, and one line a change with how it
//! stands, its bytes and its time at the right edge. Linear in the changes.

use bamboozle_run::{Glyphs, Mark, State};
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::looking::size;
use crate::manner::Manner;
use crate::stands::Stands;
use crate::view::View;
use crate::work::Work;
use crate::wrapped::wrapped;

const BAR_WIDTH: usize = 30;
const ONE: usize = 1;
/// How wide each figure of a line is: how it stands, its bytes, its time.
const WORD: usize = 16;
const SIZE: usize = 8;
const TIME: usize = 9;
/// How far in from the edge a reason stands, below the name.
const INDENT: usize = 2;
/// What ends a result that has no room for every line.
const CUT: &str = "and more; every record is under d";
/// The mark of each way a change stands, in that order.
const MARKS: [Mark; 6] = [
    Mark::Open,
    Mark::Here,
    Mark::Here,
    Mark::Chosen,
    Mark::Failed,
    Mark::Open,
];
/// The word of each way a change stands, in the same order, and last the
/// one for a change that was made by removing.
const WORDS: &str = "waiting|downloading|writing|added|failed|not tried|removed";
const BETWEEN_WORDS: char = '|';
/// What stands before what a dry run did not do.
const WOULD: &str = "would be ";

/// Draws how far the plan has come and each change of it.
pub(crate) fn applying(view: &View, body: Rect, frame: &mut Frame) {
    let lines = working(view, (usize::from(body.width), usize::from(body.height)));
    let lines: Vec<Line> = lines.into_iter().map(Line::from).collect();
    frame.render_widget(Paragraph::new(lines), body);
}

/// The bar and the lines of the changes in this many columns and rows: the
/// one in hand in view while working, the failed ones first afterwards. A
/// blank row stands below the bar when there is room for it.
pub(crate) fn working(view: &View, size: (usize, usize)) -> Vec<String> {
    let (wide, tall) = size;
    let works = view.state == State::Applying;
    let mut order: Vec<&Work> = view.work.iter().collect();
    order.sort_by_key(|work| !works && work.stands != Stands::Failed);
    let told = |work: &Work| {
        let busy = busy(work);
        let lines = told(work, wide, view.manner);
        lines.into_iter().map(move |line| (line, busy))
    };
    let all: Vec<(String, bool)> = order.into_iter().flat_map(told).collect();
    let room = tall.saturating_sub(ONE);
    let apart = usize::from(all.len() < room);
    let mut lines = vec![bar(view)];
    lines.extend(vec![String::new(); apart]);
    lines.extend(seen(all, room - apart, works));
    lines
}

/// The lines that show in this many rows; a cut of the result is said.
fn seen(all: Vec<(String, bool)>, room: usize, works: bool) -> Vec<String> {
    let here = all.iter().rposition(|(_, busy)| *busy).unwrap_or_default();
    let above = (here + ONE).saturating_sub(room);
    let cut = !works && all.len() > room;
    let kept = room.saturating_sub(usize::from(cut));
    let lines = all.into_iter().map(|(line, _)| line);
    let lines = lines.skip(above).take(kept);
    lines.chain(cut.then(|| CUT.to_string())).collect()
}

/// Whether a change is the one in hand.
fn busy(work: &Work) -> bool {
    matches!(work.stands, Stands::Getting | Stands::Writing)
}

/// The share of the planned changes that were tried, as a bar and a count.
fn bar(view: &View) -> String {
    let (planned, marks) = (view.work.len(), view.manner.marks);
    let tried = |work: &&Work| matches!(work.stands, Stands::Done | Stands::Failed);
    let tried = view.work.iter().filter(tried).count();
    let filled = (tried * BAR_WIDTH).checked_div(planned).unwrap_or_default();
    let (full, rest) = (
        marks.mark(Mark::Filled).repeat(filled),
        marks.mark(Mark::Empty).repeat(BAR_WIDTH - filled),
    );
    format!("{full}{rest}  {tried} of {planned}")
}

/// One change: its name at the left and its figures at the right edge, on a
/// line of their own when both have no room, then why it failed.
fn told(work: &Work, wide: usize, manner: Manner) -> Vec<String> {
    let mark = MARKS[work.stands as usize];
    let (name, figures) = (
        format!("{} {}", manner.marks.mark(mark), work.name),
        figures(work, manner),
    );
    let room = wide.saturating_sub(figures.chars().count());
    let mut lines = wrapped(&name, wide);
    if name.chars().count() < room {
        lines = vec![format!("{name:<room$}{figures}")];
    } else {
        lines.push(format!("{figures:>wide$}"));
    }
    let reason = Some(&work.reason).filter(|reason| !reason.is_empty());
    let why = reason.map(|why| wrapped(why, wide.saturating_sub(INDENT)));
    let why = why.into_iter().flatten();
    lines.extend(why.map(|line| format!("{:INDENT$}{line}", "")));
    lines
}

/// How a change stands, with its bytes and time once it has any.
fn figures(work: &Work, manner: Manner) -> String {
    let word = word(work, manner);
    let told = usize::from(work.bytes + work.millis > u64::MIN);
    let size = [String::new(), size(work.bytes)][told].clone();
    let time = [String::new(), format!("{} ms", work.millis)][told].clone();
    format!("{word:<WORD$}{size:>SIZE$}{time:>TIME$}")
}

/// The word for how a change stands; one in hand goes on.
fn word(work: &Work, manner: Manner) -> String {
    let mut words = WORDS.split(BETWEEN_WORDS);
    let done = words.clone().next_back().filter(|_| work.removes);
    let word = words.nth(work.stands as usize).unwrap_or_default();
    let would = [String::new(), WOULD.to_string()][usize::from(manner.dry_run)].clone();
    match work.stands {
        Stands::Done => would + done.unwrap_or(word),
        Stands::Getting | Stands::Writing => [word, manner.marks.mark(Mark::Working)].concat(),
        _ => word.to_string(),
    }
}
