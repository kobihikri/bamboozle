//! How the guided face lets a person select the filaments they want.

use bamboozle_run::{Chosen, Offer, State, Tick};

use crate::ago::dated;
use crate::asking::shown;
use crate::choice::Choice;
use crate::face_guided::Guided;
use crate::installed::{by_printer, read};
use crate::keys::{BACK, DOWN, FIND, GO_AHEAD, IN, LEAVE, TICK, UP};
use crate::shelf::page;

/// The keys that mean something while nothing is typed.
const HEARD: [usize; 8] = [IN, GO_AHEAD, LEAVE, TICK, DOWN, UP, FIND, BACK];

/// Lets the person select among the offers, or among what is installed when
/// they came to remove, and answers what they selected, or that they went
/// back or left.
pub(crate) fn choose(face: &Guided, offers: &[Offer], installed: &[String]) -> Chosen {
    if face.removing.get() {
        let names = by_printer(installed);
        let here: Vec<Offer> = names.iter().map(|name| read(name)).collect();
        let (key, choice) = selecting(face, &here, &names);
        ended(key, || Chosen::Gone(ticked(&names, &choice.settled())))
    } else {
        let (key, choice) = selecting(face, offers, installed);
        ended(key, || {
            Chosen::Ticks(ticks(offers, &choice.settled().ticked))
        })
    }
}

/// Shows these, moves and selects by the person's keys, and answers the key
/// that ended it with what was selected by then.
fn selecting(face: &Guided, offers: &[Offer], installed: &[String]) -> (usize, Choice) {
    let there = offers.iter().map(|offer| sizes_held(offer, installed));
    let begun = || Choice::over(there.collect(), face.removing.get());
    let mut choice = face.kept.take().unwrap_or_else(begun);
    let known = (face.known)();
    let since = dated(&known, face.stood.borrow().trail.last());
    let key = loop {
        let mut page = page(face, offers, (&choice, &listed(offers, &choice)));
        page.details.extend(since.clone());
        shown(face, (State::Choosing, page), &known);
        if let Some(key) = answered(face, &mut choice, offers) {
            break key;
        }
    };
    let kept = (key == GO_AHEAD).then(|| choice.clone());
    face.kept.replace(kept);
    (key, choice)
}

/// The names that are ticked.
fn ticked(names: &[String], choice: &Choice) -> Vec<String> {
    let places = names.iter().enumerate();
    let ticked = places.filter(|(place, _)| choice.ticks(*place));
    ticked.map(|(_, name)| name.clone()).collect()
}

/// Hears one key and acts on it: a letter of a find, or a step; the keys that
/// move do so while typing too. Answers the key when it ends the choice.
fn answered(face: &Guided, choice: &mut Choice, offers: &[Offer]) -> Option<usize> {
    let (place, letter) = heard(face, choice.typing());
    let moves = [UP, DOWN].map(Some).contains(&place);
    if choice.typing() && !moves {
        spelled(choice, (place, &letter), offers);
        return None;
    }
    acted(choice, place?, offers)
}

/// Takes one key of what is looked for: while it is typed, the cursor is on
/// the first that matches.
fn spelled(choice: &mut Choice, (place, letter): (Option<usize>, &str), offers: &[Offer]) {
    choice.typed(place, letter);
    let found = listed(offers, choice).first().copied();
    let found = found.filter(|_| choice.typing());
    choice.at = found.unwrap_or(choice.at);
}

/// The next key that means something: any key while typing, and otherwise
/// one of those heard; every other is passed over.
fn heard(face: &Guided, typing: bool) -> (Option<usize>, String) {
    loop {
        let key = face.heard(typing);
        if typing || key.0.is_some_and(|place| HEARD.contains(&place)) {
            return key;
        }
    }
}

/// What the key that ended the choice makes of it.
fn ended(key: usize, selected: impl FnOnce() -> Chosen) -> Chosen {
    match key {
        GO_AHEAD => selected(),
        BACK => Chosen::Back,
        _ => Chosen::Left,
    }
}

/// Acts on a key pressed while nothing is typed, and answers the key when it
/// ends the choice: reviewing, leaving, or going back from the filaments
/// with no find to drop.
fn acted(choice: &mut Choice, key: usize, offers: &[Offer]) -> Option<usize> {
    let inside = choice.inside();
    let listed = listed(offers, choice);
    choice.acted(key, &listed);
    let ends = match key {
        GO_AHEAD => choice.meant(listed.contains(&choice.at)),
        BACK => !inside,
        _ => key == LEAVE,
    };
    ends.then_some(key)
}

/// The offers that show: all of them, or those whose material holds what is
/// looked for, whatever its case; those of one family together, the families
/// in the order they are first offered.
fn listed(offers: &[Offer], choice: &Choice) -> Vec<usize> {
    let typed = choice.find.clone().unwrap_or_default().to_lowercase();
    let matches = |offer: &Offer| offer.material.to_lowercase().contains(&typed);
    let places = offers.iter().enumerate();
    let matching = places.filter(|(_, offer)| matches(offer));
    let mut listed: Vec<usize> = matching.map(|(place, _)| place).collect();
    let family = |place: &usize| {
        let kin = |offer: &Offer| offer.family == offers[*place].family;
        offers.iter().position(kin)
    };
    listed.sort_by_cached_key(family);
    listed
}

/// Of each nozzle size of this offer, whether it is installed at it.
fn sizes_held(offer: &Offer, installed: &[String]) -> Vec<bool> {
    let at = |size: &String| installed.iter().any(|name| offer.names(name, size));
    offer.nozzles.iter().map(at).collect()
}

/// The first nozzle size this offer is installed at, when it is at any.
pub(crate) fn held(offer: &Offer, installed: &[String]) -> Option<String> {
    let sizes = offer.nozzles.iter().zip(sizes_held(offer, installed));
    let mut held = sizes.filter(|(_, held)| *held);
    held.next().map(|(size, _)| size.clone())
}

/// The tick of an offer at this nozzle size, or at the first it comes in.
pub(crate) fn tick(place: usize, offer: &Offer, size: Option<String>) -> Tick {
    let nozzle = size.or(offer.nozzles.first().cloned());
    Tick {
        offer: place,
        nozzle: nozzle.unwrap_or_default(),
    }
}

/// One tick for each nozzle size wanted of each offer.
fn ticks(offers: &[Offer], wanted: &[Vec<bool>]) -> Vec<Tick> {
    let places = offers.iter().zip(wanted).enumerate();
    let of = |(place, (offer, wanted)): (usize, (&Offer, &Vec<bool>))| {
        let sizes = offer.nozzles.iter().zip(wanted);
        let sizes = sizes.filter(|(_, wanted)| **wanted);
        let ticks = sizes.map(|(size, _)| tick(place, offer, Some(size.clone())));
        ticks.collect::<Vec<Tick>>()
    };
    places.flat_map(of).collect()
}
