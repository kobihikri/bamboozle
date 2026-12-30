//! Colour, marks and the dry run: clauses SCR-18 to SCR-20, and the marks
//! of `docs/contracts/clock-and-glyphs.md`.

use bamboozle_run::{Glyphs, Mark, State};
use bamboozle_tui::{Manner, Marks, View};
use ratatui::style::Color;

use crate::window::full;
use crate::{drawn, rows};

const ONE_CELL: usize = 1;
const MODERN: &str = "xterm-256color";
/// The named colours the design rules out.
const RULED_OUT: [Color; 3] = [Color::White, Color::Black, Color::DarkGray];

/// A state with everything a run could have gathered, shown in a manner.
fn shown(state: State, manner: Manner) -> View {
    View {
        manner,
        ..full(state)
    }
}

/// The rows of that state drawn in that manner.
fn text(state: State, manner: Manner) -> Vec<String> {
    rows(&drawn(&shown(state, manner)))
}

/// The colours of the text that is not in the terminal's own colour.
fn colours(view: &View) -> Vec<Color> {
    let cells = drawn(view).content.into_iter();
    let inks = cells.map(|cell| cell.fg);
    inks.filter(|colour| *colour != Color::Reset).collect()
}

/// Whether a colour is one of the sixteen named ones the design allows.
fn allowed(colour: &Color) -> bool {
    let named = !matches!(colour, Color::Rgb(..) | Color::Indexed(_));
    named && !RULED_OUT.contains(colour)
}

/// Whether a state drawn with colour uses only the colours allowed, on no
/// background of its own.
fn keeps_to_the_colours(state: State) -> bool {
    let coloured = shown(state, Manner::default());
    let inks = colours(&coloured);
    let mut grounds = drawn(&coloured).content.into_iter().map(|cell| cell.bg);
    let bare = grounds.all(|ground| ground == Color::Reset);
    bare && !inks.is_empty() && inks.iter().all(allowed)
}

/// Whether a state drawn without colour has none and reads the same.
fn loses_nothing(state: State) -> bool {
    let plain = Manner {
        plain: true,
        ..Manner::default()
    };
    let same = text(state, plain) == text(state, Manner::default());
    same && colours(&shown(state, plain)).is_empty()
}

// contract: SCR-18
#[test]
fn a_frame_stripped_of_colour_says_the_same() {
    let sound = |state: &State| loses_nothing(*state) && keeps_to_the_colours(*state);

    let losing: Vec<State> = State::ALL
        .into_iter()
        .filter(|state| !sound(state))
        .collect();

    assert_eq!(losing, []);
}

// contract: GLY-1
#[test]
fn each_mark_has_a_unicode_form_of_width_one_and_an_ascii_twin() {
    let (unicode, ascii) = (Marks::unicode(), Marks::ascii());
    let one_cell = |mark: &Mark| unicode.mark(*mark).chars().count() == ONE_CELL;
    let twinned = |mark: &Mark| !ascii.mark(*mark).is_empty() && ascii.mark(*mark).is_ascii();

    let wide: Vec<Mark> = Mark::ALL
        .into_iter()
        .filter(|mark| !one_cell(mark))
        .collect();
    let alone: Vec<Mark> = Mark::ALL
        .into_iter()
        .filter(|mark| !twinned(mark))
        .collect();

    assert_eq!(wide, []);
    assert_eq!(alone, []);
}

// contract: GLY-2
#[test]
fn the_ascii_set_is_chosen_by_the_environment() {
    assert_eq!(Marks::chosen(Some("1"), Some(MODERN)), Marks::ascii());
    assert_eq!(Marks::chosen(None, Some("dumb")), Marks::ascii());
    assert_eq!(Marks::chosen(None, Some("linux")), Marks::ascii());
    assert_eq!(Marks::chosen(None, Some(MODERN)), Marks::unicode());
    assert_eq!(Marks::chosen(None, None), Marks::unicode());
}

// contract: SCR-19
#[test]
fn with_the_ascii_marks_no_cell_is_outside_ascii() {
    let ascii = Manner {
        marks: Marks::ascii(),
        ..Manner::default()
    };
    let within = |state: &State| text(*state, ascii).iter().all(|row| row.is_ascii());

    let outside: Vec<State> = State::ALL
        .into_iter()
        .filter(|state| !within(state))
        .collect();

    assert_eq!(outside, []);
}

// contract: SCR-20
#[test]
fn under_a_dry_run_every_state_says_so() {
    let dry = Manner {
        dry_run: true,
        ..Manner::default()
    };
    let says = |state: State, manner| {
        text(state, manner)
            .iter()
            .any(|row| row.contains("dry run"))
    };

    let silent: Vec<State> = State::ALL
        .into_iter()
        .filter(|state| !says(*state, dry))
        .collect();

    assert_eq!(silent, []);
    assert!(!says(State::Looking, Manner::default()));
}
