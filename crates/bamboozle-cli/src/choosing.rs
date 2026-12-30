//! How the guided face lets a person tick the filaments they want.

use bamboozle_run::{Offer, State, Tick};
use bamboozle_tui::{Family, Row, View};

use crate::choice::Choice;
use crate::face_guided::{Guided, BACK, DOWN, FIND, GO_AHEAD, LEAVE, TICK, UP};

/// The keys that mean something while nothing is typed.
const HEARD: [usize; 7] = [GO_AHEAD, LEAVE, TICK, DOWN, UP, FIND, BACK];

/// Shows the offers with what is installed already ticked, moves and ticks
/// by the person's keys, and answers the ticks; none when the person leaves.
pub(crate) fn choose(face: &Guided, offers: &[Offer], installed: &[String]) -> Option<Vec<Tick>> {
    let held: Vec<bool> = offers.iter().map(|offer| holds(offer, installed)).collect();
    let mut choice = Choice::over(held.clone());
    loop {
        face.drawn(|view| paint(view, offers, (&held, &choice)));
        let (place, letter) = heard(face, choice.typing());
        if choice.typing() {
            choice.typed(place, &letter);
            let found = shown(offers, &choice).first().copied();
            choice.at = found.unwrap_or(choice.at);
        } else if let Some(goes_ahead) = acted(&mut choice, place, offers) {
            return goes_ahead.then(|| ticks(offers, &choice.ticked));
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

/// Acts on a key pressed while nothing is typed, and answers whether the
/// person goes ahead or leaves, when the key is either.
fn acted(choice: &mut Choice, place: Option<usize>, offers: &[Offer]) -> Option<bool> {
    let place = place?;
    let shown = shown(offers, choice);
    choice.acted(place, &shown);
    [GO_AHEAD, LEAVE]
        .contains(&place)
        .then_some(place == GO_AHEAD)
}

/// The offers that show: all of them, or those whose material holds what
/// is looked for, whatever its case.
fn shown(offers: &[Offer], choice: &Choice) -> Vec<usize> {
    let typed = choice.find.clone().unwrap_or_default().to_lowercase();
    let matches = |offer: &Offer| offer.material.to_lowercase().contains(&typed);
    let places = offers.iter().enumerate();
    let matching = places.filter(|(_, offer)| matches(offer));
    matching.map(|(place, _)| place).collect()
}

/// Whether a preset of this offer is among the installed ones.
pub(crate) fn holds(offer: &Offer, installed: &[String]) -> bool {
    let (material, printer) = (&offer.material, &offer.printer);
    let named = |nozzle: &String| format!("{material} @{printer} {nozzle} nozzle");
    let mut names = offer.nozzles.iter().map(named);
    names.any(|ending| installed.iter().any(|name| name.ends_with(&ending)))
}

/// One tick for each ticked offer, at the first nozzle size it comes in.
fn ticks(offers: &[Offer], ticked: &[bool]) -> Vec<Tick> {
    let both = offers.iter().enumerate().zip(ticked);
    let wanted = both.filter(|(_, ticked)| **ticked);
    let tick = |((offer, shown), _): ((usize, &Offer), &bool)| Tick {
        offer,
        nozzle: shown.nozzles.first().cloned().unwrap_or_default(),
    };
    wanted.map(tick).collect()
}

/// The view of the offers: by family, with the ticks and the cursor.
fn paint(view: &mut View, offers: &[Offer], marks: (&[bool], &Choice)) {
    let (held, choice) = marks;
    let (ticked, at) = (&choice.ticked, &choice.at);
    view.find.clone_from(&choice.find);
    let mut families: Vec<Family> = Vec::new();
    for (place, offer) in offers.iter().enumerate() {
        if families.last().is_none_or(|last| last.name != offer.family) {
            families.push(family(offer));
        }
        let row = row(offer, (held[place], ticked[place]));
        families
            .last_mut()
            .into_iter()
            .for_each(|last| last.rows.push(row.clone()));
    }
    view.state = State::Choosing;
    view.printer = offers
        .first()
        .map_or(String::new(), |offer| offer.printer.clone());
    view.cursor = cursor(&families, *at);
    view.families = families;
}

fn family(offer: &Offer) -> Family {
    Family {
        name: offer.family.clone(),
        open: true,
        rows: Vec::new(),
    }
}

fn row(offer: &Offer, marks: (bool, bool)) -> Row {
    Row {
        name: offer.material.clone(),
        ticked: Some(marks.1),
        installed: marks.0,
        nozzles: offer.nozzles.clone(),
        picked: offer.nozzles.first().cloned().into_iter().collect(),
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
