//! The identity a custom filament is given, derived as Studio derives it:
//! the id is a letter and the start of an MD5 over the filament's name.
//!
//! One hash per attempt; an attempt is spent only when its id is taken, so
//! the work is linear in the ids taken that happen to collide.

use md5::{Digest, Md5};
use std::iter;

/// What every custom filament id begins with, and how many hex digits follow.
const ID_PREFIX: char = 'P';
const ID_HEX_DIGITS: usize = 7;
/// What joins a logged-in user's id, and a retry's attempt, to the hashed name.
const USER_MARK: char = '@';
const ATTEMPT_MARK: char = '#';

/// The id Studio would give a custom filament of this name: for this user
/// when one is logged in, and clear of the ids already taken.
pub fn filament_id(filament: &str, user: Option<&str>, taken: &[String]) -> String {
    let owner = user.map(|id| format!("{USER_MARK}{id}"));
    let named = format!("{filament}{}", owner.unwrap_or_default());
    let mut attempts = (usize::MIN..).map(|attempt| attempted(&named, attempt));
    let free = attempts.find(|id| !taken.contains(id));
    free.unwrap_or_default()
}

/// The id of one attempt: the first hashes the name as it stands, each later
/// one the name with its attempt appended.
fn attempted(named: &str, attempt: usize) -> String {
    let retry = (attempt > usize::MIN).then(|| format!("{ATTEMPT_MARK}{attempt}"));
    id_of(&format!("{named}{}", retry.unwrap_or_default()))
}

/// The prefix and the leading hex digits of the text's MD5.
fn id_of(hashed: &str) -> String {
    let digest = Md5::digest(hashed.as_bytes());
    let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    let digits = hex.chars().take(ID_HEX_DIGITS);
    iter::once(ID_PREFIX).chain(digits).collect()
}
