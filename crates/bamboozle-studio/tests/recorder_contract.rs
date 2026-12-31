//! The recorder contract suite: `docs/contracts/recorder.md`, held against
//! the audit-file strategy on a system whose user's folders are made here.

use bamboozle_run::{Files, Record, Recorder, Studio};
use bamboozle_studio::{AuditFile, HOME_VARIABLE, LINUX};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[path = "recorder_contract/past.rs"]
mod past;
mod scratch;
use scratch::scratch;

/// The moments two runs began, and what a variable of the system that
/// places no folder answers: a name nobody's audit should carry.
const FIRST_RUN: u64 = 1_798_000_001;
const NEXT_RUN: u64 = 1_798_000_002;
const PERSONAL: &str = "ada-at-the-analytical-engine";
/// The calls of a run, in the order it makes them.
const CALLS: [&str; 3] = ["find", "offers", "apply"];
/// A call that failed, and its line from the sequence on and from the
/// port on, with the time kept between them.
const WHY: &str = "the site refused the fetch";
const TOOK: u128 = 1500;
const LINE_OPENS: &str = r#"{"sequence":"1","time":""#;
const LINE_CLOSES: &str = r#"","port":"vendor-site","operation":"download","strategy":"fetch","micros":"1500","bytes":"0","outcome":"failed","reason":"the site refused the fetch","source":"","destination":"","read":"0","written":"0","created":"","changed":"","removed":""}"#;
/// The fields a line carries, in the order it carries them.
const FIELDS: &str = "sequence,time,port,operation,strategy,micros,bytes,outcome,reason,\
    source,destination,read,written,created,changed,removed";
/// A call that read some bytes and wrote the rest: where they came from
/// and went, the files it made and took away, and how its line ends.
const CAME_FROM: &str = "presets.maker.example";
const WENT_TO: &str = "studio/filament";
const MADE: [&str; 2] = ["studio/filament/Matte.json", "studio/filament/Matte.info"];
const GONE: &str = "studio/filament/Old.json";
const MOVED: u64 = 900;
const WRITTEN: u64 = 600;
const LINE_TOUCHED: &str = r#""source":"presets.maker.example","destination":"studio/filament","read":"300","written":"600","created":"studio/filament/Matte.json\nstudio/filament/Matte.info","changed":"","removed":"studio/filament/Old.json"}"#;
/// Where a field's name stands among the pieces a line's quotes part.
const FIRST_NAME: usize = 1;
const TO_THE_NEXT: usize = 4;
/// The cases two runs share, and the tool's record of what it installed
/// in a Studio, as those runs find it.
const PLACED: &str = "recorder-place";
const SURVIVING: &str = "recorder-installed";
const INSTALLS: &str = "kept/by-the-tool.txt";
const INSTALLED: &str = "Maker Matte PLA @Bench 0.4 nozzle\nMaker Silk PLA @Bench 0.4 nozzle\n";

/// The audit of a run on a system whose user's folders stand under the
/// home of a case; every other variable answers something personal.
fn audit(case: &str, begun: u64) -> (AuditFile, PathBuf) {
    let home = scratch(case);
    let stated = [PERSONAL.to_string(), home.to_string_lossy().into_owned()];
    let whose = |name: &str| Some(stated[usize::from(name.contains(HOME_VARIABLE))].clone());
    let audit = AuditFile::on(LINUX, &whose, begun).noting(Path::new(INSTALLS));
    (audit, home)
}

/// One call that answered, moving some bytes.
fn answered(operation: &'static str) -> Record {
    let (port, strategy, answered) = ("writer", "folder", true);
    let (micros, bytes) = (TOOK, FIRST_RUN);
    Record {
        port,
        operation,
        strategy,
        micros,
        bytes,
        answered,
        ..Record::default()
    }
}

/// The lines of a fresh audit file, after these records were kept in it.
fn kept(case: &str, records: &[Record]) -> io::Result<Vec<String>> {
    let (audit, home) = audit(case, FIRST_RUN);
    drop(fs::remove_dir_all(&home));
    let all = records.iter().try_for_each(|record| audit.keep(record));
    all.map_err(|refused| io::Error::other(refused.reason))?;
    let text = fs::read_to_string(audit.path())?;
    Ok(text.lines().map(str::to_string).collect())
}

