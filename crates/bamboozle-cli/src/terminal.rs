//! The guided screen on a real terminal. Raw mode and the alternate screen
//! are taken when it opens and given back however it is left; a key press
//! becomes the name the screen's footer gives it; each view is drawn by the
//! screen crate at the size the terminal has at that moment, and drawn
//! again whenever the window changes.

use std::cell::RefCell;
use std::io::{self, IsTerminal, Stdout, Write};
use std::iter;
use std::time::Duration;

use bamboozle_tui::{Canvas, View};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::{cursor, queue, terminal};

/// Each key acted on, and the name the screen's footer gives each, in the
/// same order.
const KEYS: [KeyCode; 9] = [
    KeyCode::Up,
    KeyCode::Down,
    KeyCode::Char(' '),
    KeyCode::Char('r'),
    KeyCode::Char('q'),
    KeyCode::Esc,
    KeyCode::Enter,
    KeyCode::Char('d'),
    KeyCode::Backspace,
];
const NAMES: &str = "up down space r q esc enter d backspace";
/// The key that interrupts when held with Control, and what it is heard
/// as: raw mode keeps the terminal from raising the interrupt itself.
const INTERRUPT: KeyCode = KeyCode::Char('c');
const LEAVING: &str = "q";
/// How long a pause is, unless something happens before.
const MOMENT: Duration = Duration::from_millis(250);

/// The terminal held for the guided screen, and the view it shows.
pub struct Screen {
    canvas: RefCell<Canvas<Stdout>>,
    shown: RefCell<Option<View>>,
}

/// Whether keys can be read and a screen drawn: both ends are a terminal.
pub fn interactive() -> bool {
    io::stdin().is_terminal() && io::stdout().is_terminal()
}

/// The name of a key: the footer's, the letter it types, or nothing.
fn named(key: &KeyEvent) -> String {
    let interrupted = key.code == INTERRUPT && key.modifiers.contains(KeyModifiers::CONTROL);
    let place = KEYS.iter().position(|code| *code == key.code);
    let name = place.and_then(|place| NAMES.split_whitespace().nth(place));
    let letter = key.code.as_char().map(String::from).unwrap_or_default();
    let name = name.map_or(letter, str::to_string);
    [name.as_str(), LEAVING][usize::from(interrupted)].to_string()
}

impl Screen {
    /// Takes the terminal: raw mode, the alternate screen, no cursor.
    pub fn open() -> io::Result<Self> {
        let canvas = RefCell::new(Canvas::on(io::stdout())?);
        terminal::enable_raw_mode()?;
        let shown = RefCell::new(None);
        let screen = Self { canvas, shown };
        let mut out = io::stdout();
        queue!(out, terminal::EnterAlternateScreen, cursor::Hide)?;
        out.flush().map(|()| screen)
    }

    /// Shows a view, and keeps it to draw again when the window changes.
    pub fn show(&self, view: &View) {
        self.shown.replace(Some(view.clone()));
        drop(self.painted());
    }

    /// Draws the view last shown, at the size the terminal has now. A
    /// terminal that cannot be drawn on cannot be told so either: the next
    /// key read fails on it and is heard as leaving.
    fn painted(&self) -> io::Result<()> {
        let size = terminal::size()?;
        let shown = self.shown.borrow();
        let drawn = |view| self.canvas.borrow_mut().show(view, size);
        shown.as_ref().map_or(Ok(()), drawn)
    }

    /// The name of the next key pressed. A release is no key; a change of
    /// the window draws the same view again and is no key either.
    pub fn key(&self) -> String {
        loop {
            let lost = Some(LEAVING.to_string());
            let heard = event::read().map_or(lost, |event| self.heard(&event));
            if let Some(name) = heard {
                return name;
            }
        }
    }

    /// The name of a key pressed already, or nothing when none is waiting.
    pub fn waiting(&self) -> Option<String> {
        let ready = || event::poll(Duration::ZERO).unwrap_or_default();
        let events = iter::from_fn(|| ready().then(event::read));
        let mut events = events.map_while(Result::ok);
        events.find_map(|event| self.heard(&event))
    }

    /// Lets a moment pass, or less when a key is pressed or the window
    /// changes, and answers whether the terminal is still there.
    pub fn pause(&self) -> bool {
        event::poll(MOMENT).is_ok()
    }

    /// What one event is heard as: a key's name, or nothing.
    fn heard(&self, event: &Event) -> Option<String> {
        if let Event::Key(key) = event {
            return (key.kind == KeyEventKind::Press).then(|| named(key));
        }
        let resized = matches!(event, Event::Resize(..));
        drop(resized.then(|| self.painted()));
        None
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        let mut out = io::stdout();
        let shown = queue!(out, cursor::Show, terminal::LeaveAlternateScreen);
        drop(shown.and_then(|()| out.flush()));
        drop(terminal::disable_raw_mode());
    }
}
