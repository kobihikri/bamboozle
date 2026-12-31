//! Applying and the result: clauses SCR-12 to SCR-14, and the way on while
//! Studio runs.

use bamboozle_run::State;
use bamboozle_tui::{Call, Manner, View};

use crate::{drawn, rows};

const WROTE: &str = "Wrote Acme Matte";
const WROTE_NEXT: &str = "Wrote Acme Silk";
const FAILED: &str = "Acme Tough";
const REASON: &str = "the folder could not be written";
const AUDIT: &str = "/home/someone/bamboozle/audit.jsonl";
const UNTOUCHED: &str = "everything else in Bambu Studio";
const PLANNED: usize = 3;
/// The cells between the margins of the usual window: the figures of a
/// record end at the last of them.
const COLUMN: usize = 76;
const BYTES: u64 = 512;
const MILLIS: u64 = 38;
/// What the result of a dry run ends its sentence with, how it begins, and
/// how it counts the changes it did not write.
const WROTE_NOTHING: &str = "nothing was written.";
const ENDED: &str = "Done";
const WOULD: &str = "3 planned · 3 would be done · 0 failed";

/// The key that stops the work, and one that is not heard meanwhile.
const STOPS: &str = "stop";
const DETAILS: &str = "details";

/// A call that has finished, with its figures.
fn wrote(says: &str) -> Call {
    Call {
        says: says.to_string(),
        bytes: BYTES,
        millis: MILLIS,
        finished: true,
        ..Call::default()
    }
}

/// The one drawn row holding the text, trimmed; empty when there is none.
fn line(view: &View, text: &str) -> String {
    let mut all = rows(&drawn(view)).into_iter();
    let found = all.rfind(|row| row.contains(text));
    found.unwrap_or_default().trim().to_string()
}

/// A run of three planned changes that ended with one of them failed.
fn partly_done() -> View {
    View {
        calls: vec![wrote(WROTE), wrote(WROTE_NEXT)],
        planned: PLANNED,
        failed: vec![(FAILED.to_string(), REASON.to_string())],
        audit: AUDIT.to_string(),
        untouched: UNTOUCHED.to_string(),
        ..View::at(State::PartlyDone)
    }
}

// contract: SCR-11
#[test]
fn waiting_for_studio_says_what_to_do() {
    let view = View::at(State::WaitingForStudio);

    assert!(!line(&view, "close Bambu Studio").is_empty());
    assert!(!line(&view, "checking again").is_empty());
    assert!(!line(&view, "esc back").is_empty());
}

// contract: SCR-12
#[test]
fn applying_shows_each_finished_change_with_bytes_and_time() {
    let view = View {
        calls: vec![wrote(WROTE)],
        planned: PLANNED,
        ..View::at(State::Applying)
    };

    assert!(line(&view, WROTE).ends_with("512 B  38 ms"));
    assert_eq!(line(&view, WROTE).chars().count(), COLUMN);
    assert!(line(&view, "1 of 3").starts_with("██████████░"));
}

// contract: SCR-13, SCR-14
#[test]
fn the_result_shows_counts_failures_and_the_audit_path() {
    let view = partly_done();
    let alone = rows(&drawn(&view)).iter().any(|row| row.trim() == "Done.");

    assert!(!line(&view, "3 planned · 2 done · 1 failed").is_empty());
    assert!(!line(&view, "1024 B in 76 ms").is_empty());
    assert!(line(&view, FAILED).ends_with(REASON));
    assert!(line(&view, AUDIT).starts_with("Audit"));
    assert!(!line(&view, "r retry").is_empty());
    assert!(!alone);
}

// contract: SCR-13
#[test]
fn the_audit_lines_open_behind_one_key() {
    let summary = partly_done();
    let details = View {
        details: true,
        ..partly_done()
    };

    assert!(line(&summary, WROTE_NEXT).is_empty());
    assert!(!line(&summary, &["d", DETAILS].join(" ")).is_empty());
    assert!(line(&details, WROTE_NEXT).ends_with("38 ms"));
    assert!(line(&details, "Not touched").ends_with(UNTOUCHED));
}

// contract: SCR-24
#[test]
fn the_result_of_a_dry_run_says_that_nothing_was_written() {
    let wrote = View {
        planned: PLANNED,
        ..View::at(State::Done)
    };
    let manner = Manner {
        dry_run: true,
        ..Manner::default()
    };
    let dry = View {
        manner,
        ..wrote.clone()
    };

    assert!(line(&dry, WROTE_NOTHING).starts_with(ENDED));
    assert!(!line(&dry, WOULD).is_empty());
    assert!(line(&wrote, WROTE_NOTHING).is_empty());
    assert!(line(&wrote, WOULD).is_empty());
}

// contract: SCR-25
#[test]
fn applying_offers_to_stop_and_nothing_else() {
    let view = View::at(State::Applying);

    let footer = line(&view, STOPS);

    assert!(
        footer.ends_with(&["esc", STOPS].join(" ")),
        "the way to stop: {footer}"
    );
    assert_eq!(line(&view, DETAILS), "", "no key nothing hears");
}
