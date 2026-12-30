use std::path::Path;

use bamboozle_run::{Face, Offer, Outcome, Plan, Record, Tick, Verdict};

use super::script::Script;
use super::script_studio::change_name;

pub const ANNOUNCE: &str = "face.announce";
pub const CHOOSE: &str = "face.choose";
pub const REVIEW: &str = "face.review";
pub const CLOSE: &str = "face.close_studio";
pub const RETRY: &str = "face.retry";
pub const RESULT: &str = "face.result";

impl Face for Script {
    fn announce(&self, _hosts: &[String], _whose: &str) {
        self.note(ANNOUNCE);
    }
    fn choose(&self, _offers: &[Offer], _installed: &[String]) -> Option<Vec<Tick>> {
        self.note(CHOOSE);
        self.choices.borrow_mut().pop_front()
    }
    fn review(&self, plan: &Plan, _folder: &Path) -> Verdict {
        self.note(REVIEW);
        let changes = plan.changes.iter().map(change_name);
        changes.for_each(|name| self.note(name));
        let said = self.verdicts.borrow_mut().pop_front();
        said.unwrap_or(Verdict::Quit)
    }
    fn close_studio(&self) -> bool {
        self.note(CLOSE);
        !self.running.borrow().is_empty()
    }
    fn stopped(&self) -> bool {
        self.stops.borrow_mut().pop_front().unwrap_or(false)
    }
    fn retry(&self, _reason: &str) -> bool {
        self.note(RETRY);
        self.retries.borrow_mut().pop_front().unwrap_or(false)
    }
    fn show(&self, record: &Record) {
        self.shown_after.borrow_mut().push(self.said().len());
        self.shown.borrow_mut().push(record.clone());
    }
    fn result(&self, _outcome: &Outcome) {
        self.note(RESULT);
    }
}
