//! The checkbox screen as a whole frame: a banner, the keys, then the table
//! with the cursor's row made to stand out. The styling is plain terminal
//! codes in the text; nothing here touches a terminal.
//!
//! A frame is one pass over the table's lines.

use super::{Screen, ELSEWHERE, ONE};

/// The lines the banner and the keys take above the table.
const CHROME: usize = 7;
/// The least a table takes: its heading and one row.
const LEAST: usize = 2;
/// The blank columns every line of the banner opens with.
const MARGIN: usize = 2;
/// What the frame teaches about its keys: those that move, then those that act.
const MOVING: &str = "up/down filament   left/right nozzle size";
const ACTING: &str = "space tick   enter apply   q cancel";
/// The terminal's codes: bold and faint, each until the plain weight; green
/// until the usual colour.
const BOLD: &str = "\x1b[1m";
const FAINT: &str = "\x1b[2m";
const PLAIN: &str = "\x1b[22m";
const GREEN: &str = "\x1b[32m";
const USUAL: &str = "\x1b[39m";
/// A box that is on, as the table draws it.
const TICKED: &str = "[x]";

impl Screen {
    /// The frame as lines: the banner's title and what it is about, the
    /// keys, and the table in the room left under them. With too little
    /// room for all of it, the rows alone are drawn.
    pub fn frame(&self, banner: (&str, &str), height: usize) -> Vec<String> {
        let room = height.saturating_sub(CHROME);
        if room < LEAST {
            return self.lines(height);
        }
        let page = room - ONE;
        let cursor = ONE + self.row % page;
        let table = self.table(room).into_iter().enumerate();
        let rows = table.map(|(at, line)| styled(&line, at.cmp(&cursor).is_eq(), at));
        chrome(banner).into_iter().chain(rows).collect()
    }
}

/// The lines above the table: the title, what it is about, and the keys.
fn chrome((title, about): (&str, &str)) -> [String; CHROME] {
    let margin = ELSEWHERE.to_string().repeat(MARGIN);
    [
        String::new(),
        format!("{margin}{BOLD}{GREEN}{title}{USUAL}{PLAIN}"),
        faint(&format!("{margin}{about}")),
        String::new(),
        faint(&format!("{margin}{MOVING}")),
        faint(&format!("{margin}{ACTING}")),
        String::new(),
    ]
}

/// A line said quietly.
fn faint(line: &str) -> String {
    format!("{FAINT}{line}{PLAIN}")
}

/// One line of the table: its heading faint, its ticks green, and the
/// cursor's row bold.
fn styled(line: &str, here: bool, at: usize) -> String {
    if at == usize::MIN {
        return faint(line);
    }
    let ticks = line.replace(TICKED, &format!("[{GREEN}x{USUAL}]"));
    if here {
        return format!("{BOLD}{ticks}{PLAIN}");
    }
    ticks
}
