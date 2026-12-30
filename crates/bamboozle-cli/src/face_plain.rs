use std::path::Path;

use bamboozle_run::{Face, Offer, Outcome, Plan, Record, Tick, Verdict};

use crate::sentences;

/// The face that speaks in plain lines and never waits for a key: what it
/// answers was decided by the flags it is built with.
/// Contract: docs/contracts/face.md
pub struct Plain<'a> {
    ticks: Vec<Tick>,
    yes: bool,
    say: &'a dyn Fn(&str),
}

impl<'a> Plain<'a> {
    /// A face answering `ticks` when asked to choose, approving a plan only
    /// when `yes`, and handing each line it says to `say`.
    pub fn new(ticks: Vec<Tick>, yes: bool, say: &'a dyn Fn(&str)) -> Plain<'a> {
        Plain { ticks, yes, say }
    }
}

impl Face for Plain<'_> {
    fn announce(&self, hosts: &[String], whose: &str) {
        (self.say)(&sentences::contacting(hosts));
        (self.say)(whose);
    }
    fn choose(&self, _offers: &[Offer], _installed: &[String]) -> Option<Vec<Tick>> {
        Some(self.ticks.clone())
    }
    fn review(&self, plan: &Plan, folder: &Path) -> Verdict {
        for change in &plan.changes {
            (self.say)(&sentences::change(change));
        }
        (self.say)(&sentences::within(folder));
        if self.yes {
            return Verdict::Approved;
        }
        Verdict::Quit
    }
    fn close_studio(&self) -> bool {
        (self.say)(sentences::CLOSE_STUDIO);
        false
    }
    fn stopped(&self) -> bool {
        false
    }
    fn retry(&self, reason: &str) -> bool {
        (self.say)(&sentences::failed(reason));
        false
    }
    fn show(&self, record: &Record) {
        let (said, measured) = (sentences::said(record), sentences::measured(record));
        (self.say)(&format!("{said}  {measured}"));
    }
    fn result(&self, outcome: &Outcome) {
        (self.say)(&sentences::counts(outcome));
        for (name, refusal) in &outcome.failed {
            (self.say)(&format!("{name}: {}", refusal.reason));
        }
        (self.say)(&sentences::audit(outcome));
    }
}
