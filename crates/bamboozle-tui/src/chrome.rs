//! What every state shows: the wordmark and the step, one sentence, one
//! rule, and at most four keys.

use bamboozle_run::{Glyphs, Mark, State};
use ratatui::layout::{Alignment, Constraint, Layout, Margin, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Paragraph, Wrap};
use ratatui::Frame;

use crate::asking::{keys, step};
use crate::manner::Manner;
use crate::marks::Marks;
use crate::small::{tightness, NO_MARGIN};
use crate::view::View;

/// What the header says after the wordmark under a dry run.
const DRY_RUN: &str = "(dry run, nothing is written)";

const WORDMARK: &str = "bamboozle";
pub(crate) const SPACE: &str = " ";
pub(crate) const BETWEEN_KEYS: usize = 2;
const SIDE: u16 = 2;
const NONE: u16 = 0;
const ONE_ROW: Constraint = Constraint::Length(1);
const THE_REST: Constraint = Constraint::Min(NONE);
/// The header, a gap, the sentence, a gap, the state's own part, the rule, the keys.
const ROW_COUNT: usize = 7;
const ONE: u16 = 1;
/// The widest the column gets, however wide the window.
const WIDEST: u16 = 76;

const LOOK: &str = "Look";
const CHOOSE: &str = "Choose 3 of 5";
const REVIEW: &str = "Review 4 of 5";
const WORK: &str = "Work 5 of 5";
const RESULT: &str = "Result";
const START: &str = "Start 1 of 5";
const LOOKING: &str = "Let me look around...";
const UPDATING: &str = "Updating Bambu Studio. You can leave this running.";
/// The one key that writes; offered only while there is something to write.
const GO_AHEAD: &str = "enter go ahead";
pub(crate) const QUIT: &str = "q quit";
pub(crate) const BACK: &str = "esc back";
const DETAILS: &str = "d details";
const RETRY: &str = "r retry";

/// For each state: its step, its one sentence, and its keys.
const PAGES: &[(State, &str, &str, &[&str])] = &[
    (State::Starting, LOOK, LOOKING, &[QUIT]),
    (
        State::Asking,
        START,
        "What shall we do today?",
        &["enter choose", BACK, QUIT],
    ),
    (State::Looking, LOOK, LOOKING, &[QUIT]),
    (
        State::Choosing,
        CHOOSE,
        "Which filaments do you want?",
        &["space tick", "enter review", "/ find", QUIT],
    ),
    (
        State::Reviewing,
        REVIEW,
        "Here is what I will do.",
        &[GO_AHEAD, BACK, QUIT],
    ),
    (
        State::WaitingForStudio,
        REVIEW,
        "Please close Bambu Studio and I will carry on.",
        &[BACK, QUIT],
    ),
    (State::Applying, WORK, UPDATING, &["esc stop"]),
    (State::Verifying, WORK, "Checking the result.", &[DETAILS]),
    (State::Done, RESULT, "Done.", &[DETAILS, QUIT]),
    (
        State::PartlyDone,
        RESULT,
        "Some things did not work.",
        &[RETRY, DETAILS, QUIT],
    ),
    (
        State::Failed,
        RESULT,
        "I could not get started.",
        &[RETRY, QUIT],
    ),
    (State::Left, RESULT, "Nothing was changed.", &[QUIT]),
];

/// The page of a state. Every state has one; the first stands in otherwise.
fn page(state: State) -> &'static (State, &'static str, &'static str, &'static [&'static str]) {
    let own = PAGES.iter().find(|page| page.0 == state);
    own.unwrap_or(&PAGES[usize::MIN])
}

/// Draws the frame every state shares, laid out from the frame's own size.
/// It answers the area left for the state's own part.
/// `own` is the state's own sentence, when it has one, what will change,
/// and whether there is something to write.
pub(crate) fn chrome(view: &View, own: (Option<String>, String, bool), frame: &mut Frame) -> Rect {
    let (asked, change, writes) = own;
    let (marks, tint) = (view.manner.marks, tint(view.manner));
    let (_, usual, says, known) = page(view.state);
    let (step, keys) = (step(view, usual), keys(view, known));
    let (column, says) = (column(frame), asked.unwrap_or(says.to_string()));
    let rows = rows(&says, column.width);
    let [header, _, sentence, _, body, rule, footer] = Layout::vertical(rows).areas(column);
    frame.render_widget(Paragraph::new(wordmark(view.manner)).style(tint), header);
    frame.render_widget(right(step_of(step, marks)).style(tint), header);
    frame.render_widget(asking(says), sentence);
    frame.render_widget(Paragraph::new(change), footer);
    frame.render_widget(Paragraph::new(ruled(rule, marks)), rule);
    frame.render_widget(right(offered(view, keys, writes)), footer);
    body
}

/// The keys a state offers, without the one that writes when nothing would
/// be written, nor going back from the first question.
fn offered(view: &View, keys: &[&str], writes: bool) -> String {
    let first = view.state == State::Asking && !view.asked.back;
    let heard = keys.iter().filter(|key| !first || **key != BACK);
    let kept = heard.filter(|key| writes || **key != GO_AHEAD);
    let kept: Vec<&str> = kept.copied().collect();
    kept.join(&SPACE.repeat(BETWEEN_KEYS))
}

/// The one column: the window inside its margins, which go when the window
/// is narrow, and never wider than the widest column.
fn column(frame: &Frame) -> Rect {
    let window = frame.area();
    let keeps = tightness(window.width) < NO_MARGIN;
    let side = [SIDE].into_iter().filter(|_| keeps).sum();
    let inner = window.inner(Margin::new(side, NONE));
    Rect {
        width: inner.width.min(WIDEST),
        ..inner
    }
}

/// The rows of the column, the sentence as tall as its words need.
fn rows(says: &str, wide: u16) -> [Constraint; ROW_COUNT] {
    let long = u16::try_from(says.chars().count()).unwrap_or(u16::MAX);
    let tall = long.div_ceil(wide.max(ONE)).max(ONE);
    let sentence = Constraint::Length(tall);
    [
        ONE_ROW, ONE_ROW, sentence, ONE_ROW, THE_REST, ONE_ROW, ONE_ROW,
    ]
}

/// The sentence: the only bold text, wrapped where the column ends.
fn asking(says: String) -> Paragraph<'static> {
    Paragraph::new(says).style(bold()).wrap(Wrap { trim: true })
}

pub(crate) fn right(text: String) -> Paragraph<'static> {
    Paragraph::new(text).alignment(Alignment::Right)
}

pub(crate) fn bold() -> Style {
    Style::new().add_modifier(Modifier::BOLD)
}

/// The colour of the wordmark and the step, or none when the run goes
/// without colour.
pub(crate) fn tint(manner: Manner) -> Style {
    if manner.plain {
        return Style::new();
    }
    Style::new().fg(Color::Cyan)
}

/// The wordmark, which under a dry run says that nothing is written.
pub(crate) fn wordmark(manner: Manner) -> String {
    if manner.dry_run {
        return format!("{WORDMARK} {DRY_RUN}");
    }
    WORDMARK.to_string()
}

/// The step's name and, when it is one of the numbered steps, which.
fn step_of(step: &str, marks: Marks) -> String {
    let Some((name, which)) = step.split_once(SPACE) else {
        return step.to_string();
    };
    format!("{name} {} {which}", marks.mark(Mark::Dot))
}

fn ruled(across: Rect, marks: Marks) -> String {
    let rule = marks.mark(Mark::Rule);
    rule.repeat(usize::from(across.width))
}
