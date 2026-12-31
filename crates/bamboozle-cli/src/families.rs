//! The offers as the state of choosing shows them: by family.

use bamboozle_run::{Offer, State};
use bamboozle_tui::{Family, Row, View};

use crate::choice::Choice;

/// The view of the offers listed: by family, with the ticks and the cursor.
pub(crate) fn paint(view: &mut View, offers: &[Offer], choice: &Choice) {
    let families = families(offers, choice);
    let above = (usize::MIN..choice.at).filter(|place| choice.lists(*place));
    view.find.clone_from(&choice.find);
    view.state = State::Choosing;
    view.printer = offers
        .first()
        .map_or(String::new(), |offer| offer.printer.clone());
    view.removing = choice.removing;
    view.cursor = cursor(&families, above.count());
    view.families = families;
}

/// The offers listed, those of one family that stand together under it.
fn families(offers: &[Offer], choice: &Choice) -> Vec<Family> {
    let mut families: Vec<Family> = Vec::new();
    let listed = offers.iter().enumerate();
    for (place, offer) in listed.filter(|(place, _)| choice.lists(*place)) {
        if families.last().is_none_or(|last| last.name != offer.family) {
            families.push(family(offer));
        }
        let row = row(offer, (choice, place));
        families
            .last_mut()
            .into_iter()
            .for_each(|last| last.rows.push(row.clone()));
    }
    families
}

fn family(offer: &Offer) -> Family {
    Family {
        name: offer.family.clone(),
        open: true,
        rows: Vec::new(),
    }
}

fn row(offer: &Offer, (choice, place): (&Choice, usize)) -> Row {
    let sizes = offer.nozzles.iter().zip(&choice.ticked[place]);
    let picked = sizes.filter(|(_, ticked)| **ticked);
    Row {
        name: offer.material.clone(),
        ticked: Some(choice.ticks(place)),
        installed: choice.holds(place),
        nozzles: offer.nozzles.clone(),
        picked: picked.map(|(size, _)| size.clone()).collect(),
    }
}

/// Where the cursor is: the family, then the row in it.
fn cursor(families: &[Family], at: usize) -> (usize, usize) {
    let before = |place: usize| families.iter().take(place).map(|family| family.rows.len());
    let starts = |place: usize| before(place).sum::<usize>();
    let places = (usize::MIN..families.len()).rev();
    let place = places.into_iter().find(|place| starts(*place) <= at);
    let place = place.unwrap_or_default();
    (place, at - starts(place))
}
