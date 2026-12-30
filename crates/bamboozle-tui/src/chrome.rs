//! What every state shows: the wordmark and the step, one sentence, one
//! rule, and at most four keys.

use bamboozle_run::State;
use ratatui::layout::{Alignment, Constraint, Layout, Margin, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

const WORDMARK: &str = "bamboozle";
const RULE: &str = "─";
const SPACE: &str = " ";
const BETWEEN_KEYS: usize = 2;
const SIDE: u16 = 2;
const NONE: u16 = 0;
const ONE_ROW: Constraint = Constraint::Length(1);
const THE_REST: Constraint = Constraint::Min(NONE);
const ROWS: [Constraint; 6] = [ONE_ROW, ONE_ROW, ONE_ROW, THE_REST, ONE_ROW, ONE_ROW];

const LOOK: &str = "Look · 1 of 4";
const CHOOSE: &str = "Choose · 2 of 4";
const REVIEW: &str = "Review · 3 of 4";
const APPLY: &str = "Apply · 4 of 4";
const RESULT: &str = "Result";
const LOOKING: &str = "Let me look around...";
const UPDATING: &str = "Updating Bambu Studio. You can leave this running.";
/// The one key that writes; offered only while there is something to write.
const GO_AHEAD: &str = "enter go ahead";
const QUIT: &str = "q quit";
const BACK: &str = "esc back";
const DETAILS: &str = "d details";
const RETRY: &str = "r retry";

/// For each state: its step, its one sentence, and its keys.
const PAGES: &[(State, &str, &str, &[&str])] = &[
    (State::Starting, LOOK, LOOKING, &[QUIT]),
    (State::Looking, LOOK, LOOKING, &[QUIT]),
    (
        State::Choosing,
        CHOOSE,
        "Which filaments do you want?",
        &["space tick", "enter review", "/ find", "? keys"],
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
    (State::Applying, APPLY, UPDATING, &[DETAILS, "esc stop"]),
    (State::Verifying, APPLY, "Checking the result.", &[DETAILS]),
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

/// Draws the frame every state shares, laid out from the frame's own size.
/// It answers the area left for the state's own part.
/// `own` is the state's own sentence, when it has one, what will change,
/// and whether there is something to write.
pub(crate) fn chrome(state: State, own: (Option<String>, String, bool), frame: &mut Frame) -> Rect {
    let (asked, change, writes) = own;
    let Some((_, step, says, keys)) = PAGES.iter().find(|page| page.0 == state) else {
        return Rect::default();
    };
    let column = frame.area().inner(Margin::new(SIDE, NONE));
    let [header, _, sentence, body, rule, footer] = Layout::vertical(ROWS).areas(column);
    frame.render_widget(Paragraph::new(WORDMARK), header);
    frame.render_widget(right(step.to_string()), header);
    let says = asked.unwrap_or(says.to_string());
    frame.render_widget(Paragraph::new(says).style(bold()), sentence);
    frame.render_widget(Paragraph::new(change), footer);
    frame.render_widget(Paragraph::new(ruled(rule)), rule);
    frame.render_widget(right(offered(keys, writes)), footer);
    body
}

/// The keys a state offers, without the one that writes when nothing would
/// be written.
fn offered(keys: &[&str], writes: bool) -> String {
    let kept = keys.iter().filter(|key| writes || **key != GO_AHEAD);
    let kept: Vec<&str> = kept.copied().collect();
    kept.join(&SPACE.repeat(BETWEEN_KEYS))
}

fn right(text: String) -> Paragraph<'static> {
    Paragraph::new(text).alignment(Alignment::Right)
}

fn bold() -> Style {
    Style::new().add_modifier(Modifier::BOLD)
}

fn ruled(across: Rect) -> String {
    RULE.repeat(usize::from(across.width))
}
