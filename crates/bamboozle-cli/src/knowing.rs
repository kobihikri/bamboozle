//! What the pages tell, asked of the strategies chosen. A strategy that
//! refuses leaves its page saying what would fill it.

use std::time::{SystemTime, UNIX_EPOCH};

use bamboozle_cli::Known;
use bamboozle_run::{Acquisition, Catalogue, Recorder, StudioLocator};

use crate::chosen::Chosen;

/// A moment in seconds since 1970.
fn seconds(moment: SystemTime) -> u64 {
    let since = moment.duration_since(UNIX_EPOCH);
    since.map_or(u64::MIN, |since| since.as_secs())
}

/// Each manufacturer whose list was retrieved, with when.
fn lists(chosen: &Chosen) -> Vec<(String, u64)> {
    let makers: &[&dyn Catalogue] = &[&chosen.polymaker, chosen.esun.as_ref()];
    let had = |maker: &&dyn Catalogue| {
        let when = chosen.arrivals.retrieved(*maker);
        when.map(|when| (maker.vendor().to_string(), seconds(when)))
    };
    makers.iter().filter_map(had).collect()
}

/// Everything known at this moment.
pub fn known(chosen: &Chosen) -> Known {
    let studio = chosen.locator.find().ok().map(|(studio, _)| studio);
    let runs = |_| chosen.locator.is_running().is_ok_and(|(runs, _)| runs);
    let asked = studio.as_ref();
    let printers = asked.and_then(|studio| chosen.locator.printers(studio).ok());
    let installed = asked.and_then(|studio| chosen.recorder.installed(studio).ok());
    let past = chosen.recorder.past().unwrap_or_default();
    Known {
        studio: asked.map(runs),
        printers: printers.unwrap_or_default().0,
        installed: installed.unwrap_or_default().0,
        runs: past.0,
        lists: lists(chosen),
        now: seconds(SystemTime::now()),
    }
}