// contract: REC-1
#[test]
fn each_record_is_one_line_in_the_order_kept() -> io::Result<()> {
    let lines = kept("recorder-order", &CALLS.map(answered))?;

    let ordered = lines.iter().zip(CALLS);
    let ordered = ordered.filter(|(line, call)| line.contains(call));
    assert_eq!(lines.len(), CALLS.len(), "one line a record: {lines:?}");
    assert_eq!(ordered.count(), CALLS.len(), "in the order kept: {lines:?}");
    Ok(())
}

// contract: REC-2
#[test]
fn a_line_carries_every_field_of_the_record() -> io::Result<()> {
    let (port, operation, strategy) = ("vendor-site", "download", "fetch");
    let (micros, reason) = (TOOK, Some(WHY.to_string()));
    let failed = Record {
        port,
        operation,
        strategy,
        micros,
        reason,
        ..Record::default()
    };

    let line = kept("recorder-fields", &[failed])?.concat();

    let time = line.trim_start_matches(LINE_OPENS);
    let time = time.trim_end_matches(LINE_CLOSES);
    assert!(line.starts_with(LINE_OPENS), "it opens: {line}");
    assert!(line.ends_with(LINE_CLOSES), "it closes: {line}");
    assert!(time.parse::<u64>().is_ok(), "the time kept: {time}");
    Ok(())
}

// contract: REC-2
#[test]
fn a_line_names_what_the_call_touched() -> io::Result<()> {
    let files = Files {
        created: MADE.map(PathBuf::from).to_vec(),
        removed: vec![PathBuf::from(GONE)],
        ..Files::default()
    };
    let wrote = Record {
        bytes: MOVED,
        written: WRITTEN,
        source: CAME_FROM.to_string(),
        destination: WENT_TO.to_string(),
        files,
        ..answered(WHY)
    };

    let line = kept("recorder-touched", &[wrote])?.concat();

    assert!(line.ends_with(LINE_TOUCHED), "what it touched: {line}");
    Ok(())
}

// contract: REC-3, REC-5
#[test]
fn the_audit_is_one_file_a_run_under_the_users_folder() -> io::Result<()> {
    let (first, home) = audit(PLACED, FIRST_RUN);
    let (next, _) = audit(PLACED, NEXT_RUN);
    let (blocked, held) = audit("recorder-blocked", FIRST_RUN);
    drop(fs::remove_dir_all(&held));
    drop(fs::remove_file(&held));
    fs::write(&held, PERSONAL)?;

    let refused = blocked.keep(&answered(WHY)).err();

    let why = refused.map(|refused| refused.reason).unwrap_or_default();
    assert!(first.path().starts_with(&home), "under {home:?}");
    assert_ne!(first.path(), next.path(), "a file of its own for each run");
    assert!(why.contains(&*held.to_string_lossy()), "where: {why}");
    Ok(())
}

// contract: REC-4
#[test]
fn what_was_installed_survives_across_runs() -> io::Result<()> {
    let (first, home) = audit(SURVIVING, FIRST_RUN);
    let (next, _) = audit(SURVIVING, NEXT_RUN);
    let (data, filaments) = (home.join(LINUX), home.join(PERSONAL));
    let (studio, record) = (Studio { data, filaments }, home.join(LINUX).join(INSTALLS));
    drop(fs::remove_dir_all(&home));
    let before = first.installed(&studio).ok();
    fs::create_dir_all(record.parent().unwrap_or(&home))?;
    fs::write(&record, INSTALLED)?;

    let after = [first.installed(&studio).ok(), next.installed(&studio).ok()];

    let names: Vec<String> = INSTALLED.lines().map(str::to_string).collect();
    let read = u64::try_from(INSTALLED.len()).unwrap_or(u64::MAX);
    assert_eq!(before, Some((Vec::new(), u64::MIN)), "none before any");
    assert_eq!(after, [Some((names.clone(), read)), Some((names, read))]);
    Ok(())
}

// contract: REC-6
#[test]
fn nothing_personal_is_recorded_beyond_paths() -> io::Result<()> {
    let lines = kept("recorder-personal", &CALLS.map(answered))?;

    let names = |line: &str| {
        let pieces = line.split('"').skip(FIRST_NAME).step_by(TO_THE_NEXT);
        pieces
            .map(str::to_string)
            .collect::<Vec<String>>()
            .join(",")
    };
    let other = lines.iter().filter(|line| names(line) != FIELDS);
    assert_eq!(other.count(), usize::MIN, "only the fields declared");
    assert!(!lines.concat().contains(PERSONAL), "nothing of the user's");
    Ok(())
}
