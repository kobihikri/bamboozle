//! Text as whole lines of a width, so that what is drawn can be counted.

const BETWEEN: &str = " ";
const ONE: usize = 1;

/// The lines a text takes at this width, ended between words; a word longer
/// than a line goes on over the next.
pub(crate) fn wrapped(text: &str, wide: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    let words = text.split_whitespace();
    for piece in words.flat_map(|word| pieces(word, wide.max(ONE))) {
        let last = lines.pop().unwrap_or_default();
        let joined = [last.as_str(), &piece].join(BETWEEN).trim().to_string();
        let fits = joined.chars().count() <= wide || last.is_empty();
        let kept = [vec![last, piece], vec![joined]];
        lines.extend(kept[usize::from(fits)].clone());
    }
    lines
}

/// A word in parts no longer than a line.
fn pieces(word: &str, wide: usize) -> Vec<String> {
    let cells: Vec<char> = word.chars().collect();
    cells
        .chunks(wide)
        .map(|part| part.iter().collect())
        .collect()
}
