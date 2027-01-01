//! The keys a person answers the guided face with.

/// Every key, by the name the screen's footer gives it.
pub(crate) const KEYS: &str = "enter esc q space down up d / backspace right left";
/// What stands between the keys a page names.
const BETWEEN: char = '|';
/// The place of each key among those names.
pub(crate) const GO_AHEAD: usize = 0;
pub(crate) const BACK: usize = 1;
pub(crate) const LEAVE: usize = 2;
pub(crate) const TICK: usize = 3;
pub(crate) const DOWN: usize = 4;
pub(crate) const UP: usize = 5;
pub(crate) const RECORDS: usize = 6;
pub(crate) const FIND: usize = 7;
pub(crate) const ERASE: usize = 8;
pub(crate) const IN: usize = 9;
const OUT: usize = 10;

/// The key that lists the others, and what a page's last row calls it.
pub(crate) const HELP: &str = "?";
const HELPS: &str = "? help";

/// The place of a key among those names.
pub(crate) fn place(key: &str) -> Option<usize> {
    KEYS.split_whitespace().position(|name| name == key)
}

/// What a key is heard as where nothing is typed: the arrow that goes a
/// level back is the key that does.
pub(crate) fn heard(key: &str) -> Option<usize> {
    place(key).map(|place| [place, BACK][usize::from(place == OUT)])
}

/// Those of these keys that do something, for the last row of a page:
/// the key that lists them all stands right before the last, the way out.
pub(crate) fn named(keys: &str, does: &[bool]) -> Vec<String> {
    let named = keys.split(BETWEEN).zip(does);
    let named = named.filter(|(_, does)| **does);
    let mut named: Vec<String> = named.map(|(key, _)| key.to_string()).collect();
    let out = named.pop();
    named.extend([HELPS.to_string()].into_iter().chain(out));
    named
}
