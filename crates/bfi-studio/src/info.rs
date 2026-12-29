//! The `.info` file Studio keeps beside every user preset: who owns it, the
//! cloud record it is tied to, and when it last changed.

use bfi_preset::{BASE_ID_KEY, SETTING_ID_KEY};

/// The extension the file beside a preset carries.
pub const INFO_EXTENSION: &str = "info";
/// The rows of the file Studio's own writer adds to the two cloud ids.
const SYNC_INFO_KEY: &str = "sync_info";
const USER_ID_KEY: &str = "user_id";
const UPDATED_TIME_KEY: &str = "updated_time";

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
    let lines = rows.iter().map(|(key, value)| format!("{key} = {value}\n"));
    lines.collect()
}
