//! How each change of the plan stands, from the approval to the result, as
//! the run's own calls tell it. Each call moves at most two lines.

use bamboozle_run::{Change, Fate, Outcome, Plan, Record};
use bamboozle_tui::{Stands, Work};

use crate::sentences::millis;

/// The calls that move a line: the one that has a filament's file, and the
/// one that writes a change; each its port, then its operation.
const HAS: &str = "catalogue preset";
const WRITES: &str = "writer apply";
/// What stands between a filament's name and the printer it is for.
const FOR: char = '@';
const ONE: usize = 1;

/// A line for each change of the plan, every one waiting. A filament goes
/// by its own name, unless two of the plan share it.
pub(crate) fn waiting(plan: &Plan) -> Vec<Work> {
    let names: Vec<(&str, bool)> = plan.changes.iter().map(named).collect();
    let own: Vec<&str> = names.iter().map(|(name, _)| own(name)).collect();
    let shared = |one: &str| own.iter().filter(|other| **other == one).count() > ONE;
    let line = |((name, removes), own): (&(&str, bool), &&str)| Work {
        name: [own, name][usize::from(shared(own))].to_string(),
        removes: *removes,
        ..Work::default()
    };
    names.iter().zip(&own).map(line).collect()
}

/// The filament's own name: what comes before the printer it is for.
fn own(name: &str) -> &str {
    name.split(FOR).next().unwrap_or(name).trim()
}

/// The preset a change is of, and whether it removes it.
fn named(change: &Change) -> (&str, bool) {
    match change {
        Change::Add(preset) => (&preset.name, false),
        Change::Remove(name) => (name, true),
    }
}

/// The place of the change in hand.
fn in_hand(work: &[Work]) -> Option<usize> {
    let busy = |work: &Work| matches!(work.stands, Stands::Getting | Stands::Writing);
    work.iter().position(busy)
}

/// Takes the next change in hand, unless one is.
pub(crate) fn begun(work: &mut [Work]) {
    let next = work.iter().position(|work| work.stands == Stands::Waiting);
    let next = next.filter(|_| in_hand(work).is_none());
    if let Some(place) = next {
        let removes = usize::from(work[place].removes);
        work[place].stands = [Stands::Getting, Stands::Writing][removes];
    }
}

/// Has every change that failed wait for its turn again.
pub(crate) fn again(work: &mut [Work]) {
    let failed = work.iter_mut().filter(|work| work.stands == Stands::Failed);
    failed.for_each(|work| {
        work.stands = Stands::Waiting;
        work.reason.clear();
    });
}

/// Moves the change in hand on by a finished call, when it is one that
/// moves a line, and takes the next in hand once this one ended.
pub(crate) fn moved(work: &mut [Work], record: &Record) {
    let call = [record.port, record.operation].join(" ");
    let after = [(HAS, Stands::Writing), (WRITES, Stands::Done)];
    let after = after.into_iter().find(|(by, _)| *by == call);
    if let Some((place, (_, stands))) = in_hand(work).zip(after) {
        let line = &mut work[place];
        line.stands = [Stands::Failed, stands][usize::from(record.answered)];
        line.bytes = line.bytes.max(record.bytes);
        line.millis += millis(record);
        line.reason = record.reason.clone().unwrap_or_default();
    }
    begun(work);
}

/// The lines as the run left them: how each ended, with the figures it had.
pub(crate) fn settled(work: &[Work], outcome: &Outcome) -> Vec<Work> {
    let told = work.len() == outcome.plan.changes.len();
    let lines = [waiting(&outcome.plan), work.to_vec()][usize::from(told)].clone();
    let ended = lines.into_iter().zip(&outcome.fates);
    let ended = ended.map(|(line, fate)| {
        let (stands, reason) = match fate {
            Fate::Done => (Stands::Done, String::new()),
            Fate::Failed(refusal) => (Stands::Failed, refusal.reason.clone()),
            Fate::NotTried => (Stands::NotTried, String::new()),
        };
        Work {
            stands,
            reason,
            ..line
        }
    });
    ended.collect()
}

/// What failed that is no change of the plan, with why.
pub(crate) fn beside(outcome: &Outcome) -> Vec<(String, String)> {
    let planned = |name: &str| {
        outcome
            .plan
            .changes
            .iter()
            .any(|change| named(change).0 == name)
    };
    let failed = outcome.failed.iter().filter(|(name, _)| !planned(name));
    let told = failed.map(|(name, refusal)| (name.clone(), refusal.reason.clone()));
    told.collect()
}
