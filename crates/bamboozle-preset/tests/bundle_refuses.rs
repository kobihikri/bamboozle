//! A bundle that holds something other than versioned filament presets is
//! refused whole, naming the entry at fault and the reason.

use bamboozle_preset::{Refusal, ZipBundleReader, NOT_A_BUNDLE, NOT_A_FILAMENT, NO_VERSION};
use std::fs;

const REFUSED_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/refused/");
/// A bundle whose one entry is a printer preset.
const PRINTER_BUNDLE: &str = "printer-preset.bbsflmt";
const PRINTER_ENTRY: &str = "Vendor Printer 0.4 nozzle.json";
/// A bundle whose one entry is a filament preset that states no version.
const UNVERSIONED_BUNDLE: &str = "unversioned-preset.bbsflmt";
const UNVERSIONED_ENTRY: &str = "Unversioned PLA @BBL X1C.json";
/// Plain text under a bundle's name.
const TEXT_BUNDLE: &str = "plain-text.bbsflmt";

/// The refusal a malformed bundle is answered with; an error when it was read instead.
fn refusal_of(bundle: &str) -> Result<Refusal, String> {
    let path = format!("{REFUSED_DIR}{bundle}");
    let bytes = fs::read(&path).map_err(|error| format!("{path}: {error}"))?;
    let answered = ZipBundleReader.presets(&bytes);
    answered
        .err()
        .ok_or(format!("{path} was read, not refused"))
}

fn assert_refused(refusal: &Refusal, entry: &str, reason: &str) {
    assert_eq!(
        refusal.entry(),
        entry,
        "the refusal names the entry at fault"
    );
    assert_eq!(refusal.reason(), reason, "and says why it was refused");
}

#[test]
fn bundle_refuses_non_filament_preset() -> Result<(), String> {
    let refusal = refusal_of(PRINTER_BUNDLE)?;

    assert_refused(&refusal, PRINTER_ENTRY, NOT_A_FILAMENT);
    Ok(())
}

#[test]
fn bundle_refuses_missing_version() -> Result<(), String> {
    let refusal = refusal_of(UNVERSIONED_BUNDLE)?;

    assert_refused(&refusal, UNVERSIONED_ENTRY, NO_VERSION);
    Ok(())
}

#[test]
fn bundle_refuses_non_zip() -> Result<(), String> {
    let refusal = refusal_of(TEXT_BUNDLE)?;

    let reason = refusal.reason();
    assert!(
        reason.starts_with(NOT_A_BUNDLE),
        "plain text is no bundle: {reason}"
    );
    Ok(())
}
