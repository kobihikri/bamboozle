//! What a later session cannot work out from the code is written down where
//! it will be read: the lessons file carries each lesson under its own
//! heading.

use std::fs;
use std::io;
use std::path::Path;

const LESSONS: &str = "../../docs/LESSONS.md";

#[test]
fn memory_record_reads_back() -> io::Result<()> {
    let record = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(LESSONS))?;

    let said = record.to_lowercase();
    assert!(
        said.contains("cloud clock"),
        "why a correctly written preset can be reverted at launch"
    );
    assert!(
        said.contains("## the printer"),
        "what the printer makes of a custom filament"
    );
    assert!(
        said.contains("## the studio version"),
        "which Studio the rules were read from"
    );
    Ok(())
}
