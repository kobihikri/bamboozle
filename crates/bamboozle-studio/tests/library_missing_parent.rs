//! A preset drawing on a profile Studio's system set does not hold is
//! refused, naming the missing profile and the set's version.

use bamboozle_preset::{Preset, Refusal, INCLUDE_KEY, INHERITS_KEY};
use bamboozle_studio::SystemProfileLibrary;

mod support;

/// The version the fixture profile set states in its description.
const SET_VERSION: &str = "02.09.00.93";
const ORPHAN: &str = "Orphan PETG @BBL H2C";
const ABSENT_PROFILE: &str = "Generic PETG @BBL H2C 0.4 nozzle";

/// The refusal a preset is answered with; an error when it resolved instead.
fn refusal_of(preset: &Preset) -> Result<Refusal, String> {
    let resolved = SystemProfileLibrary::open(&support::system_dir()).resolve(preset);
    resolved
        .err()
        .ok_or(format!("{} resolved, not refused", preset.name()))
}

fn assert_names_the_absent(refusal: &Refusal) {
    let reason = refusal.reason();
    assert_eq!(
        refusal.entry(),
        ABSENT_PROFILE,
        "the refusal names the missing profile"
    );
    assert!(
        reason.contains(SET_VERSION),
        "and the profile set's version: {reason}"
    );
}

#[test]
fn library_missing_parent_is_named() -> Result<(), String> {
    let orphan = Preset::named(ORPHAN).with_text(INHERITS_KEY, ABSENT_PROFILE);
    let includer = Preset::named(ORPHAN).with(INCLUDE_KEY, vec![ABSENT_PROFILE.to_string()]);

    assert_names_the_absent(&refusal_of(&orphan)?);
    assert_names_the_absent(&refusal_of(&includer)?);
    Ok(())
}
