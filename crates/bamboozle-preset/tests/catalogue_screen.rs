//! The checkbox screen as a cursor over rows and their boxes: it moves
//! within bounds, toggles the box it stands on, and draws the page of rows
//! that holds it. Nothing here touches a terminal.

use bamboozle_preset::{screen_rows, Offer, Screen};

const DOWN: (isize, isize) = (1, 0);
const UP: (isize, isize) = (-1, 0);
const RIGHT: (isize, isize) = (0, 1);
const PAGE: usize = 2;

/// A screen over this many filaments, each offered for 0.2 and 0.4.
fn screen(filaments: usize) -> Screen {
    let offered = (usize::MIN..filaments).map(|number| Offer {
        material: format!("Maker {number}"),
        path: format!("preset/{number}.json"),
        printers: vec![
            "Bambu Lab H2C 0.2 nozzle".to_string(),
            "Bambu Lab H2C 0.4 nozzle".to_string(),
        ],
    });
    Screen::over(screen_rows(&offered.collect::<Vec<Offer>>(), &[]))
}

#[test]
fn catalogue_screen_moves_within_its_rows_and_boxes() {
    let stayed = screen(PAGE)
        .moved(UP)
        .moved(RIGHT)
        .moved(RIGHT)
        .moved(RIGHT);
    let below = screen(PAGE).moved(DOWN).moved(DOWN).moved(DOWN);

    assert_eq!(
        stayed.lines(PAGE)[usize::MIN],
        " [ ] Maker 0 @Bambu Lab H2C   [ ] 0.2  >[x] 0.4",
        "held at the first row and the last box"
    );
    assert!(
        below.lines(PAGE)[PAGE - PAGE / PAGE].starts_with(">[ ] Maker 1"),
        "held at the last row: {:?}",
        below.lines(PAGE)
    );
}

#[test]
fn catalogue_screen_toggles_the_box_under_the_cursor() {
    let ticked = screen(PAGE).toggled();
    let sized = screen(PAGE).moved(RIGHT).toggled();

    assert_eq!(
        ticked.lines(PAGE)[usize::MIN],
        ">[x] Maker 0 @Bambu Lab H2C   [ ] 0.2   [x] 0.4",
        "the filament's own box"
    );
    assert_eq!(
        sized.lines(PAGE)[usize::MIN],
        " [x] Maker 0 @Bambu Lab H2C  >[x] 0.2   [x] 0.4",
        "a size turned on ticks its filament"
    );
    assert_eq!(
        ticked.toggled().lines(PAGE),
        screen(PAGE).lines(PAGE),
        "and a second press undoes the first"
    );
}

#[test]
fn catalogue_screen_draws_the_page_that_holds_the_cursor() {
    let far = screen(PAGE + PAGE + PAGE)
        .moved(DOWN)
        .moved(DOWN)
        .moved(DOWN);

    let lines = far.lines(PAGE);

    assert_eq!(lines.len(), PAGE, "one page of rows");
    assert!(
        lines[usize::MIN].starts_with(" [ ] Maker 2")
            && lines[PAGE - PAGE / PAGE].starts_with(">[ ] Maker 3"),
        "the second page, the cursor on its row: {lines:?}"
    );
}

#[test]
fn catalogue_screen_hands_back_what_was_toggled() {
    let rows = screen(PAGE).moved(DOWN).toggled().into_rows();

    let ticks: Vec<bool> = rows.iter().map(|row| row.ticked).collect();
    assert_eq!(ticks, [false, true], "the row toggled, and no other");
}
