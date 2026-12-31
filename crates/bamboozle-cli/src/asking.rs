//! What the guided face asks before the run looks: what to do, then whose
//! filaments, one question a screen, then which file to bring for a vendor
//! the tool does not fetch from.

use bamboozle_run::{Maker, State};
use bamboozle_tui::Asked;

use crate::face_guided::Guided;
use crate::keys::{BACK, DOWN, GO_AHEAD, LEAVE, UP};

const ONE: usize = 1;
const WHOSE_STEP: &str = "Maker 2 of 5";
const WHOSE: &str = "Whose filaments?";
/// What the person is told when the file is theirs to bring, and how each
/// vendor's files arrive.
const BRING_IT: &str = "Download this file, then press Enter.";
const ARRIVES: [&str; 2] = ["I get the files for you", "you download one file yourself"];
/// The places, among what can be done, of removing filaments and of using a file the person brings.
pub(crate) const REMOVE: usize = 1;
const USE_A_FILE: usize = 2;
/// What can be done, and what each means. The screen has the words of this
/// question itself: it is the one the state opens on.
const ACTIONS: [(&str, &str); 3] = [
    ("Add filaments", "to Bambu Studio, from their manufacturer"),
    ("Remove filaments", "that I added before"),
    ("Use a file I downloaded", "from the manufacturer's page"),
];

/// Asks both questions and answers the place of the vendor chosen, or none
/// when the person leaves. Once what to do is known, asking again opens on
/// the second question, when it has more than one answer.
pub(crate) fn ask(face: &Guided, makers: &[Maker]) -> Option<Vec<usize>> {
    let known = face.action.take().filter(|_| makers.len() > ONE);
    let mut action = known.map_or_else(|| answer(face, today(makers)), Ok);
    loop {
        let chosen = action.ok()?;
        face.action.set(Some(chosen));
        let place = vendor(face, chosen, makers);
        if place != Err(BACK) {
            face.of(place.ok().map(|place| makers[place].name.as_str()));
            return place.ok().map(|place| vec![place]);
        }
        action = answer(face, today(makers));
    }
}

/// The place of the vendor chosen for this action, the file it needs
/// pointed at, or the key the person went back or left with.
fn vendor(face: &Guided, action: usize, makers: &[Maker]) -> Result<usize, usize> {
    let offered = offered(action, makers);
    loop {
        let (place, maker) = offered[answer(face, whose(&offered))?];
        let pointed = pointed(face, maker);
        let another = (pointed == Err(BACK)) & (offered.len() > ONE);
        if !another {
            return pointed.map(|()| place);
        }
    }
}

/// The vendors this can be done with, each with its place among them all:
/// every one, or those alone whose file the person brings.
fn offered(action: usize, makers: &[Maker]) -> Vec<(usize, &Maker)> {
    let places = makers.iter().enumerate();
    let fits = |maker: &Maker| action != USE_A_FILE || maker.brought.is_some();
    places.filter(|(_, maker)| fits(maker)).collect()
}

/// Says which file to bring, when the vendor's is the person's to bring,
/// and waits until it is to be looked for.
fn pointed(face: &Guided, maker: &Maker) -> Result<(), usize> {
    let Some(brought) = maker.brought.clone() else {
        return Ok(());
    };
    face.drawn(|view| {
        view.state = State::Asking;
        view.asked = Asked {
            step: WHOSE_STEP.to_string(),
            question: BRING_IT.to_string(),
            brought: Some(brought),
            back: true,
            ..Asked::default()
        };
    });
    let key = face.pressed(&[GO_AHEAD, BACK, LEAVE]);
    [Err(key), Ok(())][usize::from(key == GO_AHEAD)]
}

/// The first question; using a file is offered only where one is brought.
fn today(makers: &[Maker]) -> Asked {
    let brings = makers.iter().any(|maker| maker.brought.is_some());
    let offered = &ACTIONS[..USE_A_FILE + usize::from(brings)];
    Asked {
        answers: offered.iter().copied().map(row).collect(),
        ..Asked::default()
    }
}

fn whose(makers: &[(usize, &Maker)]) -> Asked {
    let arrives = |maker: &Maker| ARRIVES[usize::from(maker.brought.is_some())];
    let names = makers.iter();
    let names = names.map(|(_, maker)| row((&maker.name, arrives(maker))));
    Asked {
        step: WHOSE_STEP.to_string(),
        question: WHOSE.to_string(),
        answers: names.collect(),
        back: true,
        ..Asked::default()
    }
}

fn row((name, means): (&str, &str)) -> (String, String) {
    (name.to_string(), means.to_string())
}

/// The place of the answer the person gives, or the key they went back or
/// left with. A question with one possible answer is not put.
fn answer(face: &Guided, asked: Asked) -> Result<usize, usize> {
    let last = asked.answers.len().saturating_sub(ONE);
    if last == usize::MIN {
        return Ok(last);
    }
    picked(face, &asked, last)
}

/// Puts the question and moves the cursor until a key answers it or ends it.
fn picked(face: &Guided, asked: &Asked, last: usize) -> Result<usize, usize> {
    let known = [UP, DOWN, GO_AHEAD, LEAVE, BACK];
    let known = &known[..known.len() - usize::from(!asked.back)];
    let mut at = usize::MIN;
    loop {
        face.drawn(|view| {
            view.state = State::Asking;
            view.asked = asked.clone();
            view.cursor = (usize::MIN, at);
        });
        let key = face.pressed(known);
        let Some(next) = moved(key, at, last) else {
            return [Err(key), Ok(at)][usize::from(key == GO_AHEAD)];
        };
        at = next;
    }
}

/// Where the key moves the cursor; none when it is not a key that moves it.
fn moved(key: usize, at: usize, last: usize) -> Option<usize> {
    match key {
        UP => Some(at.saturating_sub(ONE)),
        DOWN => Some(last.min(at + ONE)),
        _ => None,
    }
}
