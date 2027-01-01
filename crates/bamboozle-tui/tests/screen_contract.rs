//! The screen contract suite: `docs/contracts/screen.md` and the marks of
//! `docs/contracts/clock-and-glyphs.md`, held by the cells drawn and by what
//! a terminal's writer is sent.

use bamboozle_run::{Glyphs, Mark};
use bamboozle_tui::{draw_page, Item, Manner, Marks, Page};
use ratatui::backend::TestBackend;
use ratatui::buffer::Cell;
use ratatui::style::Color;
use ratatui::widgets::ListState;
use ratatui::Terminal;

#[path = "screen_contract/canvas.rs"]
mod canvas;

const USUAL: (u16, u16) = (80, 24);
const NAME: &str = "Screen Suite Velvet";
/// More places than the path has room for, so that it is cut.
const DEEP: usize = 8;
const ONE_CELL: usize = 1;
const MODERN: &str = "xterm-256color";
const DRY: &str = "nothing is written";
const NOT_YOURS: &str = "(not your own";
/// The named colours the design rules out.
const RULED_OUT: [Color; 3] = [Color::White, Color::Black, Color::DarkGray];

/// A page with a row for every mark, shown in this manner.
fn page(manner: Manner) -> Page {
    let row = |mark: Mark| Item {
        name: NAME.to_string(),
        note: NAME.to_string(),
        mark: Some(mark),
        ..Item::default()
    };
    Page {
        path: vec![NAME.to_string(); DEEP],
        items: Mark::ALL.map(row).to_vec(),
        details: vec![(String::new(), NAME.to_string())],
        keys: vec![NAME.to_string()],
        manner,
        ..Page::default()
    }
}

fn cells(manner: Manner) -> Vec<Cell> {
    let Ok(mut terminal) = Terminal::new(TestBackend::new(USUAL.0, USUAL.1));
    let (page, mut list) = (page(manner), ListState::default());
    let drawn = terminal.draw(|frame| draw_page(&page, &mut list, frame));
    assert!(drawn.is_ok(), "drawn in memory");
    terminal.backend().buffer().content.clone()
}

fn text(manner: Manner) -> String {
    cells(manner).iter().map(Cell::symbol).collect()
}

/// The colours of the text that is not in the terminal's own colour.
fn inks(manner: Manner) -> Vec<Color> {
    let inks = cells(manner).into_iter().map(|cell| cell.fg);
    inks.filter(|colour| *colour != Color::Reset).collect()
}

/// Whether a colour is one of the sixteen named ones the design allows.
fn allowed(colour: &Color) -> bool {
    let named = !matches!(colour, Color::Rgb(..) | Color::Indexed(_));
    named && !RULED_OUT.contains(colour)
}

// contract: SCR-18
#[test]
fn a_page_stripped_of_colour_says_the_same() {
    let plain = Manner {
        plain: true,
        ..Manner::default()
    };
    let coloured = inks(Manner::default());
    let grounds = cells(Manner::default());

    assert_eq!(text(plain), text(Manner::default()));
    assert_eq!(inks(plain), []);
    assert!(!coloured.is_empty() && coloured.iter().all(allowed));
    assert!(grounds.iter().all(|cell| cell.bg == Color::Reset));
}

// contract: GLY-1
#[test]
fn each_mark_has_a_unicode_form_of_width_one_and_an_ascii_twin() {
    let (unicode, ascii) = (Marks::unicode(), Marks::ascii());
    let one_cell = |mark: &Mark| unicode.mark(*mark).chars().count() == ONE_CELL;
    let twinned = |mark: &Mark| !ascii.mark(*mark).is_empty() && ascii.mark(*mark).is_ascii();

    assert!(Mark::ALL.iter().all(one_cell));
    assert!(Mark::ALL.iter().all(twinned));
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

    assert!(text(ascii).is_ascii() && !text(Manner::default()).is_ascii());
}

// contract: SCR-20, PAG-15
#[test]
fn under_a_dry_run_the_first_row_says_so() {
    let dry = Manner {
        dry_run: true,
        ..Manner::default()
    };
    let says = |manner| {
        text(manner)
            .chars()
            .take(usize::from(USUAL.0))
            .collect::<String>()
            .contains(DRY)
    };

    assert_eq!([dry, Manner::default()].map(says), [true, false]);
}

// contract: SCR-22
#[test]
fn the_first_row_says_whose_studio_is_written_to() {
    let elsewhere = Manner {
        elsewhere: true,
        ..Manner::default()
    };
    let dry = Manner {
        dry_run: true,
        ..elsewhere
    };
    let says = |manner| {
        let first: String = text(manner).chars().take(usize::from(USUAL.0)).collect();
        [NOT_YOURS, DRY].map(|words| first.contains(words))
    };

    assert_eq!(says(elsewhere), [true, false]);
    assert_eq!(says(dry), [false, true]);
    assert_eq!(says(Manner::default()), [false, false]);
}
