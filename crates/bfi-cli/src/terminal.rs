//! The checkbox screen on a real terminal: keys turned into moves and
//! toggles of the pure screen, its lines drawn a frame at a time. The
//! terminal is put back as it was however the screen is left.

use bfi_preset::{Screen, ScreenRow};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::{cursor, queue, terminal};
use std::io::{self, IsTerminal, Write};
use std::ops::ControlFlow;

/// What the screen's first line teaches.
const HELP: &str =
    "up/down: filament   left/right: nozzle size   space: tick   enter: apply   q: cancel";
/// The lines the help takes from the page of rows.
const HELP_LINES: u16 = 2;
/// The keys that move the cursor, each with its rows down and boxes right.
const MOVES: [(KeyCode, (isize, isize)); 4] = [
    (KeyCode::Up, (-1, 0)),
    (KeyCode::Down, (1, 0)),
    (KeyCode::Left, (0, -1)),
    (KeyCode::Right, (0, 1)),
];
/// The keys that leave with nothing changed, beside Ctrl-C.
const CANCELS: [KeyCode; 2] = [KeyCode::Esc, KeyCode::Char('q')];
const INTERRUPT: KeyCode = KeyCode::Char('c');
const TOGGLE: KeyCode = KeyCode::Char(' ');

/// The terminal held for the screen: raw mode, the alternate screen and a
/// hidden cursor, each undone when this is dropped.
struct Held;

impl Held {
    fn taken() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        let held = Self;
        let mut out = io::stdout();
        queue!(out, terminal::EnterAlternateScreen, cursor::Hide)?;
        out.flush()?;
        Ok(held)
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        let mut out = io::stdout();
        let shown = queue!(out, cursor::Show, terminal::LeaveAlternateScreen);
        let restored = shown.and_then(|()| out.flush());
        let cooked = terminal::disable_raw_mode();
        debug_assert!(restored.and(cooked).is_ok(), "the terminal is put back");
    }
}

/// Whether keys can be read and a screen drawn: both ends are a terminal.
pub fn interactive() -> bool {
    io::stdin().is_terminal() && io::stdout().is_terminal()
}

/// The rows as the user left them when they applied, or nothing when they
/// cancelled.
pub fn picked(rows: Vec<ScreenRow>) -> io::Result<Option<Vec<ScreenRow>>> {
    let _held = Held::taken()?;
    let mut flow = ControlFlow::Continue(Screen::over(rows));
    while let ControlFlow::Continue(screen) = flow {
        flow = turn(screen)?;
    }
    Ok(flow.break_value().flatten())
}

/// One frame drawn and one key answered: the screen after it, or how it
/// was left.
fn turn(screen: Screen) -> io::Result<ControlFlow<Option<Vec<ScreenRow>>, Screen>> {
    drawn(&screen)?;
    let key = pressed()?;
    Ok(after(screen, key))
}

/// The next key pressed; anything else that happens, a release or a resize
/// among them, is no key and only draws the screen again.
fn pressed() -> io::Result<Option<KeyEvent>> {
    let happened = event::read()?;
    let key = match happened {
        Event::Key(key) => Some(key),
        _ => None,
    };
    Ok(key.filter(|key| key.kind == KeyEventKind::Press))
}

/// Whether a key leaves with nothing changed.
fn cancels(key: &KeyEvent) -> bool {
    let interrupted = key.code == INTERRUPT && key.modifiers.contains(KeyModifiers::CONTROL);
    interrupted || CANCELS.contains(&key.code)
}

/// The screen after one key, or how it was left.
fn after(screen: Screen, key: Option<KeyEvent>) -> ControlFlow<Option<Vec<ScreenRow>>, Screen> {
    let code = key.map(|key| key.code);
    if key.as_ref().is_some_and(cancels) {
        return ControlFlow::Break(None);
    }
    if code == Some(KeyCode::Enter) {
        return ControlFlow::Break(Some(screen.into_rows()));
    }
    ControlFlow::Continue(stepped(screen, code))
}

/// The screen after a key that toggles or moves; any other key changes nothing.
fn stepped(screen: Screen, code: Option<KeyCode>) -> Screen {
    if code == Some(TOGGLE) {
        return screen.toggled();
    }
    let by = MOVES.iter().find(|(moving, _)| Some(*moving) == code);
    match by {
        Some((_, by)) => screen.moved(*by),
        None => screen,
    }
}

/// One frame: the help, then the page of rows that fits under it.
fn drawn(screen: &Screen) -> io::Result<()> {
    let (_, height) = terminal::size()?;
    let page = usize::from(height.saturating_sub(HELP_LINES));
    let mut out = io::stdout();
    let home = cursor::MoveTo(u16::MIN, u16::MIN);
    queue!(out, terminal::Clear(terminal::ClearType::All), home)?;
    let help = [HELP.to_string(), String::new()];
    let mut lines = help.into_iter().chain(screen.lines(page));
    lines.try_for_each(|line| write!(out, "{line}\r\n"))?;
    out.flush()
}
