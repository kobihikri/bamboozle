//! The keys of the page a person is on, listed as a page of their own.

use bamboozle_tui::{Item, Page};

use crate::face_guided::Guided;

const TITLE: &str = "Keys";
const MEANS: &str = "What each key does on the page you came from. Right goes in and Left goes back, wherever there is a level to go to.";
const RETURNS: &str = "any key goes back";
/// What stands between a key and what it does.
const GAP: char = ' ';

/// Shows the keys of the page now shown, until any key is pressed, and then
/// that page again.
pub(crate) fn help(face: &Guided) {
    let page = face.view.borrow().page.clone();
    face.turned(&listing(&page));
    face.waited();
    face.turned(&page);
}

fn listing(page: &Page) -> Page {
    let path = page.path.iter().cloned();
    let told = [TITLE, MEANS].map(|line| (String::new(), line.to_string()));
    Page {
        context: page.context.clone(),
        path: path.chain([TITLE.to_string()]).collect(),
        items: page.keys.iter().map(|key| row(key)).collect(),
        details: told.to_vec(),
        keys: vec![RETURNS.to_string()],
        manner: page.manner,
        ..Page::default()
    }
}

fn row(key: &str) -> Item {
    let (name, note) = key.split_once(GAP).unwrap_or((key, ""));
    Item {
        name: name.to_string(),
        note: note.to_string(),
        ..Item::default()
    }
}
