//! How the guided face hears the person on the review and on the result.

use std::path::Path;

use bamboozle_run::{Glyphs, Mark, Outcome, Plan, State};
use bamboozle_tui::{Call, Stands, View};

use crate::choice::stepped;
use crate::face_guided::Guided;
use crate::keys::{AGAIN, BACK, DOWN, GO_AHEAD, LEAVE, RECORDS, UP};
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

/// Shows why the run failed, and answers whether to try again. What was
/// tried already is shown with it, and is shown as the work once more when
/// it is tried again. Any other key is kept for the result.
pub(crate) fn retry(face: &Guided, reason: &str) -> bool {
    let stand = |stands: Stands| {
        let work = &face.view.borrow().work;
        work.iter().any(|work| work.stands == stands)
    };
    let failed = stand(Stands::Failed);
    let tried = failed || stand(Stands::Done);
    let why = (!failed).then(|| (String::new(), reason.to_string()));
    face.drawn(|view| {
        view.state = [State::Failed, State::PartlyDone][usize::from(tried)];
        view.failed = why.into_iter().collect();
    });
    let key = pressed(face, &[AGAIN, BACK, LEAVE, RECORDS]);
    face.view.borrow_mut().failed.clear();
    if key != AGAIN {
        face.keeps(key);
    } else if tried {
        progress::again(&mut face.view.borrow_mut().work);
        face.working();
    }
    key == AGAIN
}

/// Shows how the run ended until the person leaves or goes back, and its
/// records when they ask for them. A run left before anything was changed
/// has nothing to show.
pub(crate) fn result(face: &Guided, outcome: &Outcome) {
    if outcome.ended == State::Left {
        return;
    }
    refreshed(face);
    let calls = face.calls.take();
    face.drawn(|view| ended(view, (calls, outcome)));
    if closed(face) == BACK {
        let mut view = face.view.borrow_mut();
        let manner = view.manner;
        *view = View::at(State::Starting);
        view.manner = manner;
    }
}

/// Reads keys until one ends the result, and answers which.
fn closed(face: &Guided) -> usize {
    loop {
        let key = pressed(face, &[BACK, LEAVE, RECORDS]);
        if key != RECORDS {
            return key;
        }
        face.drawn(turned);
    }
}

/// Puts what the run left in the view.
fn ended(view: &mut View, (calls, outcome): (Vec<Call>, &Outcome)) {
    view.state = outcome.ended;
    view.cursor = Default::default();
    view.calls = calls;
    view.work = progress::settled(&view.work, outcome);
    view.failed = progress::beside(outcome);
    view.audit = sentences::audit(outcome);
    view.untouched = sentences::UNTOUCHED.to_string();
}

/// Turns from the changes to the records, or back.
fn turned(view: &mut View) {
    view.details = !view.details;
    view.cursor = Default::default();
}

impl Guided<'_> {
    /// Whether the person went back from the result, for another run.
    pub fn went_back(&self) -> bool {
        self.view.borrow().state == State::Starting
    }
}
