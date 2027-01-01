//! Nozzle sizes the manufacturer did not publish: PAG-25.

use bamboozle_cli::Guided;
use bamboozle_run::{Face, Offer};
use bamboozle_tui::Page;

use super::filaments::offers;
use super::printers::INWARD;
use super::{pressing, FIRST, SECOND};

/// What says who adapted a size; its last word stands on the size itself.
const WHO: &str = "bamboozle adapted";

/// The pages shown as the first of these filaments' sizes are opened.
fn opening(offers: &[Offer]) -> Vec<Page> {
    let (_, pages) = pressing(INWARD, |face: Guided| face.choose(offers, &[]));
    pages
}

/// Of each row, whether it says its size was adapted.
fn said(page: &Page) -> Vec<bool> {
    let adapted = WHO.split_whitespace().last().unwrap_or_default();
    let rows = page.items.iter();
    rows.map(|item| item.note.contains(adapted)).collect()
}

/// The line of the details that says who adapted which sizes.
fn told(page: &Page) -> Option<String> {
    let mut lines = page.details.iter().map(|(_, what)| what.clone());
    lines.find(|what| what.contains(WHO))
}

// contract: PAG-25
#[test]
fn an_adapted_size_says_so() {
    let mut offers = offers();
    let sizes = offers[FIRST].nozzles.clone();
    offers[FIRST].adapted = sizes[SECOND..].to_vec();

    let pages = opening(&offers);

    let opened = pages.last().cloned().unwrap_or_default();
    let line = pages.first().and_then(told).unwrap_or_default();
    assert_eq!(said(&opened), [false, true]);
    let named: Vec<bool> = sizes.iter().map(|size| line.contains(size)).collect();
    assert_eq!(named, [false, true], "{line}");
}

// contract: PAG-25
#[test]
fn an_adapted_size_is_not_spoken_of_where_all_were_published() {
    let pages = opening(&offers());

    assert!(pages.iter().all(|page| told(page).is_none()));
    assert!(pages.iter().flat_map(said).all(|adapted| !adapted));
}
