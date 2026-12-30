//! What a person has chosen so far on the guided screen.

use crate::face_guided::{BACK, DOWN, ERASE, FIND, GO_AHEAD, TICK, UP};

const ONE: usize = 1;

/// The ticks, the filament the cursor is on, what is looked for when
/// anything is, and whether it is still being typed.
pub(crate) struct Choice {
    pub(crate) ticked: Vec<bool>,
    pub(crate) at: usize,
    pub(crate) find: Option<String>,
    typing: bool,
}

impl Choice {
    /// A choice that starts from these ticks, on the first filament.
    pub(crate) fn over(ticked: Vec<bool>) -> Choice {
        Choice {
            ticked,
            at: usize::MIN,
            find: None,
            typing: false,
        }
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

    /// Acts on a key while nothing is typed: starts a find, drops one, or
    /// ticks and moves among the filaments shown.
    pub(crate) fn acted(&mut self, key: usize, shown: &[usize]) {
        if key == FIND {
            self.find = Some(String::new());
        } else if key == BACK {
            self.find = None;
        }
        self.typing = key == FIND;
        self.moved(key, shown);
    }

    /// Ticks or unticks the filament under the cursor, or moves the cursor
    /// to the next or the last one shown.
    fn moved(&mut self, key: usize, shown: &[usize]) {
        let Some(here) = shown.iter().position(|place| *place == self.at) else {
            return;
        };
        let last = shown.len().saturating_sub(ONE);
        let steps = [
            (DOWN, (here + ONE).min(last)),
            (UP, here.saturating_sub(ONE)),
        ];
        let step = steps.iter().find(|step| step.0 == key);
        self.at = shown[step.map_or(here, |step| step.1)];
        if key == TICK {
            self.ticked[self.at] = !self.ticked[self.at];
        }
    }
}
