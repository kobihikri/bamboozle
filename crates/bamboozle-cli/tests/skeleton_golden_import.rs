//! The command end to end: the golden bundle leaves a preset file in a
//! scratch Studio directory, and a bundle that is not there is refused.

use std::io;
use std::path::Path;

mod support;
use support::{golden_bundle, import, presets, scratch, system_profiles};

const ABSENT_BUNDLE: &str = "no-such-bundle.bbsflmt";
const REFUSED: i32 = 1;

#[test]
fn skeleton_golden_import_writes_a_preset() -> io::Result<()> {
    let studio = scratch("writes")?;

    let ended = import(&golden_bundle(), &studio, &system_profiles()).output()?;

    assert!(
        ended.status.success(),
        "the import of the golden bundle exits 0"
    );
    assert!(
        !presets(&studio).is_empty(),
        "a preset file stands under filament/base"
    );
    Ok(())
}

#[test]
fn skeleton_golden_import_refuses_a_missing_bundle() -> io::Result<()> {
    let studio = scratch("refuses")?;

    let ended = import(Path::new(ABSENT_BUNDLE), &studio, &system_profiles()).output()?;

    assert_eq!(
        ended.status.code(),
        Some(REFUSED),
        "a bundle that is not there is refused"
    );
    assert!(
        presets(&studio).is_empty(),
        "a refused import writes nothing"
    );
    Ok(())
}
