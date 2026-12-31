//! What the runs before this one did, read back from their audits: REC-7.

use std::fs;
use std::io;
use std::path::PathBuf;

use bamboozle_run::{Files, PastRun, Record, Recorder};
use bamboozle_studio::DryRun;

use crate::{answered, audit, FIRST_RUN, GONE, MADE, NEXT_RUN, WHY};

const CASE: &str = "recorder-past";
const NEVER: &str = "recorder-never";
/// The moments of the runs after the first two: one that only looked, a dry
/// run, and the one that asks.
const LOOKED: u64 = 1_798_000_003;
const TRIED: u64 = 1_798_000_004;
const ASKING: u64 = 1_798_000_005;
/// What the calls that write go by; the audit tells them by their port.
const WRITING: &str = "a write";
/// The names of the filaments whose files are made and taken away.
const MATTE: &str = "Matte";
const OLD: &str = "Old";

/// A write that made these files and took these away.
fn wrote(created: &[&str], removed: &[&str]) -> Record {
    let paths = |files: &[&str]| files.iter().map(PathBuf::from).collect();
    let files = Files {
        created: paths(created),
        removed: paths(removed),
        ..Files::default()
    };
    Record {
        files,
        ..answered(WRITING)
    }
}

/// Keeps these records as the audit of the run begun then.
fn ran(begun: u64, records: &[Record]) -> io::Result<()> {
    let (audit, _) = audit(CASE, begun);
    let kept = records.iter().try_for_each(|record| audit.keep(record));
    kept.map_err(|refused| io::Error::other(refused.reason))
}

/// Every run there was, by the moment it began: one that added and failed,
/// one that removed, one that only looked, a dry run, and the one asking.
fn runs() -> Vec<(u64, Vec<Record>)> {
    let refused = Record {
        answered: false,
        reason: Some(WHY.to_string()),
        ..answered(WRITING)
    };
    let tried = Record {
        strategy: DryRun::NAME,
        ..wrote(&MADE, &[])
    };
    let looked = answered(WHY);
    vec![
        (FIRST_RUN, vec![looked.clone(), wrote(&MADE, &[]), refused]),
        (NEXT_RUN, vec![wrote(&[], &[GONE])]),
        (LOOKED, vec![looked]),
        (TRIED, vec![tried]),
        (ASKING, vec![wrote(&MADE, &[])]),
    ]
}

/// What the two that changed something did, newest first.
fn told() -> Vec<PastRun> {
    let first = PastRun {
        begun: FIRST_RUN,
        added: vec![MATTE.to_string()],
        failed: vec![WHY.to_string()],
        ..PastRun::default()
    };
    let next = PastRun {
        begun: NEXT_RUN,
        removed: vec![OLD.to_string()],
        ..PastRun::default()
    };
    vec![next, first]
}

// contract: REC-7
#[test]
fn past_answers_what_each_run_did_newest_first() -> io::Result<()> {
    let (asking, home) = audit(CASE, ASKING);
    drop(fs::remove_dir_all(&home));
    let kept = runs();
    let kept = kept.iter();
    let kept = kept.map(|(begun, records)| ran(*begun, records));
    kept.collect::<io::Result<()>>()?;
    let beside = asking.path().with_file_name("no-moment.jsonl");
    fs::write(beside, WHY)?;

    let past = asking.past().map(|(runs, _)| runs).ok();

    assert_eq!(past, Some(told()));
    Ok(())
}

// contract: REC-7
#[test]
fn past_answers_none_before_any_run() {
    let (asking, home) = audit(NEVER, ASKING);
    drop(fs::remove_dir_all(home));

    assert_eq!(asking.past().ok(), Some((Vec::new(), u64::MIN)));
}
