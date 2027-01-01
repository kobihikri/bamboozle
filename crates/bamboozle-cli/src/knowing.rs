//! What the pages tell, asked of the strategies chosen. A strategy that
//! refuses leaves its page saying what would fill it.

use std::time::{SystemTime, UNIX_EPOCH};

use bamboozle_cli::Known;
use bamboozle_run::{Acquisition, Catalogue, Recorder, Studio, StudioLocator};

use crate::chosen::Chosen;

/// A moment in seconds since 1970.
fn seconds(moment: SystemTime) -> u64 {
    let since = moment.duration_since(UNIX_EPOCH);
    since.map_or(u64::MIN, |since| since.as_secs())
}

/// Every manufacturer.
fn makers(chosen: &Chosen) -> Vec<&dyn Catalogue> {
    vec![chosen.polymaker.as_ref(), chosen.esun.as_ref()]
}

/// Each manufacturer whose files somebody else published, with who did.
fn gathered(chosen: &Chosen) -> Vec<(String, String)> {
    let makers = makers(chosen).into_iter();
    let others = makers.filter(|maker| maker.publisher() != maker.vendor());
    let named = others.map(|maker| (maker.vendor().to_string(), maker.publisher().to_string()));
    named.collect()
}

/// Each manufacturer whose list was retrieved, with when.
fn lists(chosen: &Chosen) -> Vec<(String, u64)> {
    let makers = makers(chosen);
    let had = |maker: &&dyn Catalogue| {
        let when = chosen.arrivals.retrieved(*maker);
        when.map(|when| (maker.vendor().to_string(), seconds(when)))
    };
    makers.iter().filter_map(had).collect()
}

/// Every printer, and the names of those set up in this Studio.
fn models(chosen: &Chosen, studio: &Studio) -> Known {
    let [every, set_up] = [chosen.locator.every(studio), chosen.locator.set_up(studio)];
    let [every, set_up] = [every, set_up].map(|answer| answer.unwrap_or_default().0);
    Known {
        every,
        set_up: set_up.into_iter().map(|one| one.name).collect(),
        ..Known::default()
    }
}

/// Chooses this printer or leaves it out, and answers why it could not.
pub fn turned(chosen: &Chosen, name: &str) -> Option<String> {
    let found = chosen.locator.find();
    let turned = found.and_then(|(studio, _)| chosen.locator.turn(&studio, name));
    turned.err().map(|refused| refused.reason)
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
        gathered: gathered(chosen),
        now: seconds(SystemTime::now()),
        ..asked
            .map(|studio| models(chosen, studio))
            .unwrap_or_default()
    }
}
