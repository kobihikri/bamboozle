//! The checkbox screen drawn as a table: a heading, then the rows with
//! their boxes in columns, whatever the length of a filament's name.

use bamboozle_preset::{screen_rows, Offer, Screen};

/// A heading and two rows.
const HEIGHT: usize = 3;
const SHORT: &str = "PLA";
const LONG: &str = "PETG Pro";
/// A nozzle size box that is off, as every row here has one.
const SIZE_BOX: &str = "[ ] 0.2";

/// What the heading calls the filament column, and the nozzle column.
fn headings() -> (&'static str, &'static str) {
    ("Filament", "Nozzle")
}

/// One filament offered for the 0.2 and the 0.4 nozzle.
fn offer(material: &str) -> Offer {
    Offer {
        material: material.to_string(),
        path: format!("preset/{material}.json"),
        printers: vec![
            "Bambu Lab H2C 0.2 nozzle".to_string(),
            "Bambu Lab H2C 0.4 nozzle".to_string(),
        ],
    }
}

/// The table over a short-named and a long-named filament.
fn table() -> Vec<String> {
    let offered = [offer(SHORT), offer(LONG)];
    Screen::over(screen_rows(&offered, &[])).table(HEIGHT)
}

#[test]
fn catalogue_screen_layout_lines_the_boxes_up() {
    let lines = table();

    let columns: Vec<Option<usize>> = lines.iter().map(|line| line.find(SIZE_BOX)).collect();
    assert!(
        columns[HEIGHT - HEIGHT / HEIGHT].is_some(),
        "drawn: {lines:?}"
    );
    assert_eq!(
        columns[HEIGHT / HEIGHT],
        columns[HEIGHT - HEIGHT / HEIGHT],
        "the size boxes of both rows stand in one column: {lines:?}"
    );
}

#[test]
fn catalogue_screen_layout_opens_with_a_heading_over_its_columns() {
    let lines = table();

    let heading = &lines[usize::MIN];
    let row = &lines[HEIGHT / HEIGHT];
    assert_eq!(
        heading.find(headings().0),
        row.find(SHORT),
        "the heading names the filament column: {lines:?}"
    );
    assert_eq!(
        heading.find(headings().1),
        row.find(SIZE_BOX),
        "and the nozzle column: {lines:?}"
    );
}

#[test]
fn catalogue_screen_layout_keeps_within_the_height() {
    let offered = [offer(SHORT), offer(LONG), offer(headings().0)];
    let screen = Screen::over(screen_rows(&offered, &[]));

    assert_eq!(
        screen.table(HEIGHT).len(),
        HEIGHT,
        "a heading and the rows that fit under it"
    );
}
