//! Asking: clause SCR-29.

use bamboozle_run::{Brought, Glyphs, Mark, State};
use bamboozle_tui::{Asked, Marks, View};

use crate::window::shows;
use crate::{drawn, rows};

const WIDE: u16 = 80;
const NARROW: u16 = 60;
const STEP: &str = "Colour 2 of 9";
const STEP_SHOWN: &str = "Colour · 2 of 9";
const QUESTION: &str = "Whose spools shall it be?";
/// Each answer, and what it means.
const ANSWERS: [(&str, &str); 2] = [
    ("Acme Spools", "had from their own site when you say so"),
    ("Other Spools", "a file you download"),
];
/// A file to bring, its page and its folder, the page longer than a row.
const PLACES: [&str; 3] = [
    "Acme_Presets.zip",
    "https://files.acme.example/pages/downloads/presets/for/every/printer/there/ever/was/index",
    "/Users/somebody/Downloads",
];
/// What the key that goes to the question before says.
const GOES_BACK: &str = " back";
const LAST: usize = 1;

fn asking(back: bool) -> View {
    let answer = |(name, means): (&str, &str)| (name.to_string(), means.to_string());
    let asked = Asked {
        step: STEP.to_string(),
        question: QUESTION.to_string(),
        answers: ANSWERS.map(answer).to_vec(),
        back,
        ..Asked::default()
    };
    View {
        asked,
        cursor: (usize::MIN, LAST),
        ..View::at(State::Asking)
    }
}

// contract: SCR-29
#[test]
fn asking_shows_a_row_for_each_answer_and_marks_the_cursor() {
    let here = Marks::default().mark(Mark::Here);

    let shown = rows(&drawn(&asking(true)));

    let marked: Vec<&String> = shown.iter().filter(|row| row.contains(here)).collect();
    let (last, means) = ANSWERS[LAST];
    let whole = |row: &&String| row.contains(last) && row.contains(means);
    let mut names = ANSWERS.iter().map(|(name, _)| name);
    assert!(shown.iter().any(|row| row.contains(STEP_SHOWN)));
    assert!(shown.iter().any(|row| row.contains(QUESTION)));
    assert!(names.all(|name| shows(&asking(true), WIDE, name)));
    assert_eq!(marked.len(), LAST, "one row is marked");
    assert!(marked.iter().all(whole), "the cursor's: {marked:?}");
}

// contract: SCR-29
#[test]
fn asking_shows_what_an_answer_means_only_where_the_row_holds_it_whole() {
    let ((name, means), view) = (ANSWERS[usize::MIN], asking(false));

    assert!(shows(&view, WIDE, means) && !shows(&view, NARROW, means));
    assert!(shows(&view, NARROW, name));
    assert!(!shows(&view, WIDE, GOES_BACK), "nothing to go back to");
    assert!(shows(&asking(true), WIDE, GOES_BACK));
}

// contract: SCR-30
#[test]
fn a_file_to_bring_is_shown_with_its_page_and_folder_each_whole() {
    let [file, page, folder] = PLACES.map(str::to_string);
    let mut view = asking(true);
    view.asked.answers = Vec::new();
    view.asked.brought = Some(Brought { file, page, folder });
    let letters = |shown: &str| shown.split_whitespace().collect::<String>();

    let shown = letters(&rows(&drawn(&view)).concat());

    let whole = |place: &&&str| shown.contains(&letters(place));
    assert_eq!(PLACES.iter().filter(whole).count(), PLACES.len(), "{shown}");
}
