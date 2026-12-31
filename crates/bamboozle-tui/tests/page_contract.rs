//! The pages contract suite: `docs/contracts/pages.md`, PAG-1 to PAG-4, held
//! by what is drawn at each window size, and by nothing else.

use bamboozle_run::Mark;
use bamboozle_tui::{draw_page, Item, Manner, Marks, Page};
use ratatui::backend::TestBackend;
use ratatui::buffer::Cell;
use ratatui::widgets::ListState;
use ratatui::Terminal;

#[path = "page_contract/shown.rs"]
mod shown;
#[path = "page_contract/window.rs"]
mod window;

const USUAL: (u16, u16) = (80, 24);
const CONTEXT: &str = "Studio closed, Acme Press";
const PATH: &str = "Home Filaments Import Acme";
/// The row the path stands on, and the row of the list the cursor is on.
pub(crate) const PATH_ROW: usize = 1;
const UNDER_THE_FAMILY: usize = 1;
pub(crate) const DIVIDER: char = '│';
const VELVET: &str = "Acme Velvet";
pub(crate) const HERE: &str = "› ■ Acme Velvet";
const THERE: &str = "had already";
pub(crate) const TITLE: &str = "What Acme Velvet is";
const NOZZLES: &str = "0.4 0.6";
const STATUS: &str = "1 selected";
const KEYS: &str = "space select|/ find|esc back|? help|q quit";
const BETWEEN: char = '|';
const LONG_LIST: usize = 60;
const DEEP: usize = 50;
const THUMB: char = '█';

/// The text of each row of a page drawn in a window of this size.
pub(crate) fn drawn(page: &Page, size: (u16, u16)) -> Vec<String> {
    let Ok(mut terminal) = Terminal::new(TestBackend::new(size.0, size.1));
    let mut list = ListState::default();
    let done = terminal.draw(|frame| draw_page(page, &mut list, frame));
    assert!(done.is_ok(), "a frame in memory is always drawn");
    let buffer = terminal.backend().buffer();
    let rows = buffer.content.chunks(usize::from(size.0));
    let text = |row: &[Cell]| row.iter().map(Cell::symbol).collect::<String>();
    rows.map(|row| text(row).trim_end().to_string()).collect()
}

/// The place of the first row holding the text.
pub(crate) fn place(rows: &[String], text: &str) -> Option<usize> {
    rows.iter().position(|row| row.contains(text))
}

/// The first row holding the text, in two: before the divider and after it.
fn sides(rows: &[String], text: &str) -> (String, String) {
    let row = rows.iter().find(|row| row.contains(text));
    let sides = row.and_then(|row| row.split_once(DIVIDER));
    let (left, right) = sides.unwrap_or_default();
    (left.trim().to_string(), right.trim().to_string())
}

fn item(name: &str, mark: Mark) -> Item {
    Item {
        name: name.to_string(),
        mark: Some(mark),
        ..Item::default()
    }
}

/// A family's heading, a filament selected and one that is had already.
fn items() -> Vec<Item> {
    let family = Item {
        name: "PETG family".to_string(),
        heading: true,
        ..Item::default()
    };
    let there = Item {
        note: THERE.to_string(),
        ..item("Acme Plain", Mark::Chosen)
    };
    vec![family, item(VELVET, Mark::Ticked), there]
}

/// A manufacturer's filaments, the cursor on the first below its family.
pub(crate) fn shelf() -> Page {
    let told = [("", TITLE), ("Nozzle", NOZZLES)];
    let told = told.map(|(name, what)| (name.to_string(), what.to_string()));
    Page {
        context: CONTEXT.to_string(),
        path: PATH.split_whitespace().map(String::from).collect(),
        items: items(),
        cursor: UNDER_THE_FAMILY,
        details: told.to_vec(),
        status: STATUS.to_string(),
        keys: KEYS.split(BETWEEN).map(String::from).collect(),
        ..Page::default()
    }
}

// contract: PAG-1, PAG-2
#[test]
fn a_page_shows_where_you_are() {
    let rows = drawn(&shelf(), USUAL);

    let first = rows.first().cloned().unwrap_or_default();
    assert!(
        first.starts_with('b') && first.ends_with(CONTEXT),
        "{first}"
    );
    assert_eq!(rows[PATH_ROW], "Home › Filaments › Import › Acme");
    let (list, _) = sides(&rows, HERE);
    let (_, details) = sides(&rows, TITLE);
    assert!(list.starts_with(HERE), "the list at the left: {list}");
    assert_eq!(details, TITLE, "the details at the right");
    assert!(place(&rows, THERE).is_some() && place(&rows, NOZZLES).is_some());
    let last = rows.last().cloned().unwrap_or_default();
    assert!(last.starts_with(STATUS) && last.ends_with('t'), "{last}");
}

// contract: PAG-2
#[test]
fn a_long_list_keeps_the_cursor_in_view_and_says_where_it_is() {
    let numbered = |number: usize| item(&format!("Acme {number}"), Mark::Unticked);
    let long = Page {
        items: (usize::MIN..LONG_LIST).map(numbered).collect(),
        cursor: DEEP,
        ..shelf()
    };

    let [short, long] = [shelf(), long].map(|page| drawn(&page, USUAL));

    assert!(place(&long, &format!("› □ Acme {DEEP}")).is_some());
    let thumbs = [&short, &long].map(|rows| rows.iter().any(|row| row.contains(THUMB)));
    assert_eq!(thumbs, [false, true]);
}

// contract: PAG-1
#[test]
fn a_page_with_nothing_in_it_says_what_would_fill_it() {
    let empty = Page {
        items: Vec::new(),
        cursor: usize::MIN,
        empty: "Nothing was done yet.".to_string(),
        ..shelf()
    };

    assert!(place(&drawn(&empty, USUAL), &empty.empty).is_some());
}

// contract: PAG-1
#[test]
fn a_page_for_an_ascii_terminal_holds_ascii_alone() {
    let manner = Manner {
        marks: Marks::ascii(),
        ..Manner::default()
    };
    let page = Page { manner, ..shelf() };

    let rows = drawn(&page, USUAL);

    assert!(rows.iter().all(|row| row.is_ascii()), "{rows:?}");
}
