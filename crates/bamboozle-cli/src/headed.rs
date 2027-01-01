//! Rows of a page under their headings.

use bamboozle_tui::Item;

/// These rows, each under its heading where it has one, and where the row at
/// this place stands among them.
pub(crate) fn headed<'a>(
    rows: impl Iterator<Item = (&'a str, Item)>,
    at: usize,
) -> (Vec<Item>, usize) {
    let (mut items, mut cursor, mut last) = (Vec::new(), usize::MIN, "");
    for (place, (above, row)) in rows.enumerate() {
        if above != last {
            items.push(heading(above));
            last = above;
        }
        if place == at {
            cursor = items.len();
        }
        items.push(row);
    }
    (items, cursor)
}

fn heading(family: &str) -> Item {
    Item {
        name: family.to_string(),
        heading: true,
        ..Item::default()
    }
}
