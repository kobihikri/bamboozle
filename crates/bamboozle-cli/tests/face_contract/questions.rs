//! What the guided face asks before the run looks: clause FACE-21.

use std::cell::RefCell;

use bamboozle_cli::Guided;
use bamboozle_run::{Chosen, Face, Maker, State};
use bamboozle_tui::View;

use crate::{offers, FIRST, HOST, LEAVE, SECOND, WHY};

/// The keys of a person who moves about the first question, answers it, goes
/// back to it, answers again and takes the second vendor.
const BACK_AND_ON: &str = "down down down up up up enter esc enter down enter";
/// The keys of a person who answers both questions and then goes back from
/// the filaments, and takes the first vendor.
const FROM_THE_LIST: &str = "enter enter esc enter";

/// The vendors of these names.
pub(crate) fn makers(names: &[&str]) -> Vec<Maker> {
    let maker = |name: &&str| Maker {
        name: name.to_string(),
        brought: None,
    };
    names.iter().map(maker).collect()
}

/// Has the person press these keys and answers what `act` made of it, with
/// the questions put, each once for as long as it stood.
pub(crate) fn pressing<T>(keys: &str, act: impl FnOnce(&Guided) -> T) -> (T, Vec<String>) {
    let questions = RefCell::new(Vec::new());
    let show = |view: &View| {
        let asks = view.state == State::Asking;
        questions
            .borrow_mut()
            .extend(asks.then(|| view.asked.question.clone()));
    };
    let keys = RefCell::new(keys.split_whitespace());
    let key = || keys.borrow_mut().next().unwrap_or(LEAVE).to_string();
    let made = act(&Guided::new(&show, &key));
    let mut questions = questions.take();
    questions.dedup();
    (made, questions)
}

// contract: FACE-21
#[test]
fn what_to_do_and_whose_are_one_question_a_screen() {
    let both = makers(&[HOST, WHY]);

    let (answered, asked) = pressing(BACK_AND_ON, |face| face.ask(&both));
    let (left, _) = pressing(LEAVE, |face| face.ask(&both));

    assert_eq!((answered, left), (Some(vec![SECOND]), None));
    let (what, whose) = (&asked[FIRST], &asked[SECOND]);
    assert_eq!(asked, [what, whose, what, whose].map(String::clone));
    assert_ne!(what, whose);
}

// contract: FACE-21
#[test]
fn a_question_with_one_possible_answer_is_not_a_question_a_screen_is_spent_on() {
    let (answered, asked) = pressing(BACK_AND_ON, |face| face.ask(&makers(&[HOST])));

    assert_eq!(answered, Some(vec![FIRST]));
    assert_eq!(asked.len(), SECOND, "what to do alone: {asked:?}");
}

// contract: FACE-21
#[test]
fn going_back_from_the_filaments_opens_on_the_question_before_them() {
    let both = makers(&[HOST, WHY]);
    let there_and_back = |face: &Guided| {
        let first = face.ask(&both);
        (first, face.choose(&offers(), &[]), face.ask(&both))
    };

    let (made, asked) = pressing(FROM_THE_LIST, there_and_back);

    let taken = Some(vec![FIRST]);
    assert_eq!(made, (taken.clone(), Chosen::Back, taken));
    assert_eq!(asked.len(), SECOND + SECOND, "whose is asked again alone");
}
