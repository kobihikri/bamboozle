//! Every decision of an import is one row of the journal the command was
//! asked to keep: each parent resolved, the id derived, the file written, a
//! refusal; and a dry run's rows say what was planned, never what was written.

use bamboozle_preset::json_text;
use bamboozle_preset::ports::STAGE_INSTALL;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

mod support;
use support::{golden_bundle, import, presets, scratch, system_profiles};

/// No flag beyond the ones every import here is given.
const PLAIN: &[&str] = &[];

/// One golden import run with more flags: the Studio folder it was aimed at
/// and the rows of the journal it kept.
fn journaled(case: &str, system: &Path, flags: &[&str]) -> io::Result<(PathBuf, Vec<String>)> {
    let studio = scratch(case)?;
    let journal = studio.join("journal.jsonl");
    let mut command = import(&golden_bundle(), &studio, system);
    command.arg("--journal").arg(&journal);
    command.args(flags).output()?;
    let kept = fs::read_to_string(journal).unwrap_or_default();
    Ok((studio, kept.lines().map(str::to_string).collect()))
}

fn field(row: &str, name: &str) -> Option<String> {
    json_text(row.as_bytes(), name)
}

/// The file a run's rows name, when one of them names one.
fn named_file(rows: &[String]) -> Option<String> {
    rows.iter().find_map(|row| field(row, "file"))
}

/// Whether a run's rows give a reason for refusing.
fn reasoned(rows: &[String]) -> bool {
    let reason = rows.iter().find_map(|row| field(row, "reason"));
    reason.is_some_and(|reason| !reason.is_empty())
}

/// What each row decided, in order, a run of the same decision told once.
fn decisions(rows: &[String]) -> Vec<String> {
    let decided = rows.iter().filter_map(|row| field(row, "decision"));
    let mut decided: Vec<String> = decided.collect();
    decided.dedup();
    decided
}

/// The decisions of an import that got as far as placing its preset.
fn through(placing: &str) -> Vec<String> {
    let decided = ["resolved", "identified", placing];
    decided.map(str::to_string).to_vec()
}

#[test]
fn cli_journal_rows_read_back() -> io::Result<()> {
    let nowhere = system_profiles().join("journal-none");

    let (_, rows) = journaled("journal-rows", &system_profiles(), PLAIN)?;
    let (_, refused) = journaled("journal-refused", &nowhere, PLAIN)?;

    let written = named_file(&rows).is_some_and(|file| Path::new(&file).exists());
    let decided = (decisions(&rows), decisions(&refused));
    let expected = (through(STAGE_INSTALL), vec!["refused".to_string()]);
    assert_eq!(decided, expected, "each decision is a row");
    assert!(written, "the written row names a standing file");
    assert!(reasoned(&refused), "a refusal carries its reason");
    Ok(())
}

#[test]
fn cli_journal_dry_run_writes_no_written_row() -> io::Result<()> {
    let (studio, rows) = journaled("journal-dry", &system_profiles(), &["--dry-run"])?;

    let planned = named_file(&rows).is_some_and(|file| !Path::new(&file).exists());
    assert_eq!(
        decisions(&rows),
        through("plan"),
        "a dry run plans, never installs"
    );
    assert!(planned, "the file it names is one it did not write");
    assert!(
        presets(&studio).is_empty(),
        "no preset stands where it would"
    );
    Ok(())
}
