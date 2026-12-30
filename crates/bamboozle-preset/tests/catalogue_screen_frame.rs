//! The checkbox screen as a whole frame: a banner saying what this is, a
//! line teaching the keys, then the table, with the cursor's row made to
//! stand out.

use bamboozle_preset::{screen_rows, Offer, Screen};

const TITLE: &str = "bamboozle 9.9.9";
const ABOUT: &str = "Vendor filaments for your printers";
/// Room for the banner, the keys, the heading and both rows.
const HEIGHT: usize = 12;
/// What points at the box the cursor is on.
const POINTER: &str = ">[";
const DOWN: (isize, isize) = (1, 0);

/// What a terminal reads as "bold from here".
fn bold() -> &'static str {
    "\u{1b}[1m"
}

/// One filament offered for the 0.4 nozzle.
fn offer(material: &str) -> Offer {
    Offer {
        material: material.to_string(),
        path: format!("preset/{material}.json"),
        printers: vec!["Bambu Lab H2C 0.4 nozzle".to_string()],
    }
}

/// A screen over two filaments, the cursor on the second.
fn screen() -> Screen {
    let offered = [offer("PLA"), offer("PETG")];
    Screen::over(screen_rows(&offered, &[])).moved(DOWN)
}

#[test]
fn catalogue_screen_frame_opens_with_the_banner() {
    let frame = screen().frame((TITLE, ABOUT), HEIGHT);

    let banner = frame.iter().find(|line| line.contains(TITLE));
    let heading = frame.iter().position(|line| line.contains("Filament"));
    let said = frame.iter().position(|line| line.contains(ABOUT));
    assert!(banner.is_some(), "no banner in: {frame:?}");
    assert!(
        said < heading,
        "the banner stands above the table: {frame:?}"
    );
}

#[test]
fn catalogue_screen_frame_teaches_its_keys() {
    let frame = screen().frame((TITLE, ABOUT), HEIGHT);

    let keys = frame.iter().find(|line| line.contains("space"));
    assert!(
        keys.is_some_and(|line| line.contains("enter")),
        "no key line in: {frame:?}"
    );
}

#[test]
fn catalogue_screen_frame_makes_the_cursor_row_stand_out() {
    let frame = screen().frame((TITLE, ABOUT), HEIGHT);

    let rows: Vec<&String> = frame.iter().filter(|line| line.contains("] P")).collect();
    let bold: Vec<bool> = rows.iter().map(|line| line.contains(bold())).collect();
    let pointed: Vec<bool> = rows.iter().map(|line| line.contains(POINTER)).collect();
    assert_eq!(pointed, [false, true], "the cursor is on the second row");
    assert_eq!(bold, pointed, "and only that row is bold: {frame:?}");
}

#[test]
fn catalogue_screen_frame_keeps_within_the_height() {
    let short = screen().frame((TITLE, ABOUT), HEIGHT / HEIGHT);

    assert!(short.len() <= HEIGHT, "drawn: {short:?}");
    assert!(
        short.iter().any(|line| line.contains(POINTER)),
        "the cursor's row is drawn however little room there is: {short:?}"
    );
}

/// The columns a small terminal window is sure to have.
const NARROW: usize = 60;

#[test]
fn catalogue_screen_frame_keeps_its_banner_narrow() {
    let frame = screen().frame((TITLE, ABOUT), HEIGHT);

    let heading = frame.iter().position(|line| line.contains("Nozzle"));
    let above = frame.iter().take(heading.unwrap_or_default());
    let seen = above.map(|line| line.replace("\u{1b}[2m", "").replace("\u{1b}[22m", ""));
    let widest = seen.map(|line| line.chars().count()).max();
    assert!(
        widest.is_some_and(|widest| widest <= NARROW),
        "the widest line above the table takes {widest:?} columns: {frame:?}"
    );
}
