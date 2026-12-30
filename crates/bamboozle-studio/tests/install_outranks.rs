//! A preset written over one the cloud already holds is stamped so the
//! cloud's copy cannot win the next sync: marked as an update, and timed
//! later than the stamp it replaces even when the local clock is behind it.

use bamboozle_studio::replacing_info;

/// A synced preset's `.info`, stamped eight hours ahead of the local clock.
const SYNCED: &str =
    "sync_info = \nuser_id = 9080706050\nsetting_id = PFUSfeedc0de12345678\nbase_id = \nupdated_time = 1700028800\n";
const CLOCK_BEHIND: u64 = 1_700_000_000;
const CLOCK_AHEAD: u64 = 1_700_050_000;
const OUTRANKING: &str =
    "sync_info = update\nuser_id = 9080706050\nsetting_id = PFUSfeedc0de12345678\nbase_id = \nupdated_time = 1700028801\n";
const TIME_BY_CLOCK: &str = "updated_time = 1700050000\n";
/// A preset the cloud has never seen: no setting id to keep, nothing to update.
const UNSYNCED: &str =
    "sync_info = \nuser_id = 9080706050\nsetting_id = \nbase_id = \nupdated_time = 1700028800\n";
const NO_MARK: &str = "sync_info = \n";
const KEPT_ID: &str = "setting_id = PFUSfeedc0de12345678\n";

#[test]
fn install_outranks_later_than_existing() {
    let behind = replacing_info(SYNCED, CLOCK_BEHIND);
    let ahead = replacing_info(SYNCED, CLOCK_AHEAD);

    assert_eq!(behind, OUTRANKING, "one second past the stamp it replaces");
    assert!(
        ahead.ends_with(TIME_BY_CLOCK),
        "the clock's own time once it is later: {ahead}"
    );
}

#[test]
fn install_outranks_keeps_setting_id() {
    let synced = replacing_info(SYNCED, CLOCK_BEHIND);
    let unsynced = replacing_info(UNSYNCED, CLOCK_BEHIND);

    assert!(
        synced.contains(KEPT_ID),
        "the cloud record stays tied: {synced}"
    );
    assert!(
        unsynced.starts_with(NO_MARK),
        "nothing to update where no record stands: {unsynced}"
    );
}
