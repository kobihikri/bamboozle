//! The dry run of the command: everything is shown and nothing is written.

use std::io;

use super::{asked, flag, said, ADDITION, MEASURED, YES};

/// Where `--dry-run` stands among the flags.
pub(super) const DRY_RUN: usize = 7;
/// What every line of a dry run begins with.
pub(super) const MARKED: &str = "dry run";
/// What the summary of a dry run says of the changes it did not make.
const NOT_MADE: &str = "would";

// contract: CMD-6
#[test]
fn a_dry_run_shows_the_run_and_leaves_the_folder_unchanged() -> io::Result<()> {
    let wanted = [flag(YES), flag(DRY_RUN)];

    let (before, ended, after) = asked("a-dry-run-leaves-the-folder-unchanged", &wanted)?;

    let said = said(&ended);
    let measured = |line: &str| MEASURED.split('|').all(|part| line.contains(part));
    let last = said.lines().last().unwrap_or_default();
    assert!(ended.status.success(), "the dry run ended well: {said}");
    assert!(said.lines().all(|line| line.starts_with(MARKED)), "{said}");
    assert!(said.lines().any(|line| line.ends_with(ADDITION)));
    assert!(said.lines().any(measured));
    assert!(last.contains(NOT_MADE), "the summary: {last}");
    assert_eq!(after, before);
    Ok(())
}
