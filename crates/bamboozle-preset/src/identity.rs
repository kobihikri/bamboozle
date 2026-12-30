//! The identity a custom filament is given, derived as Studio derives it:
//! the id is a letter and the start of an MD5 over the filament's name.
//!
//! One hash per attempt; an attempt is spent only when its id is taken, so
//! the work is linear in the ids taken that happen to collide.

use crate::bundle::SETTINGS_ID_KEY;
use crate::flatten::studio_shape::{listed, saved, written};
use crate::preset_json::{INCLUDE_KEY, INHERITS_KEY, NAME_KEY};
use crate::Preset;
use md5::{Digest, Md5};
use std::iter;

/// The keys a standalone preset states its identity under.
/// Contract: docs/contracts/preset-files.md
pub const ID_KEY: &str = "filament_id";
/// Contract: docs/contracts/preset-files.md
pub const FROM_KEY: &str = "from";
/// Contract: docs/contracts/preset-files.md
pub const PRINTERS_KEY: &str = "compatible_printers";
/// The keys that tie a preset to a cloud record or a system preset.
/// Contract: docs/contracts/preset-files.md
pub const SETTING_ID_KEY: &str = "setting_id";
/// Contract: docs/contracts/preset-files.md
pub const BASE_ID_KEY: &str = "base_id";
/// What a preset the user owns states as its origin.
/// Contract: docs/contracts/preset-files.md
pub const USER_ORIGIN: &str = "User";

/// The standalone presets one flattened preset becomes, one per compatible printer.
/// Contract: docs/contracts/preset-files.md
pub fn standalone_presets(flat: &Preset, user: Option<&str>, taken: &[String]) -> Vec<Preset> {
    let filament = filament_name(flat.name());
    let id = filament_id(filament, user, taken);
    let printers = flat.value(PRINTERS_KEY).unwrap_or_default();
    let named = printers
        .iter()
        .map(|printer| for_printer(flat, filament, printer));
    named.map(|preset| preset.with_text(ID_KEY, &id)).collect()
}

/// What joins a filament's name to the printer a preset is for.
const PRINTER_MARK: &str = " @";
/// The keys a standalone preset does not carry.
const TIES: [&str; 3] = [SETTING_ID_KEY, BASE_ID_KEY, INCLUDE_KEY];

/// The filament a preset name belongs to: what stands before the printer.
fn filament_name(preset_name: &str) -> &str {
    let split = preset_name.split_once(PRINTER_MARK);
    split.map_or(preset_name, |(filament, _)| filament)
}

/// The preset for one printer: the flat preset's values under the name of
/// the filament and that printer, with no parent and the user as its origin.
fn for_printer(flat: &Preset, filament: &str, printer: &str) -> Preset {
    let name = format!("{filament}{PRINTER_MARK}{printer}");
    let kept = flat.keys().filter(|key| !TIES.contains(key) && saved(key));
    let carried = kept.fold(Preset::named(&name), |preset, key| {
        copied(preset, flat, key)
    });
    let renamed = carried
        .with_text(NAME_KEY, &name)
        .with(SETTINGS_ID_KEY, vec![name]);
    let owned = renamed
        .with_text(INHERITS_KEY, "")
        .with_text(FROM_KEY, USER_ORIGIN);
    owned.with(PRINTERS_KEY, vec![printer.to_string()])
}

/// One setting of the flat preset written as it stands, text or list.
fn copied(preset: Preset, flat: &Preset, key: &str) -> Preset {
    let text = flat.text(key);
    let lists = flat.value(key).filter(|_| text.is_none());
    let values = lists.unwrap_or_default().iter();
    let alone = text.filter(|_| listed(key)).map(str::to_string);
    let list = alone.into_iter().chain(values.map(|value| written(value)));
    match text.filter(|_| !listed(key)) {
        Some(text) => preset.with_text(key, text),
        None => preset.with(key, list.collect()),
    }
}

/// What every custom filament id begins with, and how many hex digits follow.
const ID_PREFIX: char = 'P';
const ID_HEX_DIGITS: usize = 7;
/// What joins a logged-in user's id, and a retry's attempt, to the hashed name.
const USER_MARK: char = '@';
const ATTEMPT_MARK: char = '#';

/// The id Studio would give a custom filament of this name: for this user
/// when one is logged in, and clear of the ids already taken.
/// Contract: docs/contracts/preset-files.md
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
