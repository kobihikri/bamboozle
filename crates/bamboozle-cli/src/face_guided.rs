use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::iter;
use std::path::Path;

use bamboozle_run::{Chosen, Face, Maker, Offer, Outcome, Plan, Record, State, Verdict};
use bamboozle_tui::{Call, Manner, View};

use crate::asking;
use crate::choosing;
use crate::seen::{added, arrived, fresh, reason, removed, writes};
use crate::sentences;

/// The keys a person answers with, by the names the screen's footer gives.
const KEYS: &str = "enter esc q r space down up d / backspace";
const RECORDS: usize = 7;
/// The port that gets a vendor's package.
const PACKAGES: &str = "acquisition";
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
    /// What the person said to do, by its place among what can be done.
    pub(crate) action: Cell<Option<usize>>,
    /// Every call shown, those the work leaves out of the view included.
    calls: RefCell<Vec<Call>>,
    /// Keys pressed while the work went on, for what is asked next.
    later: RefCell<VecDeque<String>>,
    show: &'a dyn Fn(&View),
    key: &'a dyn Fn() -> String,
    now: &'a dyn Fn() -> Option<String>,
}

impl<'a> Guided<'a> {
    /// A face drawing through `show` and hearing the person through `key`.
    pub fn new(show: &'a dyn Fn(&View), key: &'a dyn Fn() -> String) -> Guided<'a> {
        let view = RefCell::new(View::at(State::Starting));
        let calls = RefCell::new(Vec::new());
        Guided {
            view,
            action: Cell::default(),
            calls,
            later: RefCell::default(),
            show,
            key,
            now: &|| None,
        }
    }

    /// The same face, hearing a key pressed while the work goes on through
    /// `now`, which answers at once, with nothing when none is waiting.
    pub fn hearing(self, now: &'a dyn Fn() -> Option<String>) -> Guided<'a> {
        Guided { now, ..self }
    }

    /// The same face, showing every state in this manner.
    pub fn shown_as(self, manner: Manner) -> Guided<'a> {
        self.view.borrow_mut().manner = manner;
        self
    }

    /// Shows that the work goes on from here, and answers so.
    fn working(&self) -> bool {
        self.drawn(|view| {
            view.state = State::Applying;
            view.calls.clear();
        });
        true
    }

    /// Changes the view and shows it.
    pub(crate) fn drawn(&self, change: impl FnOnce(&mut View)) {
        let mut view = self.view.borrow_mut();
        change(&mut view);
        (self.show)(&view);
    }

    /// The next key: one kept from the time of the work, or one waited for.
    fn next(&self) -> String {
        let kept = self.later.borrow_mut().pop_front();
        kept.unwrap_or_else(self.key)
    }

    /// Reads one key: its place among the named keys, when it has one,
    /// and the key itself.
    pub(crate) fn heard(&self) -> (Option<usize>, String) {
        let key = self.next();
        (KEYS.split_whitespace().position(|name| name == key), key)
    }

    /// Reads keys until one of `known` is pressed, and answers which.
    pub(crate) fn pressed(&self, known: &[usize]) -> usize {
        loop {
            let key = self.next();
            let named = KEYS.split_whitespace().position(|name| name == key);
            if let Some(place) = named.filter(|place| known.contains(place)) {
                return place;
            }
        }
    }
}

impl Face for Guided<'_> {
    fn ask(&self, makers: &[Maker]) -> Option<Vec<usize>> {
        asking::ask(self, makers)
    }
    fn announce(&self, hosts: &[String], whose: &str) {
        self.drawn(|view| {
            view.state = State::Looking;
            view.hosts = hosts.to_vec();
            view.whose = whose.to_string();
        });
    }
    fn choose(&self, offers: &[Offer], installed: &[String]) -> Chosen {
        let chosen = choosing::choose(self, offers, installed);
        if let Some(count) = fresh(offers, &chosen, installed) {
            self.drawn(|view| view.getting = Some(count));
        }
        chosen
    }
    fn review(&self, plan: &Plan, folder: &Path) -> Verdict {
        self.drawn(|view| {
            view.state = State::Reviewing;
            view.getting = None;
            view.planned = plan.changes.len();
            view.adds = plan.changes.iter().filter_map(added).collect();
            view.removes = plan.changes.iter().filter_map(removed).collect();
            view.folder = folder.display().to_string();
        });
        let verdicts = [Verdict::Approved, Verdict::Back, Verdict::Quit];
        let said = self.pressed(&[GO_AHEAD, BACK, LEAVE]);
        if said == GO_AHEAD {
            self.working();
        }
        verdicts.into_iter().nth(said).unwrap_or(Verdict::Quit)
    }
    fn close_studio(&self) -> bool {
        self.drawn(|view| view.state = State::WaitingForStudio);
        self.pressed(&[GO_AHEAD, LEAVE]) == GO_AHEAD && self.working()
    }
    fn stopped(&self) -> bool {
        let mut pressed = iter::from_fn(self.now);
        pressed.any(|key| {
            let stops = KEYS.split_whitespace().nth(BACK) == Some(&key);
            self.later.borrow_mut().extend((!stops).then_some(key));
            stops
        })
    }
    fn retry(&self, reason: &str) -> bool {
        self.drawn(|view| {
            view.state = State::Failed;
            view.failed = vec![(String::new(), reason.to_string())];
        });
        self.view.borrow_mut().failed.clear();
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
        self.calls.borrow_mut().push(call.clone());
        let missing = record.port == PACKAGES && !record.answered;
        let why = record.reason.clone().filter(|_| missing);
        self.drawn(|view| {
            view.getting = arrived(view.getting, record);
            let shown = view.state != State::Applying || writes(record);
            view.calls.extend(shown.then_some(call));
            view.failed.extend(why.map(|why| (String::new(), why)));
        });
    }
    fn result(&self, outcome: &Outcome) {
        self.drawn(|view| {
            view.state = outcome.ended;
            view.calls = self.calls.take();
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
