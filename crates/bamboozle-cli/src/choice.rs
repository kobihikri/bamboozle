//! What a person has selected so far on the guided screen.

use bamboozle_run::Mark;

use crate::keys::{BACK, DOWN, ERASE, FIND, GO_AHEAD, IN, TICK, UP};

const ONE: usize = 1;

/// What is installed and what is ticked, by filament and nozzle size;
/// whether what is ticked is removed; the filament the cursor is on, and the size when
/// its sizes are open; what is looked for when anything is, and whether it
/// is still being typed.
#[derive(Clone)]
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
    /// while adding. While removing every one is, so that none is held.
    pub(crate) fn over(held: Vec<Vec<bool>>, removing: bool) -> Choice {
        let kept = |sizes: Vec<bool>| sizes.iter().map(|there| *there && !removing).collect();
        let held: Vec<Vec<bool>> = held.into_iter().map(kept).collect();
        Choice {
            ticked: held.clone(),
            held,
            removing,
            at: usize::MIN,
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

    /// How this filament is ticked: at every size, at some, or at none.
    pub(crate) fn mark(&self, place: usize) -> Mark {
        let sizes = &self.ticked[place];
        match (sizes.contains(&true), sizes.contains(&false)) {
            (true, true) => Mark::Partly,
            (true, false) => Mark::Ticked,
            _ => Mark::Unticked,
        }
    }

    /// How many filaments the person selected themselves.
    pub(crate) fn selected(&self) -> usize {
        let both = self.held.iter().zip(&self.ticked);
        let turned = both.filter(|(held, ticked)| held != ticked);
        turned.count()
    }

    /// Whether there is something to go on with: what is selected, or the row
    /// under the cursor where one stands there.
    pub(crate) fn meant(&self, stands: bool) -> bool {
        stands || self.selected() > usize::MIN
    }

    /// What the person goes on with: the row under the cursor is meant where
    /// nothing is selected.
    pub(crate) fn settled(mut self) -> Choice {
        if self.selected() == usize::MIN {
            self.turned();
        }
        self
    }

    /// Whether going back stays in this choice: from a size, or from a find.
    pub(crate) fn inside(&self) -> bool {
        self.find.is_some() || self.size.is_some()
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
            IN => self.opened(listed.contains(&self.at)),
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
    /// row is one size already, so none opens.
    fn opened(&mut self, stands: bool) {
        let first = (stands && !self.removing).then_some(usize::MIN);
        self.size = self.size.or(first);
    }

    /// Ticks or unticks the size under the cursor, or a filament: at every
    /// size, or off every one where all are ticked. While adding, the tick of
    /// what is installed stays.
    fn turned(&mut self) {
        let (held, at) = (&self.held[self.at], self.size);
        let full = !self.ticked[self.at].contains(&false);
        let sizes = self.ticked[self.at].iter_mut().zip(held).enumerate();
        for (size, (ticked, held)) in sizes {
            let meant = at.map_or(*ticked == full, |at| at == size);
            *ticked ^= meant && !held;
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
pub(crate) fn stepped(here: usize, many: usize, key: usize) -> usize {
    match key {
        DOWN => (here + ONE).min(many.saturating_sub(ONE)),
        UP => here.saturating_sub(ONE),
        _ => here,
    }
}
