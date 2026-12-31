//! How the guided face hears the person: one key at a time, those kept from
//! the time of the work first.

use bamboozle_run::Face;
use bamboozle_tui::Page;

use crate::face_guided::Guided;
use crate::helping::help;
use crate::keys::{HELP, KEYS, LEAVE};
use crate::sentences;

/// What the page of a wait calls the key that ends it.
const STOPS: &str = "esc stop waiting";

impl Guided<'_> {
    /// Keeps this key for what is asked next.
    pub(crate) fn keeps(&self, key: usize) {
        let name = KEYS.split_whitespace().nth(key).map(String::from);
        self.later.borrow_mut().extend(name);
    }

    /// The next key: one kept from the time of the work, or one waited for.
    pub(crate) fn waited(&self) -> String {
        let kept = self.later.borrow_mut().pop_front();
        kept.unwrap_or_else(self.key)
    }

    /// The next key that is not a question about the keys themselves.
    fn next(&self) -> String {
        loop {
            let key = self.waited();
            if key != HELP {
                return key;
            }
            help(self);
        }
    }

    /// Reads one key: its place among the named keys, when it has one,
    /// and the key itself. While a name is typed every key is a letter.
    pub(crate) fn heard(&self, typing: bool) -> (Option<usize>, String) {
        let key = if typing { self.waited() } else { self.next() };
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

    /// Shows that this file is waited for, the page it is had from and the
    /// key that ends the wait.
    pub fn awaiting(&self, file: &str, page: &str) {
        let page = Page {
            empty: sentences::awaiting(file, page),
            keys: vec![STOPS.to_string()],
            ..self.view.borrow().page.clone()
        };
        self.turned(&page);
    }

    /// Whether the person still waits: Esc ends the wait, and so does the
    /// key to leave, which what is asked next hears too.
    pub fn waits(&self) -> bool {
        let stopped = self.stopped();
        let leave = KEYS.split_whitespace().nth(LEAVE);
        let leaves = |key: &String| Some(key.as_str()) == leave;
        !stopped && !self.later.borrow().iter().any(leaves)
    }
}
