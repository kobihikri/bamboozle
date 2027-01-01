//! Prints one page of made-up filaments as text in a window of the size
//! given: `pages <wide> <tall>`.

use std::env::args;

use bamboozle_run::Mark;
use bamboozle_tui::{draw_page, Item, Page};
use ratatui::backend::TestBackend;
use ratatui::buffer::Cell;
use ratatui::widgets::ListState;
use ratatui::Terminal;

const USUAL: (u16, u16) = (80, 24);
const AT: usize = 1;
/// The rows: what stands before a name says what it is.
const ROWS: &str = "=PLA|+PolyTerra Velvet|-PolyLite Satin|*PolyMax Tough|=ASA|-PolyLite Outdoor";
const WHERE: &str = "Home|Filaments|Import|Polymaker";
const TOLD: [(&str, &str); 4] = [
    ("", "PolyTerra Velvet"),
    ("Printer", "Bambu Lab Ten"),
    ("Nozzles", "■ 0.4  □ 0.6  □ 0.8"),
    ("Status", "selected, to be added"),
];
const HEARD: &str = "space select|enter review|right sizes|/ look for|esc up|? keys|q out";
const BETWEEN: char = '|';

fn item(row: &str) -> Item {
    let (kind, name) = row.split_at(AT);
    let marks = [
        ('+', Mark::Ticked),
        ('-', Mark::Unticked),
        ('*', Mark::Chosen),
    ];
    let mark = marks.into_iter().find(|(sign, _)| kind.contains(*sign));
    Item {
        name: name.to_string(),
        heading: mark.is_none(),
        mark: mark.map(|(_, mark)| mark),
        ..Item::default()
    }
}

fn page() -> Page {
    let told = TOLD.map(|(name, what)| (name.to_string(), what.to_string()));
    Page {
        context: "Studio closed · Bambu Lab Ten".to_string(),
        path: WHERE.split(BETWEEN).map(String::from).collect(),
        items: ROWS.split(BETWEEN).map(item).collect(),
        cursor: AT,
        details: told.to_vec(),
        status: "1 to add".to_string(),
        keys: HEARD.split(BETWEEN).map(String::from).collect(),
        ..Page::default()
    }
}

fn main() -> std::io::Result<()> {
    let mut sizes = args().skip(AT).filter_map(|size| size.parse().ok());
    let wide = sizes.next().unwrap_or(USUAL.0);
    let tall = sizes.next().unwrap_or(USUAL.1);
    let Ok(mut terminal) = Terminal::new(TestBackend::new(wide, tall));
    let mut list = ListState::default();
    let _drawn = terminal.draw(|frame| draw_page(&page(), &mut list, frame));
    let rows = terminal
        .backend()
        .buffer()
        .content
        .chunks(usize::from(wide));
    let text = |row: &[Cell]| row.iter().map(Cell::symbol).collect::<String>();
    rows.for_each(|row| println!("{}", text(row).trim_end()));
    Ok(())
}
