//! What a person has selected so far on the guided screen.

use crate::keys::{BACK, DOWN, ERASE, FIND, GO_AHEAD, TICK, UP};

const ONE: usize = 1;

/// What is installed and what is ticked, by filament and nozzle size;
/// whether ticking removes; the filament the cursor is on, and the size when
/// its sizes are open; what is looked for when anything is, and whether it
/// is still being typed.
pub(crate) struct Choice {
    pub(crate) held: Vec<Vec<bool>>,
    pub(crate) removing: bool,
    pub(crate) ticked: Vec<Vec<bool>>,
    pub(crate) at: usize,
    pub(crate) size: Option<usize>,
    pub(crate) find: Option<String>,
    typing: bool,
}

impl Choice {
    /// A choice over filaments installed at these sizes: they start ticked
    /// while adding, and nothing does while removing.
    pub(crate) fn over(held: Vec<Vec<bool>>, removing: bool) -> Choice {
        let first = held
            .iter()
            .position(|sizes| !removing || sizes.contains(&true));
        let ticked = |sizes: &Vec<bool>| sizes.iter().map(|there| *there && !removing).collect();
        Choice {
            ticked: held.iter().map(ticked).collect(),
            held,
            removing,
            at: first.unwrap_or_default(),
            size: None,
            find: None,
            typing: false,
        }
    }

    /// Whether this filament is installed at any size.
    pub(crate) fn holds(&self, place: usize) -> bool {
        self.held[place].contains(&true)
    }

    /// Whether this filament is ticked at any size.
    pub(crate) fn ticks(&self, place: usize) -> bool {
        self.ticked[place].contains(&true)
    }

    /// Whether this filament is listed: while removing, only when installed.
    pub(crate) fn lists(&self, place: usize) -> bool {
        !self.removing || self.holds(place)
    }

    /// Of each filament, the sizes that are to be installed in the end.
    pub(crate) fn wanted(&self) -> Vec<Vec<bool>> {
        let left = |(held, ticked): (&bool, &bool)| *held && !ticked;
        let both = self.held.iter().zip(&self.ticked);
        let kept = both.map(|(held, ticked)| held.iter().zip(ticked).map(left).collect());
        if self.removing {
            kept.collect()
        } else {
            self.ticked.clone()
        }
    }

    /// How many filaments the person selected themselves.
    pub(crate) fn selected(&self) -> usize {
        let started = |held: &bool| *held && !self.removing;
        let both = self.held.iter().zip(&self.ticked);
        let turned = both.filter(|(held, ticked)| {
            let mut sizes = held.iter().zip(ticked.iter());
            sizes.any(|(held, ticked)| started(held) != *ticked)
        });
        turned.count()
    }

    /// Whether the keys pressed now are letters of what is looked for.
    pub(crate) fn typing(&self) -> bool {
        self.typing
    }

    /// Takes one key of what is looked for: a letter joins it, the erasing
    /// key takes one away, going ahead keeps it, and going back drops it.
    pub(crate) fn typed(&mut self, place: Option<usize>, letter: &str) {
        self.typing = ![GO_AHEAD, BACK].map(Some).contains(&place);
        let mut text = self.find.take().unwrap_or_default();
        if place == Some(ERASE) {
            text.pop();
        } else if letter.chars().count() == ONE {
            text.push_str(letter);
        }
        self.find = (place != Some(BACK)).then_some(text);
    }

    /// Acts on a key while nothing is typed: goes a level up or down, starts
    /// or drops a find, or moves and ticks where the person is.
    pub(crate) fn acted(&mut self, key: usize, listed: &[usize]) {
        match key {
            BACK => self.back(),
            FIND => self.finds(),
            GO_AHEAD => self.opened(listed.contains(&self.at)),
            _ => self.stayed(key, listed),
        }
    }

    /// Ticks or moves on the level where the person is.
    fn stayed(&mut self, key: usize, listed: &[usize]) {
        if key == TICK && listed.contains(&self.at) {
            self.turned();
        } else {
            self.moved(key, listed);
        }
    }

    /// Goes back to the filaments from their sizes, or drops the find.
    fn back(&mut self) {
        if self.size.take().is_none() {
            self.find = None;
        }
    }

    /// Starts a find, among the filaments alone.
    fn finds(&mut self) {
        if self.size.is_none() {
            self.find = Some(String::new());
            self.typing = true;
        }
    }

    /// Opens the sizes of the filament under the cursor. While removing, a
    /// filament goes whole, so its sizes do not open.
    fn opened(&mut self, stands: bool) {
        let first = (stands && !self.removing).then_some(usize::MIN);
        self.size = self.size.or(first);
    }

    /// Ticks or unticks the size under the cursor, or a filament: at its
    /// first size when it has no tick, and otherwise off every size. While
    /// adding, the tick of what is installed stays.
    fn turned(&mut self) {
        let (held, some) = (&self.held[self.at], self.ticks(self.at));
        let (at, removing) = (self.size, self.removing);
        let sizes = self.ticked[self.at].iter_mut().zip(held).enumerate();
        for (size, (ticked, held)) in sizes {
            let whole = [size == usize::MIN, *ticked][usize::from(some)];
            let meant = at.map_or(whole, |at| at == size);
            *ticked ^= [meant && !held, *held][usize::from(removing)];
        }
    }

    /// Moves the cursor among the sizes, or the filaments listed.
    fn moved(&mut self, key: usize, listed: &[usize]) {
        let last = self.held.get(self.at).map_or(usize::MIN, Vec::len);
        if let Some(size) = self.size {
            self.size = Some(stepped(size, last, key));
        } else if let Some(here) = listed.iter().position(|place| *place == self.at) {
            self.at = listed[stepped(here, listed.len(), key)];
        }
    }
}

/// The row a key leads to from this one, among this many.
fn stepped(here: usize, many: usize, key: usize) -> usize {
    match key {
        DOWN => (here + ONE).min(many.saturating_sub(ONE)),
        UP => here.saturating_sub(ONE),
        _ => here,
    }
}
