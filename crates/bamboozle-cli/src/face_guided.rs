use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::iter;
use std::path::Path;

use bamboozle_run::{Chosen, Face, Maker, Offer, Outcome, Plan, Record, State, Verdict};
use bamboozle_tui::{Call, Manner, Page, View};

use crate::asking;
use crate::choice::Choice;
use crate::choosing;
use crate::keys::{BACK, GO_AHEAD, KEYS, LEAVE};
use crate::known::Known;
use crate::progress;
use crate::sentences;
use crate::stage;
use crate::staging;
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
    /// What was selected when the review began, for the way back from it.
    pub(crate) kept: RefCell<Option<Choice>>,
    /// Where among the places the person stands.
    pub(crate) stood: RefCell<Stood>,
    /// Every call shown, those the work leaves out of the view included.
    pub(crate) calls: RefCell<Vec<Call>>,
    /// Keys pressed while the work went on, for what is asked next.
    pub(crate) later: RefCell<VecDeque<String>>,
    show: &'a dyn Fn(&View),
    pub(crate) key: &'a dyn Fn() -> String,
    now: &'a dyn Fn() -> Option<String>,
    pub(crate) known: &'a dyn Fn() -> Known,
    pub(crate) turn: &'a dyn Fn(&str) -> Option<String>,
}

impl<'a> Guided<'a> {
    /// A face drawing through `show` and hearing the person through `key`.
    pub fn new(show: &'a dyn Fn(&View), key: &'a dyn Fn() -> String) -> Guided<'a> {
        let view = RefCell::new(View::at(State::Starting));
        let calls = RefCell::new(Vec::new());
        Guided {
            view,
            removing: Cell::default(),
            kept: RefCell::default(),
            stood: RefCell::default(),
            calls,
            later: RefCell::default(),
            show,
            key,
            now: &|| None,
            known: &Known::default,
            turn: &|_| None,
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

    /// The same face, a printer a person turns given to `turn`, which chooses
    /// it or leaves it out and answers why it could not, when it could not.
    pub fn turning(self, turn: &'a dyn Fn(&str) -> Option<String>) -> Guided<'a> {
        Guided { turn, ..self }
    }

    /// The same face, showing every state in this manner.
    pub fn shown_as(self, manner: Manner) -> Guided<'a> {
        self.view.borrow_mut().manner = manner;
        self
    }

    /// Shows that the work goes on from here, and answers so.
    pub(crate) fn working(&self) -> bool {
        self.drawn(|view| {
            view.state = State::Applying;
            view.calls.clear();
            progress::begun(&mut view.work);
        });
        true
    }

    /// Changes the view and shows it, as the page of the state it is in
    /// unless that state is one in which the person is asked.
    pub(crate) fn drawn(&self, change: impl FnOnce(&mut View)) {
        let mut view = self.view.borrow_mut();
        change(&mut view);
        let stood = self.stood.borrow();
        let page = stage::page(&view, (&stood.trail, &stood.context));
        if let Some(page) = page {
            view.page = page;
        }
        (self.show)(&view);
    }

    /// Shows this page in place of the one shown.
    pub(crate) fn turned(&self, page: &Page) {
        self.view.borrow_mut().page = page.clone();
        (self.show)(&self.view.borrow());
    }
}

impl Face for Guided<'_> {
    fn ask(&self, makers: &[Maker]) -> Option<Vec<usize>> {
        asking::ask(self, makers)
    }
    fn announce(&self, hosts: &[String], whose: &str) {
        self.drawn(|view| {
            view.state = State::Looking;
            view.work.clear();
            view.hosts = hosts.to_vec();
            view.whose = whose.to_string();
        });
    }
    fn choose(&self, offers: &[Offer], installed: &[String]) -> Chosen {
        choosing::choose(self, offers, installed)
    }
    fn review(&self, plan: &Plan, folder: &Path) -> Verdict {
        let said = staging::review(self, plan, folder);
        if said != BACK {
            self.kept.take();
        }
        if said == GO_AHEAD {
            self.working();
        }
        let verdicts = [Verdict::Approved, Verdict::Back, Verdict::Quit];
        verdicts.into_iter().nth(said).unwrap_or(Verdict::Quit)
    }
    fn close_studio(&self) -> bool {
        staging::refreshed(self);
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
        staging::retry(self, reason)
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
        staging::result(self, outcome);
    }
}
