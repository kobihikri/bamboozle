//! How the guided face hears the person on the review and on the result.

use std::path::Path;

use bamboozle_run::{Glyphs, Mark, Outcome, Plan, State};

use crate::choice::stepped;
use crate::face_guided::Guided;
use crate::keys::{BACK, DOWN, GO_AHEAD, LEAVE, RECORDS, UP};
use crate::progress;
use crate::rooms::context;
use crate::seen::{added, removed};
use crate::sentences;

/// Reads keys until one of these is pressed, and answers which; the arrows
/// move among the rows meanwhile.
pub(crate) fn pressed(face: &Guided, known: &[usize]) -> usize {
    let heard = [known, &[UP, DOWN]].concat();
    loop {
        let key = face.pressed(&heard);
        if known.contains(&key) {
            return key;
        }
        face.drawn(|view| {
            let rows = view
                .page
                .as_ref()
                .map_or(usize::MIN, |page| page.items.len());
            view.cursor.1 = stepped(view.cursor.1, rows, key);
        });
    }
}

/// Keeps what is known of Studio at this moment for the pages that follow.
pub(crate) fn refreshed(face: &Guided) {
    let dot = face.view.borrow().manner.marks.mark(Mark::Dot);
    face.stood.borrow_mut().context = context(&(face.known)(), dot);
}

/// Shows the plan, and answers the key it was met with.
pub(crate) fn review(face: &Guided, plan: &Plan, folder: &Path) -> usize {
    refreshed(face);
    face.drawn(|view| {
        view.state = State::Reviewing;
        view.cursor = Default::default();
        view.work = progress::waiting(plan);
        view.adds = plan.changes.iter().filter_map(added).collect();
        view.removes = plan.changes.iter().filter_map(removed).collect();
        view.folder = folder.display().to_string();
    });
    pressed(face, &[GO_AHEAD, BACK, LEAVE])
}

/// Shows how the run ended until the person leaves, and its records when
/// they ask for them.
pub(crate) fn result(face: &Guided, outcome: &Outcome) {
    refreshed(face);
    face.drawn(|view| {
        view.state = outcome.ended;
        view.cursor = Default::default();
        view.calls = face.calls.take();
        view.work = progress::settled(&view.work, outcome);
        view.failed = progress::beside(outcome);
        view.audit = sentences::audit(outcome);
        view.untouched = sentences::UNTOUCHED.to_string();
    });
    while pressed(face, &[LEAVE, RECORDS]) == RECORDS {
        face.drawn(|view| {
            view.details = !view.details;
            view.cursor = Default::default();
        });
    }
}
