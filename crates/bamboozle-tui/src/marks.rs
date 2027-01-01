use bamboozle_run::{Glyphs, Mark};
use ratatui::symbols::border::Set;

/// One form of each mark, in the order the marks are listed and with a bar
/// between them: every form one cell wide.
const UNICODE: &str = "●|○|■|□|›|×|+|−|…|─|█|░|·|▣";

/// Their twins for a terminal that draws only ASCII.
const ASCII: &str = "*|o|[x]|[ ]|>|x|+|-|...|-|#|.|-|[-]";

/// What parts two panes side by side, in each set.
const DIVIDERS: [&str; 2] = ["│", "|"];

const BETWEEN_FORMS: char = '|';

/// The names of the terminals known to draw only ASCII well.
const ASCII_TERMINALS: &str = "dumb linux";

/// The table of marks a screen is drawn with: the Unicode set, or its ASCII
/// twin. Contract: docs/contracts/clock-and-glyphs.md
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Marks {
    ascii: bool,
}

impl Marks {
    /// The Unicode set.
    pub fn unicode() -> Marks {
        Marks::default()
    }

    /// The ASCII set.
    pub fn ascii() -> Marks {
        Marks { ascii: true }
    }

    /// The edges of a page's parts, in this set's own rule and divider.
    pub(crate) fn edges(self) -> Set<'static> {
        let rule = self.mark(Mark::Rule);
        let divider = DIVIDERS[usize::from(self.ascii)];
        Set {
            horizontal_top: rule,
            horizontal_bottom: rule,
            vertical_left: divider,
            ..Set::default()
        }
    }

    /// The set the environment asks for: ASCII when `BAMBOOZLE_ASCII` is
    /// set, whatever it holds, or the terminal's name is one that draws only
    /// ASCII well; otherwise Unicode.
    pub fn chosen(asked: Option<&str>, terminal: Option<&str>) -> Marks {
        let mut known = ASCII_TERMINALS.split_whitespace();
        let plain = terminal.is_some_and(|name| known.any(|listed| listed == name));
        Marks {
            ascii: asked.is_some() || plain,
        }
    }
}

impl Glyphs for Marks {
    fn mark(&self, mark: Mark) -> &'static str {
        let table = if self.ascii { ASCII } else { UNICODE };
        let place = Mark::ALL.iter().position(|listed| *listed == mark);
        let form = place.and_then(|at| table.split(BETWEEN_FORMS).nth(at));
        form.unwrap_or_default()
    }
}
