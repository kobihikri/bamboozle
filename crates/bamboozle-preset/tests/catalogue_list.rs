//! The catalogue's checkbox list in a terminal: each row shown with its box
//! and its number, and the numbers a user types toggling those rows.

use bamboozle_preset::{listed, toggled};

const TICKS: [bool; 3] = [true, false, false];

#[test]
fn catalogue_list_shows_each_row_with_its_box_and_number() {
    let names = ["Maker PLA @H2C", "Maker PETG @H2C", "Maker ABS @P1P"];
    let rows: Vec<(String, bool)> = names
        .iter()
        .map(|name| name.to_string())
        .zip(TICKS)
        .collect();

    let shown = listed(&rows);

    let expected = [
        "[x] 1 Maker PLA @H2C",
        "[ ] 2 Maker PETG @H2C",
        "[ ] 3 Maker ABS @P1P",
    ];
    assert_eq!(
        shown, expected,
        "a ticked row shows its tick, every row its number from one"
    );
}

#[test]
fn catalogue_list_toggles_the_rows_typed() {
    let after = toggled(&TICKS, " 3  1 ");

    assert_eq!(
        after,
        [false, false, true],
        "the first is unticked, the third ticked, the second untouched"
    );
}

#[test]
fn catalogue_list_ignores_what_names_no_row() {
    let after = toggled(&TICKS, "0 4 two -1 2x");

    assert_eq!(
        after, TICKS,
        "a number past the list, and a word that is no number, change nothing"
    );
}
