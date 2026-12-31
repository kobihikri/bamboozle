use std::path::Path;

use bamboozle_run::{Chosen, Face, Maker, Offer, Outcome, Plan, Record, Verdict};

use super::script::Script;
use super::script_studio::change_name;

pub const ASK: &str = "face.ask";
pub const ANNOUNCE: &str = "face.announce";
pub const CHOOSE: &str = "face.choose";
pub const REVIEW: &str = "face.review";
pub const CLOSE: &str = "face.close_studio";
pub const RETRY: &str = "face.retry";
pub const RESULT: &str = "face.result";

impl Face for Script {
    fn ask(&self, makers: &[Maker]) -> Option<Vec<usize>> {
        self.note(ASK);
        self.makers.replace(makers.to_vec());
        let every = Some((usize::MIN..makers.len()).collect());
        self.asks.borrow_mut().pop_front().unwrap_or(every)
    }
    fn announce(&self, _hosts: &[String], _whose: &str) {
        self.note(ANNOUNCE);
    }
    fn choose(&self, _offers: &[Offer], _installed: &[String]) -> Chosen {
        self.note(CHOOSE);
        if self.backs.borrow_mut().pop_front().unwrap_or(false) {
            return Chosen::Back;
        }
        if let Some(names) = self.gone.borrow_mut().pop_front() {
            return Chosen::Gone(names);
        }
        let ticks = self.choices.borrow_mut().pop_front();
        ticks.map_or(Chosen::Left, Chosen::Ticks)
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
