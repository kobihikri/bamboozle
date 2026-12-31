//! What every page is drawn with: the wordmark, the one colour, the bold.

use ratatui::layout::Alignment;
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::Paragraph;

use crate::manner::Manner;

/// What the first row says after the wordmark under a dry run.
const DRY_RUN: &str = "(dry run, nothing is written)";

const WORDMARK: &str = "bamboozle";
pub(crate) const SPACE: &str = " ";
pub(crate) const BETWEEN_KEYS: usize = 2;

pub(crate) fn right(text: String) -> Paragraph<'static> {
    Paragraph::new(text).alignment(Alignment::Right)
}

pub(crate) fn bold() -> Style {
    Style::new().add_modifier(Modifier::BOLD)
}

/// The colour of the wordmark and of the row under the cursor, or none when
/// the run goes without colour.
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
