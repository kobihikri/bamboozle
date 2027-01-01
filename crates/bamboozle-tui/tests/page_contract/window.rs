//! The same page in windows of every kind: PAG-3 and PAG-4.

use std::collections::BTreeSet;

use bamboozle_tui::{Manner, Page};

use crate::{drawn, place, shelf, DIVIDER, HERE, PATH_ROW, TITLE};

const WIDE: (u16, u16) = (120, 30);
const EVEN: (u16, u16) = (76, 24);
const NARROW: (u16, u16) = (75, 20);
const SHORT: (u16, u16) = (60, 16);
const TOO_SMALL: [(u16, u16); 2] = [(59, 16), (60, 15)];
const HUGE: (u16, u16) = (240, 70);
/// The end of the keys, which stays whatever the room.
const KEPT: &str = "esc back  ? help  q quit";
const DEEPER: &str = "Acme Extraordinarily Long Winded Velvet";
/// What is known where many printers are chosen, how it begins, and what
/// stands for the printers that went.
const CROWD: &str = "Studio closed · Acme Press · Acme Large Press · Acme Larger Press";
const BEGINS: &str = "Studio closed ·";
const MORE: char = '…';
const HALVES: usize = 2;
/// How far from the middle the divider of an even split may stand.
const NEAR: usize = 1;

/// How many cells stand before the divider in the row of the cursor.
fn left(rows: &[String]) -> Option<usize> {
    let row = place(rows, HERE).map(|at| &rows[at])?;
    row.chars().position(|cell| cell == DIVIDER)
}

fn words(rows: &[String]) -> BTreeSet<String> {
    let told = |word: &&str| word.chars().any(char::is_alphanumeric);
    let words = rows.iter().flat_map(|row| row.split_whitespace());
    words.filter(told).map(String::from).collect()
}

/// The page a level deeper, with more keys than a small window has room for.
fn deep() -> Page {
    let mut page = shelf();
    page.path.push(DEEPER.to_string());
    let more = ["r review", "enter nozzle sizes", "a the whole family"];
    let more = more.map(String::from);
    page.keys.splice(usize::MIN..usize::MIN, more);
    page
}

// contract: PAG-3
#[test]
fn a_page_follows_the_window() {
    let sizes = [WIDE, EVEN, NARROW, SHORT];
    let [wide, even, narrow, short] = sizes.map(|size| drawn(&shelf(), size));

    let half = |size: (u16, u16)| usize::from(size.0) / HALVES;
    assert!(left(&wide).is_some_and(|cells| cells < half(WIDE)));
    assert!(left(&even).is_some_and(|cells| cells.abs_diff(half(EVEN)) <= NEAR));
    assert_eq!((left(&narrow), left(&short)), (None, None));
    assert!(place(&narrow, TITLE) > place(&narrow, HERE));
    assert_eq!(place(&short, TITLE), None, "no height for both");
    let listed = [wide, even, narrow, short];
    assert!(listed.iter().all(|rows| place(rows, HERE).is_some()));
}

// contract: PAG-4
#[test]
fn no_word_is_cut_and_the_way_back_stays_at_any_size() {
    let whole = words(&drawn(&deep(), HUGE));

    for size in [WIDE, EVEN, NARROW, SHORT] {
        let rows = drawn(&deep(), size);
        let last = rows.last().cloned().unwrap_or_default();
        let path = &rows[PATH_ROW];
        assert!(words(&rows).is_subset(&whole), "{size:?}: {rows:?}");
        assert!(last.ends_with(KEPT), "{size:?}: {last}");
        assert!(path.starts_with('H') && path.ends_with(DEEPER), "{path}");
    }
}

// contract: PAG-3
#[test]
fn a_window_too_small_for_a_page_asks_for_a_larger_one() {
    let asked = TOO_SMALL.map(|size| drawn(&shelf(), size).concat());

    let asks = |text: &String| text.contains("larger") && !text.contains(HERE);
    assert!(asked.iter().all(asks));
}

/// The first row of a page that writes to another folder than the person's
/// own, this being known, in a window of this size.
fn first_row(known: &str, size: (u16, u16)) -> String {
    let manner = Manner {
        elsewhere: true,
        ..Manner::default()
    };
    let context = known.to_string();
    let page = Page {
        context,
        manner,
        ..shelf()
    };
    drawn(&page, size).into_iter().next().unwrap_or_default()
}

// contract: PAG-30
#[test]
fn the_first_row_has_room_for_what_it_says() {
    let whole = first_row(CROWD, HUGE);
    let parts = words(&[whole]);

    for size in [WIDE, EVEN, NARROW, SHORT] {
        let (name, row) = (first_row("", size), first_row(CROWD, size));
        let known = row.strip_prefix(&format!("{name}  "));
        let known = known.unwrap_or_default().trim_start();
        assert!(known.starts_with(BEGINS), "{size:?}: {row}");
        assert!(words(&[known.to_string()]).is_subset(&parts), "{row}");
        assert_eq!(known.ends_with(MORE), size != WIDE, "at {size:?}");
    }
}
