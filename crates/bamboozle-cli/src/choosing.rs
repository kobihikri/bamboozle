//! How the guided face lets a person tick the filaments they want.

use bamboozle_run::{Offer, State, Tick};
use bamboozle_tui::{Family, Row, View};

use crate::face_guided::{Guided, DOWN, GO_AHEAD, LEAVE, TICK, UP};

const ONE: usize = 1;

/// Shows the offers with what is installed already ticked, moves and ticks
/// by the person's keys, and answers the ticks; none when the person leaves.
pub(crate) fn choose(face: &Guided, offers: &[Offer], installed: &[String]) -> Option<Vec<Tick>> {
    let held: Vec<bool> = offers.iter().map(|offer| holds(offer, installed)).collect();
    let mut picked = (held.clone(), usize::MIN);
    loop {
        face.drawn(|view| paint(view, offers, (&held, &picked)));
        let key = face.pressed(&[GO_AHEAD, LEAVE, TICK, DOWN, UP]);
        if key == LEAVE {
            return None;
        }
        if key == GO_AHEAD {
            return Some(ticks(offers, &picked.0));
        }
        moved(&mut picked, key);
    }
}

/// Whether a preset of this offer is among the installed ones.
pub(crate) fn holds(offer: &Offer, installed: &[String]) -> bool {
    let (material, printer) = (&offer.material, &offer.printer);
    let named = |nozzle: &String| format!("{material} @{printer} {nozzle} nozzle");
    let mut names = offer.nozzles.iter().map(named);
    names.any(|ending| installed.iter().any(|name| name.ends_with(&ending)))
}

/// Ticks or unticks the offer under the cursor, or moves the cursor.
fn moved(picked: &mut (Vec<bool>, usize), key: usize) {
    let (ticked, at) = picked;
    let last = ticked.len().saturating_sub(ONE);
    if key == TICK {
        ticked[*at] = !ticked[*at];
    } else if key == DOWN {
        *at = (*at + ONE).min(last);
    } else {
        *at = at.saturating_sub(ONE);
    }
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
fn paint(view: &mut View, offers: &[Offer], marks: (&[bool], &(Vec<bool>, usize))) {
    let (held, (ticked, at)) = marks;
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
