//! The work, a line a filament: clause SCR-31.

use bamboozle_run::State;
use bamboozle_tui::{Stands, View, Work};

use crate::{drawn, rows};

const HAD: &str = "Acme Satin";
const COMING: &str = "Acme Glow";
const REFUSED: &str = "Acme Sturdy";
const LATER: &str = "Acme Marble";
const LONG: &str = "Acme Extraordinarily Long Winded Filament Of Many Words Pro Max";
const SITE_SAID: &str = "the site refused";
const KILOBYTES: u64 = 2048;
const TOOK: u64 = 505;
const MANY: usize = 40;
/// How far below a line its reason stands.
const NEXT: usize = 1;
/// The cells between the margins of the usual window.
const ACROSS: usize = 76;

/// One change with its figures, as it stands.
fn work(name: &str, stands: Stands) -> Work {
    Work {
        bytes: KILOBYTES,
        millis: TOOK,
        ..untried(name, stands)
    }
}

/// One change without figures: its turn has not come, or never came.
fn untried(name: &str, stands: Stands) -> Work {
    Work {
        name: name.to_string(),
        stands,
        ..Work::default()
    }
}

/// One change the maker's site refused.
fn refused() -> Work {
    Work {
        reason: SITE_SAID.to_string(),
        ..work(REFUSED, Stands::Failed)
    }
}

fn at(state: State, work: Vec<Work>) -> View {
    View {
        work,
        ..View::at(state)
    }
}

/// The place of the first row holding the text.
fn place(view: &View, text: &str) -> Option<usize> {
    let rows = rows(&drawn(view));
    rows.iter().position(|row| row.contains(text))
}

/// The first row holding the text, trimmed; empty when there is none.
fn line(view: &View, text: &str) -> String {
    let mut rows = rows(&drawn(view)).into_iter();
    let found = rows.find(|row| row.contains(text));
    found.unwrap_or_default().trim().to_string()
}

// contract: SCR-31
#[test]
fn the_work_shows_a_line_a_filament_and_how_it_stands() {
    let gone = Work {
        removes: true,
        ..work(HAD, Stands::Done)
    };
    let coming = work(COMING, Stands::Getting);
    let later = untried(LATER, Stands::Waiting);
    let view = at(State::Applying, vec![gone, refused(), coming, later]);

    let had = line(&view, HAD);
    assert!(had.starts_with('●') && had.contains("removed"), "{had}");
    assert!(had.contains("2 kB") && had.ends_with("505 ms"));
    assert_eq!(had.chars().count(), ACROSS);
    assert!(line(&view, COMING).contains("downloading…"));
    assert!(line(&view, LATER).contains("waiting"));
    assert!(line(&view, "2 of 4").starts_with("███████████████░"));
    let below = place(&view, REFUSED).map(|row| row + NEXT);
    assert_eq!(place(&view, SITE_SAID), below);
}

// contract: SCR-31
#[test]
fn the_work_keeps_the_line_in_hand_in_view_and_a_name_whole() {
    let numbered = |number: usize| work(&format!("{HAD} {number}"), Stands::Done);
    let mut many: Vec<Work> = (usize::MIN..MANY).map(numbered).collect();
    many.push(work(LONG, Stands::Writing));
    many.extend(vec![untried(LATER, Stands::Waiting); MANY]);

    let whole = line(&at(State::Applying, many.clone()), LONG);
    let ended = at(State::PartlyDone, many);

    assert!(whole.starts_with('›'), "{whole}");
    assert!(!line(&ended, "and more").is_empty(), "a cut is said");
}

// contract: SCR-31
#[test]
fn the_lines_stay_as_the_result_with_the_failed_ones_first() {
    let stopped = untried(LATER, Stands::NotTried);
    let all = vec![work(HAD, Stands::Done), refused(), stopped];
    let view = at(State::PartlyDone, all);

    assert!(place(&view, REFUSED) < place(&view, HAD));
    assert!(line(&view, HAD).contains("added"));
    assert!(line(&view, LATER).contains("not tried"));
    assert!(!line(&view, "3 planned · 1 done · 1 failed · 1 not tried").is_empty());
}
