//! The keys a person answers the guided face with.

/// Every key, by the name the screen's footer gives it.
pub(crate) const KEYS: &str = "enter esc q r space down up d / backspace";
/// The place of each key among those names.
pub(crate) const GO_AHEAD: usize = 0;
pub(crate) const BACK: usize = 1;
pub(crate) const LEAVE: usize = 2;
pub(crate) const AGAIN: usize = 3;
pub(crate) const TICK: usize = 4;
pub(crate) const DOWN: usize = 5;
pub(crate) const UP: usize = 6;
pub(crate) const RECORDS: usize = 7;
pub(crate) const FIND: usize = 8;
pub(crate) const ERASE: usize = 9;
