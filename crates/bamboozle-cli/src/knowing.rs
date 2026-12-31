//! What the pages tell, asked of the strategies chosen. A strategy that
//! refuses leaves its page saying what would fill it.

use std::time::{SystemTime, UNIX_EPOCH};

use bamboozle_cli::Known;
use bamboozle_run::{Recorder, StudioLocator};

use crate::chosen::Chosen;

/// Everything known at this moment.
pub fn known(chosen: &Chosen) -> Known {
    let studio = chosen.locator.find().ok().map(|(studio, _)| studio);
    let runs = |_| chosen.locator.is_running().is_ok_and(|(runs, _)| runs);
    let asked = studio.as_ref();
    let printers = asked.and_then(|studio| chosen.locator.printers(studio).ok());
    let installed = asked.and_then(|studio| chosen.recorder.installed(studio).ok());
    let past = chosen.recorder.past().unwrap_or_default();
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    Known {
        studio: asked.map(runs),
        printers: printers.unwrap_or_default().0,
        installed: installed.unwrap_or_default().0,
        runs: past.0,
        lists: Vec::new(),
        now: now.map_or(u64::MIN, |since| since.as_secs()),
    }
}
