//! How each change of the plan stands, from the approval to the result.

use bamboozle_run::{Change, Fate, Outcome, Plan};
use bamboozle_tui::{Stands, Work};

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
