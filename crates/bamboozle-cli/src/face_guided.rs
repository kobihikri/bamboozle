use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::iter;
use std::path::Path;

use bamboozle_run::{Chosen, Face, Maker, Offer, Outcome, Plan, Record, State, Verdict};
use bamboozle_tui::{Call, Manner, View};

use crate::asking;
use crate::choosing;
use crate::keys::{AGAIN, BACK, GO_AHEAD, KEYS, LEAVE, RECORDS};
use crate::known::Known;
use crate::progress;
use crate::seen::{added, removed};
use crate::sentences;
use crate::stood::Stood;

/// The port that gets a vendor's package.
const PACKAGES: &str = "acquisition";

/// The face that guides a person through the screen: each thing the run
/// says becomes the view it hands to `show`, and each answer is a key read
/// from `key`, by the name the screen's footer gives it.
/// Contract: docs/contracts/face.md
pub struct Guided<'a> {
    pub(crate) view: RefCell<View>,
    /// Whether filaments are to be removed, not added.
    pub(crate) removing: Cell<bool>,
    /// Where among the places the person stands.
    pub(crate) stood: RefCell<Stood>,
    /// Every call shown, those the work leaves out of the view included.
    calls: RefCell<Vec<Call>>,
    /// Keys pressed while the work went on, for what is asked next.
    later: RefCell<VecDeque<String>>,
    show: &'a dyn Fn(&View),
    key: &'a dyn Fn() -> String,
    now: &'a dyn Fn() -> Option<String>,
    pub(crate) known: &'a dyn Fn() -> Known,
}

impl<'a> Guided<'a> {
    /// A face drawing through `show` and hearing the person through `key`.
    pub fn new(show: &'a dyn Fn(&View), key: &'a dyn Fn() -> String) -> Guided<'a> {
        let view = RefCell::new(View::at(State::Starting));
        let calls = RefCell::new(Vec::new());
        Guided {
            view,
            removing: Cell::default(),
            stood: RefCell::default(),
            calls,
            later: RefCell::default(),
            show,
            key,
            now: &|| None,
            known: &Known::default,
        }
    }

    /// The same face, hearing a key pressed while the work goes on through
    /// `now`, which answers at once, with nothing when none is waiting.
    pub fn hearing(self, now: &'a dyn Fn() -> Option<String>) -> Guided<'a> {
        Guided { now, ..self }
    }

    /// The same face, its pages telling what `known` answers each time a
    /// person comes to them.
    pub fn knowing(self, known: &'a dyn Fn() -> Known) -> Guided<'a> {
        Guided { known, ..self }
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
            progress::begun(&mut view.work);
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
        choosing::choose(self, offers, installed)
    }
    fn review(&self, plan: &Plan, folder: &Path) -> Verdict {
        self.drawn(|view| {
            view.state = State::Reviewing;
            view.work = progress::waiting(plan);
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
            let works = view.state == State::Applying;
            view.calls.extend((!works).then_some(call));
            progress::moved(&mut view.work, record);
            view.failed.extend(why.map(|why| (String::new(), why)));
        });
    }
    fn result(&self, outcome: &Outcome) {
        self.drawn(|view| {
            view.state = outcome.ended;
            view.calls = self.calls.take();
            view.work = progress::settled(&view.work, outcome);
            view.failed = progress::beside(outcome);
            view.audit = sentences::audit(outcome);
            view.untouched = sentences::UNTOUCHED.to_string();
        });
        while self.pressed(&[LEAVE, RECORDS]) == RECORDS {
            self.drawn(|view| view.details = !view.details);
        }
    }
}
