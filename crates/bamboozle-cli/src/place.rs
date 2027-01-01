use bamboozle_run::Mark;

use crate::errand::Errand;

/// One place of the system: what its row says, and what it holds.
#[derive(Clone, Debug, Default)]
pub(crate) struct Place {
    pub(crate) name: String,
    /// A word at its row's right edge.
    pub(crate) note: String,
    /// The mark of a place that can be ticked.
    pub(crate) mark: Option<Mark>,
    /// What its details say below its name.
    pub(crate) told: Vec<(String, String)>,
    /// The places a level down.
    pub(crate) holds: Vec<Place>,
    /// What stands there when it holds none; a place with neither, and with
    /// no errand, does not open.
    pub(crate) empty: String,
    /// What is gone about when it is opened, when that ends the walk.
    pub(crate) errand: Option<Errand>,
}

impl Place {
    /// A place of this name with one sentence about it.
    pub(crate) fn named(name: &str, means: &str) -> Place {
        Place {
            name: name.to_string(),
            told: vec![(String::new(), means.to_string())],
            ..Place::default()
        }
    }

    /// The same place, holding these.
    pub(crate) fn holding(self, holds: Vec<Place>) -> Place {
        Place { holds, ..self }
    }

    /// Whether Enter on its row goes a level down.
    pub(crate) fn opens(&self) -> bool {
        !self.holds.is_empty() || !self.empty.is_empty()
    }
}
