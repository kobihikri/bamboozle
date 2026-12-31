//! What the guided face shows and hears while a file the person downloads
//! is waited for: clause FACE-25.

use std::cell::RefCell;

use bamboozle_cli::Guided;
use bamboozle_run::{Chosen, Face};
use bamboozle_tui::View;

use crate::works::STOP;
use crate::{offers, AGAIN, GO_AHEAD, HOST, LEAVE};

/// The file waited for.
const FILE: &str = "Face_Suite.zip";

// contract: FACE-25
#[test]
fn a_wait_for_a_download_says_the_file_its_page_and_the_way_out() {
    let views = RefCell::new(Vec::new());
    let show = |view: &View| views.borrow_mut().push(view.clone());
    let key = || LEAVE.to_string();
    let face = Guided::new(&show, &key);

    face.announce(&[], FILE);
    face.awaiting(FILE, HOST);

    let shown = views.borrow().last().map(|view| view.page.clone());
    let page = shown.unwrap_or_default();
    let says = [FILE, HOST].map(|part| page.empty.contains(part));
    assert_eq!(says, [true, true], "it says both: {}", page.empty);
    assert!(page.keys.iter().any(|key| key.starts_with(STOP)));
}

// contract: FACE-25
#[test]
fn a_wait_for_a_download_ends_on_esc_or_on_leaving_alone() {
    let pressed = RefCell::new(Vec::new());
    let now = || pressed.borrow_mut().pop().map(str::to_string);
    let (show, key) = (|_: &View| {}, || STOP.to_string());
    let face = Guided::new(&show, &key).hearing(&now);
    let waits = |keys: &[&'static str]| {
        pressed.replace(keys.to_vec());
        face.waits()
    };

    let waited = [&[] as &[&str], &[AGAIN, GO_AHEAD], &[STOP]].map(waits);
    let left = Guided::new(&show, &key).hearing(&now);
    pressed.replace(vec![LEAVE]);

    assert_eq!(waited, [true, true, false], "no other key ends it");
    assert!(!left.waits(), "leaving ends it");
    let chosen = left.choose(&offers(), &[]);
    assert_eq!(chosen, Chosen::Left, "and is heard by what is asked next");
}
