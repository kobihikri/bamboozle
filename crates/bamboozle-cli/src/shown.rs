//! How a run is to be shown on the screen, read from the terminal it runs
//! in: whether its marks are asked for in ASCII, and the terminal's name.

/// The variables a locale is named in, the first one set deciding, and what
/// the name of a locale that draws every mark holds.
const LOCALE: &str = "LC_ALL LC_CTYPE LANG";
const DRAWS_EVERY_MARK: &str = "utf";
/// The variable that asks for ASCII marks whatever the locale, and the one
/// that names the terminal.
const ASCII_ASKED: &str = "BAMBOOZLE_ASCII";
const TERMINAL: &str = "TERM";

/// What asks for ASCII marks, when anything does: the variable that says
/// so, or a locale that names no UTF-8; beside it, the terminal's name.
pub fn asked(set: &dyn Fn(&str) -> Option<String>) -> (Option<String>, Option<String>) {
    let named = |name: &str| set(name).filter(|held| !held.is_empty());
    let locale = LOCALE.split_whitespace().find_map(named);
    let locale = locale.unwrap_or_default().to_lowercase();
    let draws = locale.contains(DRAWS_EVERY_MARK);
    let ascii = set(ASCII_ASKED).or((!draws).then(String::new));
    (ascii, set(TERMINAL))
}
