//! The one table of sentences both faces speak from.

use std::path::Path;

use bamboozle_run::{Change, Fate, Outcome, Record};

/// Each recorded call as a past-tense sentence, keyed by its port and
/// operation.
const SAID: &str = "locator.find=Found Bambu Studio|locator.printers=Read your printers|\
    locator.is_running=Checked whether Bambu Studio is open|\
    acquisition.package=Got the manufacturer's files|\
    catalogue.offers=Read what the manufacturer offers|\
    catalogue.preset=Read a filament's settings|\
    recorder.installed=Read what bamboozle installed before|\
    writer.apply=Wrote a change|writer.verify=Checked what was written";
const BETWEEN_ENTRIES: char = '|';
const BETWEEN_KEY_AND_SENTENCE: char = '=';
/// How many microseconds a millisecond holds.
const PER_MILLI: u128 = 1000;
/// What a run leaves alone, as the result's records say it.
pub(crate) const UNTOUCHED: &str = "every other preset and setting of Bambu Studio";
/// What a face asks while Bambu Studio is still open.
pub(crate) const CLOSE_STUDIO: &str = "Please close Bambu Studio, so I can update it.";

/// One finished call as a past-tense sentence, with its reason when refused.
pub(crate) fn said(record: &Record) -> String {
    let key = format!("{}.{}", record.port, record.operation);
    let entries = SAID.split(BETWEEN_ENTRIES);
    let mut pairs = entries.filter_map(|entry| entry.split_once(BETWEEN_KEY_AND_SENTENCE));
    let known = pairs.find(|(name, _)| name.trim() == key);
    let sentence = known.map_or(key.clone(), |(_, sentence)| sentence.to_string());
    match &record.reason {
        Some(reason) => format!("{sentence}, refused: {reason}"),
        None => sentence,
    }
}

/// The whole milliseconds a call took.
pub(crate) fn millis(record: &Record) -> u64 {
    u64::try_from(record.micros / PER_MILLI).unwrap_or(u64::MAX)
}

/// What a call moved and how long it took.
pub(crate) fn measured(record: &Record) -> String {
    format!("{} B in {} ms", record.bytes, millis(record))
}

/// Which hosts the run will contact.
pub(crate) fn contacting(hosts: &[String]) -> String {
    format!("I will contact {}.", hosts.join(", "))
}

/// Which file is waited for, and where the person downloads it.
pub(crate) fn awaiting(file: &str, page: &str) -> String {
    format!("Download {file} from {page}, which opens in your browser. It is taken as soon as it arrives.")
}

/// One change of a plan.
pub(crate) fn change(change: &Change) -> String {
    match change {
        Change::Add(preset) => format!("Add {}", preset.name),
        Change::Remove(name) => format!("Remove {name}"),
    }
}

/// The folder a plan writes in.
pub(crate) fn within(folder: &Path) -> String {
    format!("Writing in {}", folder.display())
}

/// Why a step did not work.
pub(crate) fn failed(reason: &str) -> String {
    format!("This did not work: {reason}")
}

/// How many changes were planned, done and failed.
pub(crate) fn counts(outcome: &Outcome) -> String {
    let done = outcome.fates.iter().filter(|fate| **fate == Fate::Done);
    let (planned, failed) = (outcome.plan.changes.len(), outcome.failed.len());
    format!(
        "{planned} planned · {} done · {failed} failed",
        done.count()
    )
}

/// Where the audit file is, when one was kept.
pub(crate) fn audit(outcome: &Outcome) -> String {
    let path = outcome.audit.as_deref().map(Path::display);
    path.map_or(String::new(), |path| path.to_string())
}
