//! How a person goes from Home to what they came to do: each key makes a
//! step, and the page of the place they are then in is shown.

use std::mem;

use bamboozle_run::{Glyphs, Maker, Mark, State};
use bamboozle_tui::{Item, Page};

use crate::errand::Errand;
use crate::face_guided::Guided;
use crate::home::home;
use crate::keys::{named, BACK, DOWN, GO_AHEAD, IN, LEAVE, TICK, UP};
use crate::known::Known;
use crate::place::Place;
use crate::rooms::context;
use crate::stood::Stood;

const HEARD: [usize; 7] = [GO_AHEAD, IN, BACK, LEAVE, DOWN, UP, TICK];
/// The keys a page names, each where it does something.
const NAMED: &str = "space select|arrows move|enter open|esc back|q quit";

/// Walks the places until the person goes about something, and answers the
/// manufacturers it is about; none when they leave. It opens where the last
/// walk ended.
pub(crate) fn ask(face: &Guided, makers: &[Maker]) -> Option<Vec<usize>> {
    let mut stood = face.stood.take();
    let errand = walked(face, makers, &mut stood);
    face.stood.replace(stood);
    let errand = errand?;
    about(face, &errand);
    Some(errand.makers)
}

/// Takes the steps a person asks for until one ends the walk, and answers
/// how it ended.
fn walked(face: &Guided, makers: &[Maker], stood: &mut Stood) -> Option<Errand> {
    let mut known = (face.known)();
    let mut status = String::new();
    loop {
        let home = home(makers, &known);
        let page = Page {
            status: mem::take(&mut status),
            ..page(&home, stood)
        };
        shown(face, (State::Asking, page), &known);
        let key = face.pressed(&HEARD);
        if let Some(after) = turned(face, under(&home, stood), key) {
            (status, known) = after;
        }
        let errand = stepped(&home, stood, key);
        if let Some(ended) = ended(key, errand) {
            return ended;
        }
    }
}

/// Turns the printer under the cursor when this key does, and answers why it
/// could not be, if it could not, with what is known afterwards.
fn turned(face: &Guided, under: Option<&Place>, key: usize) -> Option<(String, Known)> {
    let under = under.filter(|under| key == TICK && under.mark.is_some());
    under.map(|under| {
        let refused = (face.turn)(&under.name);
        (refused.unwrap_or_default(), (face.known)())
    })
}

/// The place the cursor is on.
fn under<'a>(home: &'a Place, stood: &Stood) -> Option<&'a Place> {
    reached(home, stood).holds.get(stood.at)
}

/// Shows a page in the face's own manner, what is known on its first row.
pub(crate) fn shown(face: &Guided, (state, page): (State, Page), known: &Known) {
    face.drawn(|view| {
        view.state = state;
        view.page = Page {
            context: context(known, view.manner.marks.mark(Mark::Dot)),
            manner: view.manner,
            ..page
        };
    });
}

/// How the walk ends, when this key ends it: with an errand, or by leaving.
fn ended(key: usize, errand: Option<Errand>) -> Option<Option<Errand>> {
    let ends = key == LEAVE || errand.is_some();
    ends.then_some(errand)
}

/// Leaves the pages to go about this, remembering the way to it.
fn about(face: &Guided, errand: &Errand) {
    face.removing.set(errand.removing);
    let left = face.view.borrow().page.clone();
    let under = left.items.get(left.cursor).map(|item| item.name.clone());
    let trail = left.path.into_iter().chain(under);
    let mut stood = face.stood.borrow_mut();
    stood.trail = trail.collect();
    stood.context = left.context;
}

/// Takes the step a key asks for, and answers what it sets about, if it does.
fn stepped(home: &Place, stood: &mut Stood, key: usize) -> Option<Errand> {
    let here = reached(home, stood);
    let last = here.holds.len().saturating_sub(usize::from(true));
    let goes = [GO_AHEAD, IN].contains(&key);
    let under = here.holds.get(stood.at).filter(|_| goes);
    match key {
        UP => stood.at = stood.at.saturating_sub(usize::from(true)),
        DOWN => stood.at = last.min(stood.at + usize::from(true)),
        BACK => stood.up(),
        _ => stood.down(under.is_some_and(Place::opens)),
    }
    under.and_then(|under| under.errand.clone())
}

/// The place a person stands in.
fn reached<'a>(home: &'a Place, stood: &Stood) -> &'a Place {
    let down = |place: &'a Place, row: &usize| place.holds.get(*row).unwrap_or(place);
    stood.opened.iter().fold(home, down)
}

/// The names of the places from Home down to where a person stands.
fn path(home: &Place, stood: &Stood) -> Vec<String> {
    let deep = usize::MIN..=stood.opened.len();
    let above = deep.map(|deep| Stood {
        opened: stood.opened[..deep].to_vec(),
        ..Stood::default()
    });
    above
        .map(|above| reached(home, &above).name.clone())
        .collect()
}

/// The page of the place a person stands in.
fn page(home: &Place, stood: &Stood) -> Page {
    let here = reached(home, stood);
    let under = here.holds.get(stood.at);
    let title = under.map(|under| (String::new(), under.name.clone()));
    let told = under.into_iter().flat_map(|under| under.told.clone());
    Page {
        path: path(home, stood),
        items: here.holds.iter().map(row).collect(),
        cursor: stood.at,
        empty: here.empty.clone(),
        details: title.into_iter().chain(told).collect(),
        keys: keys(under, stood),
        ..Page::default()
    }
}

/// The keys that do something here: moving where there are rows, Enter on a
/// row that leads somewhere, Esc below Home, and leaving.
fn keys(under: Option<&Place>, stood: &Stood) -> Vec<String> {
    let leads = under.is_some_and(|under| under.opens() || under.errand.is_some());
    let ticks = under.is_some_and(|under| under.mark.is_some());
    let does = [
        ticks,
        under.is_some(),
        leads,
        !stood.opened.is_empty(),
        true,
    ];
    named(NAMED, &does)
}

fn row(place: &Place) -> Item {
    Item {
        name: place.name.clone(),
        note: place.note.clone(),
        mark: place.mark,
        ..Item::default()
    }
}
