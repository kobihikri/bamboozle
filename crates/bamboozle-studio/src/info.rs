//! The `.info` file Studio keeps beside every user preset: who owns it, the
//! cloud record it is tied to, and when it last changed.

use bamboozle_preset::{BASE_ID_KEY, SETTING_ID_KEY};

/// The extension the file beside a preset carries.
/// Contract: docs/contracts/studio-locator.md
pub const INFO_EXTENSION: &str = "info";
/// The rows of the file Studio's own writer adds to the two cloud ids.
const SYNC_INFO_KEY: &str = "sync_info";
const USER_ID_KEY: &str = "user_id";
const UPDATED_TIME_KEY: &str = "updated_time";
/// What parts a row's key from its value.
const PARTED_BY: char = '=';
/// The sync marker that tells Studio the local copy is the newer one.
const UPDATE_MARK: &str = "update";
/// How far past the stamp it replaces a new stamp stands, in seconds.
const ONE_LATER: u64 = 1;

/// The `.info` of a preset written over the one this `.info` stood beside:
/// its owner and cloud ids kept, marked as an update when a cloud record
/// stands, and timed later than the stamp it replaces whatever the clock says.
pub fn replacing_info(existing: &str, now: u64) -> String {
    let row = |key: &str| row_of(existing, key).unwrap_or_default();
    let setting = row(SETTING_ID_KEY);
    let before = row(UPDATED_TIME_KEY).parse().unwrap_or(u64::MIN);
    let stamp = now.max(before.saturating_add(ONE_LATER)).to_string();
    let mark = [UPDATE_MARK].into_iter().find(|_| !setting.is_empty());
    let owner = (USER_ID_KEY, row(USER_ID_KEY));
    let ids = [(SETTING_ID_KEY, setting), (BASE_ID_KEY, row(BASE_ID_KEY))];
    let [tied, based] = ids;
    let timed = (UPDATED_TIME_KEY, stamp.as_str());
    written(&[
        (SYNC_INFO_KEY, mark.unwrap_or_default()),
        owner,
        tied,
        based,
        timed,
    ])
}

/// The `.info` of a preset the cloud has never seen: no setting id and no
/// sync marker, so Studio creates the cloud record on its next sync.
pub fn new_info(user: Option<&str>, updated_time: u64) -> String {
    let stamp = updated_time.to_string();
    let rows = [
        (SYNC_INFO_KEY, ""),
        (USER_ID_KEY, user.unwrap_or_default()),
        (SETTING_ID_KEY, ""),
        (BASE_ID_KEY, ""),
        (UPDATED_TIME_KEY, stamp.as_str()),
    ];
    written(&rows)
}

/// The value standing at a row of an `.info`, without the spaces around it.
fn row_of<'a>(info: &'a str, key: &str) -> Option<&'a str> {
    let rows = info.lines().filter_map(|line| line.split_once(PARTED_BY));
    let mut held = rows.filter(|(name, _)| name.trim() == key);
    held.next().map(|(_, value)| value.trim())
}

/// The rows as Studio writes them, one to a line.
fn written(rows: &[(&str, &str)]) -> String {
    let lines = rows
        .iter()
        .map(|(key, value)| format!("{key} {PARTED_BY} {value}\n"));
    lines.collect()
}
