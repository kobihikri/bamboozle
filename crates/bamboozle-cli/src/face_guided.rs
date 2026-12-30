use std::cell::RefCell;
use std::path::Path;

use bamboozle_run::{Change, Face, Offer, Outcome, Plan, Record, Refusal, State, Tick, Verdict};
use bamboozle_tui::{Call, Manner, View};

use crate::choosing;
use crate::sentences;

/// The keys a person answers with, by the names the screen's footer gives.
const KEYS: &str = "enter esc q r space down up d / backspace";
const RECORDS: usize = 7;
pub(crate) const FIND: usize = 8;
pub(crate) const ERASE: usize = 9;
pub(crate) const GO_AHEAD: usize = 0;
pub(crate) const BACK: usize = 1;
pub(crate) const LEAVE: usize = 2;
const AGAIN: usize = 3;
pub(crate) const TICK: usize = 4;
pub(crate) const DOWN: usize = 5;
pub(crate) const UP: usize = 6;

/// The face that guides a person through the screen: each thing the run
/// says becomes the view it hands to `show`, and each answer is a key read
/// from `key`, by the name the screen's footer gives it.
/// Contract: docs/contracts/face.md
pub struct Guided<'a> {
    view: RefCell<View>,
    show: &'a dyn Fn(&View),
    key: &'a dyn Fn() -> String,
}

impl<'a> Guided<'a> {
    /// A face drawing through `show` and hearing the person through `key`.
    pub fn new(show: &'a dyn Fn(&View), key: &'a dyn Fn() -> String) -> Guided<'a> {
        let view = RefCell::new(View::at(State::Starting));
        Guided { view, show, key }
    }

    /// The same face, showing every state in this manner.
    pub fn shown_as(self, manner: Manner) -> Guided<'a> {
        self.view.borrow_mut().manner = manner;
        self
    }

    /// Changes the view and shows it.
    pub(crate) fn drawn(&self, change: impl FnOnce(&mut View)) {
        let mut view = self.view.borrow_mut();
        change(&mut view);
        (self.show)(&view);
    }

    /// Reads one key: its place among the named keys, when it has one,
    /// and the key itself.
    pub(crate) fn heard(&self) -> (Option<usize>, String) {
        let key = (self.key)();
        (KEYS.split_whitespace().position(|name| name == key), key)
    }

    /// Reads keys until one of `known` is pressed, and answers which.
    pub(crate) fn pressed(&self, known: &[usize]) -> usize {
        loop {
            let key = (self.key)();
            let named = KEYS.split_whitespace().position(|name| name == key);
            if let Some(place) = named.filter(|place| known.contains(place)) {
                return place;
            }
        }
    }
}

impl Face for Guided<'_> {
    fn announce(&self, hosts: &[String], whose: &str) {
        self.drawn(|view| {
            view.state = State::Looking;
            view.hosts = hosts.to_vec();
            view.whose = whose.to_string();
        });
    }
    fn choose(&self, offers: &[Offer], installed: &[String]) -> Option<Vec<Tick>> {
        choosing::choose(self, offers, installed)
    }
    fn review(&self, plan: &Plan, folder: &Path) -> Verdict {
        self.drawn(|view| {
            view.state = State::Reviewing;
            view.adds = plan.changes.iter().filter_map(added).collect();
            view.removes = plan.changes.iter().filter_map(removed).collect();
            view.folder = folder.display().to_string();
        });
        let verdicts = [Verdict::Approved, Verdict::Back, Verdict::Quit];
        let said = self.pressed(&[GO_AHEAD, BACK, LEAVE]);
        verdicts.into_iter().nth(said).unwrap_or(Verdict::Quit)
    }
    fn close_studio(&self) -> bool {
        self.drawn(|view| view.state = State::WaitingForStudio);
        self.pressed(&[GO_AHEAD, LEAVE]) == GO_AHEAD
    }
    fn stopped(&self) -> bool {
        false
    }
    fn retry(&self, reason: &str) -> bool {
        self.drawn(|view| {
            view.state = State::Failed;
            view.failed = vec![(String::new(), reason.to_string())];
        });
        self.pressed(&[AGAIN, LEAVE]) == AGAIN
    }
    fn show(&self, record: &Record) {
        let call = Call {
            says: sentences::said(record),
            bytes: record.bytes,
            total: None,
            millis: sentences::millis(record),
            finished: true,
        };
        self.drawn(|view| view.calls.push(call));
    }
    fn result(&self, outcome: &Outcome) {
        self.drawn(|view| {
            view.state = outcome.ended;
            view.planned = outcome.plan.changes.len();
            view.failed = outcome.failed.iter().map(reason).collect();
            view.audit = sentences::audit(outcome);
            view.untouched = sentences::UNTOUCHED.to_string();
        });
        while self.pressed(&[LEAVE, RECORDS]) == RECORDS {
            self.drawn(|view| view.details = !view.details);
        }
    }
}

/// A failure as the view keeps it: the change's name and why.
fn reason(failure: &(String, Refusal)) -> (String, String) {
    (failure.0.clone(), failure.1.reason.clone())
}

/// The name of the preset a change adds.
fn added(change: &Change) -> Option<String> {
    match change {
        Change::Add(preset) => Some(preset.name.clone()),
        Change::Remove(_) => None,
    }
}

/// The name of the preset a change removes.
fn removed(change: &Change) -> Option<String> {
    match change {
        Change::Remove(name) => Some(name.clone()),
        Change::Add(_) => None,
    }
}
