//! How the guided face lets a person tick the filaments they want.

use bamboozle_run::{Chosen, Offer, State, Tick};
use bamboozle_tui::{Family, Row, View};

use crate::asking::REMOVE;
use crate::choice::Choice;
use crate::face_guided::Guided;
use crate::keys::{BACK, DOWN, FIND, GO_AHEAD, LEAVE, TICK, UP};

/// The keys that mean something while nothing is typed.
const HEARD: [usize; 7] = [GO_AHEAD, LEAVE, TICK, DOWN, UP, FIND, BACK];

/// Shows the offers, moves and ticks by the person's keys, and answers the
/// ticks, or that they went back or left. While adding, what is installed
/// is ticked and stays so; while removing, it alone is listed.
pub(crate) fn choose(face: &Guided, offers: &[Offer], installed: &[String]) -> Chosen {
    let sizes = offers.iter().map(|offer| held(offer, installed));
    let held: Vec<Option<String>> = sizes.collect();
    let there = held.iter().map(Option::is_some).collect();
    let mut choice = Choice::over(there, face.action.get() == Some(REMOVE));
    loop {
        face.drawn(|view| paint(view, offers, (&held, &choice)));
        let (place, letter) = heard(face, choice.typing());
        if choice.typing() {
            choice.typed(place, &letter);
            let found = shown(offers, &choice).first().copied();
            choice.at = found.unwrap_or(choice.at);
        } else if let Some(key) = acted(&mut choice, place, offers) {
            return ended(key, || ticks(offers, &choice.wanted(), &held));
        }
    }
}

/// The next key that means something: any key while typing, and otherwise
/// one of those heard; every other is passed over.
fn heard(face: &Guided, typing: bool) -> (Option<usize>, String) {
    loop {
        let key = face.heard();
        if typing || key.0.is_some_and(|place| HEARD.contains(&place)) {
            return key;
        }
    }
}

/// What the key that ended the choice makes of it.
fn ended(key: usize, ticks: impl FnOnce() -> Vec<Tick>) -> Chosen {
    match key {
        GO_AHEAD => Chosen::Ticks(ticks()),
        BACK => Chosen::Back,
        _ => Chosen::Left,
    }
}

/// Acts on a key pressed while nothing is typed, and answers the key when it
/// ends the choice: going ahead, leaving, or going back with no find to drop.
fn acted(choice: &mut Choice, place: Option<usize>, offers: &[Offer]) -> Option<usize> {
    let place = place?;
    let finding = choice.find.is_some();
    let shown = shown(offers, choice);
    choice.acted(place, &shown);
    let ends = [GO_AHEAD, LEAVE].contains(&place) || (place == BACK && !finding);
    ends.then_some(place)
}

/// The offers that show: all that are listed, or those whose material holds
/// what is looked for, whatever its case.
fn shown(offers: &[Offer], choice: &Choice) -> Vec<usize> {
    let typed = choice.find.clone().unwrap_or_default().to_lowercase();
    let matches = |offer: &Offer| offer.material.to_lowercase().contains(&typed);
    let places = offers.iter().enumerate();
    let matching = places.filter(|(place, offer)| choice.lists(*place) && matches(offer));
    matching.map(|(place, _)| place).collect()
}

/// The first nozzle size this offer is installed at, when it is at any.
pub(crate) fn held(offer: &Offer, installed: &[String]) -> Option<String> {
    let at = |size: &&String| installed.iter().any(|name| offer.names(name, size));
    offer.nozzles.iter().find(at).cloned()
}

/// The tick of an offer at this nozzle size, or at the first it comes in.
pub(crate) fn tick(place: usize, offer: &Offer, size: Option<String>) -> Tick {
    let nozzle = size.or(offer.nozzles.first().cloned());
    Tick {
        offer: place,
        nozzle: nozzle.unwrap_or_default(),
    }
}

/// One tick for each ticked offer, at the size it is installed at if any.
fn ticks(offers: &[Offer], ticked: &[bool], held: &[Option<String>]) -> Vec<Tick> {
    let places = offers.iter().enumerate();
    let wanted = places.filter(|(place, _)| ticked[*place]);
    let at = |(place, offer): (usize, &Offer)| tick(place, offer, held[place].clone());
    wanted.map(at).collect()
}

/// The view of the offers listed: by family, with the ticks and the cursor.
fn paint(view: &mut View, offers: &[Offer], marks: (&[Option<String>], &Choice)) {
    let (_, choice) = marks;
    let families = families(offers, marks);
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
fn families(offers: &[Offer], marks: (&[Option<String>], &Choice)) -> Vec<Family> {
    let (held, choice) = marks;
    let mut families: Vec<Family> = Vec::new();
    let listed = offers.iter().enumerate();
    for (place, offer) in listed.filter(|(place, _)| choice.lists(*place)) {
        if families.last().is_none_or(|last| last.name != offer.family) {
            families.push(family(offer));
        }
        let row = row(offer, (&held[place], choice.ticked[place]));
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

fn row(offer: &Offer, marks: (&Option<String>, bool)) -> Row {
    let (held, ticked) = marks;
    Row {
        name: offer.material.clone(),
        ticked: Some(ticked),
        installed: held.is_some(),
        nozzles: offer.nozzles.clone(),
        picked: held
            .as_ref()
            .or(offer.nozzles.first())
            .cloned()
            .into_iter()
            .collect(),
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
