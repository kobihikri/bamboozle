//! What the guided face says of a file the person brings: clause FACE-22.

use std::cell::RefCell;

use bamboozle_cli::Guided;
use bamboozle_run::{Brought, Face, Maker};
use bamboozle_tui::View;

use crate::questions::{makers, pressing};
use crate::{AUDIT, FOLDER, HOST, LEAVE, SECOND, WHY};

/// The keys of a person who uses a file, is told which, goes back from
/// there, uses a file again and has it looked for.
const USE_A_FILE: &str = "down down enter esc down down enter enter";
/// The keys of a person who adds filaments of the vendor whose file is
/// brought, goes back from the file to the vendors, and takes the other.
const ADD_THEN_BACK: &str = "enter down enter esc enter";
/// The keys that lead to the file and stop there.
const TO_THE_FILE: &str = "down down enter";

fn file() -> Brought {
    let [file, page, folder] = [AUDIT, HOST, FOLDER].map(str::to_string);
    Brought { file, page, folder }
}

/// A vendor the tool fetches from, then one whose file the person brings.
fn both() -> Vec<Maker> {
    let mut both = makers(&[HOST, WHY]);
    both[SECOND].brought = Some(file());
    both
}

// contract: FACE-22
#[test]
fn using_a_file_points_at_the_file_its_page_and_its_folder() {
    let pointed = RefCell::new(Vec::new());
    let show = |view: &View| pointed.borrow_mut().push(view.asked.brought.clone());
    let keys = RefCell::new(TO_THE_FILE.split_whitespace());
    let key = || keys.borrow_mut().next().unwrap_or(LEAVE).to_string();

    let left = Guided::new(&show, &key).ask(&both());
    let (looked, _) = pressing(USE_A_FILE, |face| face.ask(&both()));

    assert_eq!(left, None, "nothing is looked for before Enter");
    assert_eq!(pointed.take().pop(), Some(Some(file())));
    assert_eq!(looked, Some(vec![SECOND]), "the one brought alone");
}

// contract: FACE-22
#[test]
fn going_back_from_the_file_points_at_the_vendors_again() {
    let (added, asked) = pressing(ADD_THEN_BACK, |face| face.ask(&both()));

    assert_eq!(added, Some(vec![usize::MIN]), "{asked:?}");
}

// contract: FACE-22
#[test]
fn using_a_file_is_offered_only_where_a_vendor_has_one_brought() {
    let offered = |makers: &[Maker]| {
        let answers = RefCell::new(Vec::new());
        let show = |view: &View| answers.replace(view.asked.answers.clone());
        let show = |view: &View| drop(show(view));
        let left = Guided::new(&show, &|| LEAVE.to_string()).ask(makers);
        assert_eq!(left, None);
        answers.take().len()
    };

    let (with, without) = (offered(&both()), offered(&makers(&[HOST, WHY])));

    assert_eq!(with, without + SECOND, "one thing more can be done");
}
