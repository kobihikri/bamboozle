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
const BELOW: &str = "down space r";
/// The keys that select the first filament, then the second at its wider
/// size alone, come back up and review.
const TWO_SELECTED: &str = "space down enter down space esc r";
/// The keys that find the last filament by its letters and select it.
const FOUND: &str = "/ s t u r enter space r";
/// The keys that open the first filament's sizes, try to find there, select the
/// wider size and review; the last gives up a find, had one begun.
const NONE_BEGUN: &str = "enter / down space r esc";
/// The keys that select, review and open the sizes.
const LEADING: &str = "space r enter";

fn offers() -> Vec<Offer> {
    let offer = |(material, family): (&str, &str)| Offer {
        printer: MACHINE.to_string(),
        material: material.to_string(),
        family: family.to_string(),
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

/// What was chosen, and the pages shown, when these keys are pressed.
fn chosen(keys: &str) -> (Chosen, Vec<Page>) {
    pressing(keys, |face: Guided| face.choose(&offers(), &[]))
}

fn marked(page: &Page) -> usize {
    let ticked = |mark: &Option<Mark>| *mark == Some(Mark::Ticked);
    page.items.iter().filter(|item| ticked(&item.mark)).count()
}

// contract: PAG-8
#[test]
fn a_manufacturer_opens_its_filaments() {
    let (chosen, pages) = chosen(TWO_SELECTED);

    let ticks = vec![tick(FIRST, NARROW), tick(SECOND, WIDE)];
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

    assert_eq!(chosen, Chosen::Ticks(vec![tick(THIRD, NARROW)]));
}

// contract: PAG-8
#[test]
fn nothing_is_looked_for_among_the_nozzle_sizes() {
    let (chosen, _) = chosen(NONE_BEGUN);

    assert_eq!(chosen, Chosen::Ticks(vec![tick(FIRST, WIDE)]));
}

// contract: PAG-16
#[test]
fn each_family_is_listed_once() {
    let mut mixed = offers();
    mixed.swap(FIRST, SECOND);

    let (chosen, pages) = pressing(BELOW, |face: Guided| face.choose(&mixed, &[]));

    assert_eq!(pages.first().map(names).as_deref(), Some(GATHERED));
    assert_eq!(chosen, Chosen::Ticks(vec![tick(THIRD, NARROW)]));
}
