use crate::item::Item;
use crate::manner::Manner;

/// One place of the system, as a person sees it.
/// Contract: docs/contracts/pages.md
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Page {
    /// What is known of Studio and the printer.
    pub context: String,
    /// The places from Home down to this one.
    pub path: Vec<String>,
    /// What this place holds.
    pub items: Vec<Item>,
    /// The row the person is on.
    pub cursor: usize,
    /// What is said in place of the rows when there are none.
    pub empty: String,
    /// What the row under the cursor is: names and what stands at each; the
    /// first is its title, and one with no name is a sentence.
    pub details: Vec<(String, String)>,
    /// What stands at the left of the keys, such as how many are selected.
    pub status: String,
    /// The keys heard here, the most needed first; the last three are the
    /// way back, the help and the way out, and always show.
    pub keys: Vec<String>,
    /// How this page is drawn.
    pub manner: Manner,
}
