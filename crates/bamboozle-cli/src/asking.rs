//! What the guided face asks before the run looks: what to do, then whose
//! filaments, one question a screen.

use bamboozle_run::{Maker, State};
use bamboozle_tui::Asked;

use crate::face_guided::{Guided, BACK, DOWN, GO_AHEAD, LEAVE, UP};

const ONE: usize = 1;
const WHOSE_STEP: &str = "Maker 2 of 5";
const WHOSE: &str = "Whose filaments?";
/// What can be done, and what each means. The screen has the words of this
/// question itself: it is the one the state opens on.
const ACTIONS: [(&str, &str); 3] = [
    ("Add filaments", "to Bambu Studio, from their manufacturer"),
    ("Remove filaments", "that I added before"),
    ("Use a file I downloaded", "from the manufacturer's page"),
];

/// Asks both questions and answers the places of the vendors chosen, or none
/// when the person leaves. Once what to do is known, asking again opens on
/// the second question, when it has more than one answer.
pub(crate) fn ask(face: &Guided, makers: &[Maker]) -> Option<Vec<usize>> {
    let known = face.action.take().filter(|_| makers.len() > ONE);
    let mut action = known.map_or_else(|| answer(face, today()), Ok);
    loop {
        face.action.set(Some(action.ok()?));
        let place = answer(face, whose(makers));
        if place != Err(BACK) {
            return place.ok().map(|place| vec![place]);
        }
        action = answer(face, today());
    }
}

fn today() -> Asked {
    Asked {
        answers: ACTIONS.map(row).to_vec(),
        ..Asked::default()
    }
}

fn whose(makers: &[Maker]) -> Asked {
    let names = makers.iter().map(|maker| row((&maker.name, "")));
    Asked {
        step: WHOSE_STEP.to_string(),
        question: WHOSE.to_string(),
        answers: names.collect(),
        back: true,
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
