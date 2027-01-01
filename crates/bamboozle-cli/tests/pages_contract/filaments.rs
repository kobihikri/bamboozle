//! A manufacturer's filaments and their nozzle sizes: PAG-8.

use bamboozle_cli::Guided;
use bamboozle_run::{Chosen, Face, Mark, Offer, Tick};
use bamboozle_tui::Page;

use crate::{names, pressing, FIRST, LEAVE, SECOND, THIRD};

const MACHINE: &str = "Pages Suite Machine";
const NARROW: &str = "0.45";
const WIDE: &str = "0.75";
const SHARED: &str = "Pages ABS";
/// Each filament with its family; the last two stand in one family.
const SHELF: [(&str, &str); 3] = [
    ("Silken", "Pages PLA"),
    ("Rugged", SHARED),
    ("Sturdy", SHARED),
];
/// The rows as they are listed, each family above its filaments.
const LISTED: &str = "Pages PLA Silken Pages ABS Rugged Sturdy";
/// The rows when a filament of another family stands between the two of one,
/// and the keys that select the row below the first and review.
const GATHERED: &str = "Pages ABS Rugged Sturdy Pages PLA Silken";
const BELOW: &str = "down space enter";
/// The keys that select the first filament, then the second at its wider
/// size alone, come back up and review.
const TWO_SELECTED: &str = "space down right down space left enter";
/// The keys that find the last filament by its letters and select it.
const FOUND: &str = "/ s t u r enter space enter";
/// The keys that open the first filament's sizes, try to find there, select the
/// wider size and review; the last gives up a find, had one begun.
const NONE_BEGUN: &str = "right / down space enter esc";
/// The keys that select, review, open the sizes and find.
const LEADING: &str = "space enter right /";
/// Keys with nothing ticked, and the filament and size they end on: the last
/// move among what was found while its name is still typed.
const MEANT: [(&str, usize, &str); 3] = [
    ("right down enter", FIRST, WIDE),
    ("down right enter", SECOND, NARROW),
    ("/ r down enter right enter", THIRD, NARROW),
];
/// The keys that tick the first filament, take its first size away, and come
/// back up; and those that then tick the filament whole again.
const NARROWED: &str = "space right space left enter";
const WIDENED: &str = "space right space left space enter";
/// The keys that tick the first filament, which the next take away whole.
const EMPTIED: &str = "space space down space enter";
/// The keys that tick the first filament and act, there and a row below.
const TICKED: [&str; 2] = ["space enter", "space down enter"];

pub(super) fn offers() -> Vec<Offer> {
    let offer = |(material, family): (&str, &str)| Offer {
        printer: MACHINE.to_string(),
        material: material.to_string(),
        family: family.to_string(),
        adapted: Vec::new(),
        nozzles: [NARROW, WIDE].map(String::from).to_vec(),
    };
    SHELF.map(offer).to_vec()
}

fn tick(offer: usize, nozzle: &str) -> Tick {
    Tick {
        offer,
        nozzle: nozzle.to_string(),
    }
}

/// A tick at every size of this filament.
fn whole(offer: usize) -> Vec<Tick> {
    [NARROW, WIDE].map(|nozzle| tick(offer, nozzle)).to_vec()
}

/// What was chosen, and the pages shown, when these keys are pressed.
fn chosen(keys: &str) -> (Chosen, Vec<Page>) {
    pressing(keys, |face: Guided| face.choose(&offers(), &[]))
}

fn made(keys: &str) -> Chosen {
    let (made, _) = chosen(keys);
    made
}

fn marked(page: &Page) -> usize {
    let ticked = |mark: &Option<Mark>| mark.is_some_and(|mark| mark != Mark::Unticked);
    page.items.iter().filter(|item| ticked(&item.mark)).count()
}

// contract: PAG-8
#[test]
fn a_manufacturer_opens_its_filaments() {
    let (chosen, pages) = chosen(TWO_SELECTED);

    let ticks = [whole(FIRST), vec![tick(SECOND, WIDE)]].concat();
    assert_eq!(chosen, Chosen::Ticks(ticks));
    let listed = pages.first().cloned().unwrap_or_default();
    let ended = pages.last().cloned().unwrap_or_default();
    assert_eq!(names(&listed), LISTED);
    assert_eq!([&listed, &ended].map(marked), [FIRST, THIRD]);
    let told = |one: &str| listed.details.iter().any(|(_, what)| what.contains(one));
    assert!([MACHINE, NARROW, WIDE].into_iter().all(told));
}

// contract: PAG-8
#[test]
fn the_keys_that_lead_on_are_named_before_every_other() {
    let (_, pages) = chosen(LEAVE);

    let keys = pages.first().map(|page| page.keys.clone());
    let keys = keys.unwrap_or_default();
    let named = keys.iter().filter_map(|key| key.split_whitespace().next());
    let first: Vec<&str> = named.take(LEADING.split_whitespace().count()).collect();
    assert_eq!(first.join(" "), LEADING);
}

// contract: PAG-8
#[test]
fn a_filament_is_found_by_its_letters_and_selected() {
    let (chosen, _) = chosen(FOUND);

    assert_eq!(chosen, Chosen::Ticks(whole(THIRD)));
}

// contract: PAG-8
#[test]
fn nothing_is_looked_for_among_the_nozzle_sizes() {
    let (chosen, _) = chosen(NONE_BEGUN);

    assert_eq!(chosen, Chosen::Ticks(vec![tick(FIRST, WIDE)]));
}

// contract: PAG-21
#[test]
fn enter_acts_on_the_row_under_the_cursor_where_nothing_is_ticked() {
    for (keys, offer, nozzle) in MEANT {
        let meant = Chosen::Ticks(vec![tick(offer, nozzle)]);
        assert_eq!(made(keys), meant, "{keys}");
    }
}

// contract: PAG-21
#[test]
fn enter_acts_on_what_is_ticked_wherever_the_cursor_is() {
    let [there, below] = TICKED.map(made);

    assert!(matches!(there, Chosen::Ticks(_)));
    assert_eq!(there, below);
}

// contract: PAG-22
#[test]
fn a_filament_stands_for_all_its_sizes() {
    let [ticked, _] = TICKED;
    let all = [ticked, WIDENED, EMPTIED].map(made);

    let whole = [FIRST, FIRST, SECOND].map(|offer| Chosen::Ticks(whole(offer)));
    assert_eq!(all, whole);
}

// contract: PAG-22
#[test]
fn a_filament_stands_for_some_of_its_sizes_and_names_them() {
    let (chosen, pages) = chosen(NARROWED);

    let row = pages.last().map(|page| page.items[SECOND].clone());
    let row = row.unwrap_or_default();
    assert_eq!(chosen, Chosen::Ticks(vec![tick(FIRST, WIDE)]));
    assert_eq!(row.mark, Some(Mark::Partly));
    let named = [NARROW, WIDE].map(|size| row.note.contains(size));
    assert_eq!(named, [false, true], "{row:?}");
}

// contract: PAG-16
#[test]
fn each_family_is_listed_once() {
    let mut mixed = offers();
    mixed.swap(FIRST, SECOND);

    let (chosen, pages) = pressing(BELOW, |face: Guided| face.choose(&mixed, &[]));

    assert_eq!(pages.first().map(names).as_deref(), Some(GATHERED));
    assert_eq!(chosen, Chosen::Ticks(whole(THIRD)));
}
