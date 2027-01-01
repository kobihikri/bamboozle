//! One filament offered for several of the person's printers: PAG-24.

use bamboozle_cli::Guided;
use bamboozle_run::{Chosen, Face, Offer, Tick};
use bamboozle_tui::Page;

use super::filaments::offers;
use super::{names, pressing, FIRST, SECOND};

const OTHER: &str = "Pages Suite Second Machine";
/// The keys that open the filament's sizes and take the first of the second
/// printer, past its name.
const ACROSS: &str = "right down down space enter";
pub(super) const INWARD: &str = "right";

/// The first filament, for two printers, with another filament between.
fn twice() -> Vec<Offer> {
    let [mut first, between] = [FIRST, SECOND].map(|place| offers()[place].clone());
    let for_one = first.clone();
    first.printer = OTHER.to_string();
    vec![for_one, between, first]
}

/// The rows of a page that stand above others, by name.
fn headings(page: &Page) -> Vec<String> {
    let above = page.items.iter().filter(|item| item.heading);
    above.map(|item| item.name.clone()).collect()
}

// contract: PAG-24
#[test]
fn a_filament_for_several_printers_is_listed_once() {
    let twice = twice();
    let (chosen, pages) = pressing(ACROSS, |face: Guided| face.choose(&twice, &[]));

    let [listed, opened] =
        [pages.first(), pages.get(SECOND)].map(|page| page.cloned().unwrap_or_default());
    let material = &twice[FIRST].material;
    let printers = [twice[FIRST].printer.clone(), OTHER.to_string()];
    assert_eq!(names(&listed).matches(material.as_str()).count(), SECOND);
    let told = |printer: &String| {
        let mut lines = listed.details.iter();
        lines.any(|(_, what)| what.contains(printer) && what.contains(&twice[FIRST].nozzles[FIRST]))
    };
    assert!(printers.iter().all(told), "{:?}", listed.details);
    assert_eq!(headings(&opened), printers);
    let wanted = Tick {
        offer: twice.len() - SECOND,
        nozzle: twice[FIRST].nozzles[FIRST].clone(),
    };
    assert_eq!(chosen, Chosen::Ticks(vec![wanted]));
}

// contract: PAG-24
#[test]
fn a_filament_for_several_printers_names_them_only_where_there_are_several() {
    let (_, pages) = pressing(INWARD, |face: Guided| face.choose(&offers(), &[]));

    let opened = pages.last().cloned().unwrap_or_default();
    assert_eq!(opened.items.len(), offers()[FIRST].nozzles.len());
    assert!(headings(&opened).is_empty());
}
