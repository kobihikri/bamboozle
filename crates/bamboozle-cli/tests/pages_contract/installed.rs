//! What bamboozle added, listed and removed by name: PAG-9.

use bamboozle_run::{Chosen, Face};
use bamboozle_tui::Page;

use crate::{makers, names, pressing, FIRST, SECOND, TO_INSTALLED};

/// What is installed, by name: one of a manufacturer nobody offers any more.
const HERE: [&str; 3] = [
    "Acme Velvet @Installed Suite One 0.25 nozzle",
    "Gone Maker Shine @Installed Suite Two 0.85 nozzle",
    "Acme Chalk @Installed Suite One 0.55 nozzle",
];
/// The rows as they are listed, each printer above its filaments.
const LISTED: &str =
    "Installed Suite One Acme Velvet Acme Chalk Installed Suite Two Gone Maker Shine";
/// The keys that select the last and review.
const REMOVE_THE_LAST: &str = "down down space enter";
/// The keys that move where nothing is and go back.
const LOOK_AND_LEAVE: &str = "down esc";
/// How many keys do something where nothing is listed: back, help, out.
const WAYS_OUT: usize = 3;

/// What was chosen, and the first page listing it, once the person went to
/// Installed and pressed these keys.
fn removing(keys: &str, here: &[&str]) -> (Chosen, Page) {
    let here: Vec<String> = here.iter().map(ToString::to_string).collect();
    let keys = [TO_INSTALLED, keys].join(" ");
    let (made, pages) = pressing(&keys, |face| {
        let asked = face.ask(&makers());
        (asked, face.choose(&[], &here))
    });
    let (asked, chosen) = made;
    assert_eq!(asked, Some(Vec::new()), "no manufacturer is asked");
    let walked = TO_INSTALLED.split_whitespace().count();
    (chosen, pages[walked].clone())
}

// contract: PAG-9
#[test]
fn installed_lists_what_was_added() {
    let (chosen, page) = removing(REMOVE_THE_LAST, &HERE);

    assert_eq!(names(&page), LISTED);
    assert_eq!(chosen, Chosen::Gone(vec![HERE[SECOND].to_string()]));
    let notes = page.items.iter().map(|item| item.note.as_str());
    let sizes = notes.filter(|note| !note.is_empty()).count();
    assert_eq!(sizes, HERE.len(), "each says its nozzle size");
}

// contract: PAG-9
#[test]
fn nothing_installed_says_so() {
    let (chosen, page) = removing(LOOK_AND_LEAVE, &[]);

    assert_eq!(chosen, Chosen::Back);
    assert_eq!(page.items.len(), FIRST);
    assert!(!page.empty.is_empty());
    assert_eq!(page.keys.len(), WAYS_OUT, "nothing else");
}
