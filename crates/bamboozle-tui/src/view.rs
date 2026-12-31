use bamboozle_run::State;

use crate::asked::Asked;
use crate::call::Call;
use crate::family::Family;
use crate::manner::Manner;
use crate::page::Page;
use crate::work::Work;

/// Everything one frame is drawn from: the run as it stands at this moment.
/// Contract: docs/contracts/screen.md
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct View {
    /// The state the run is in.
    pub state: State,
    /// What the person is asked before the run looks.
    pub asked: Asked,
    /// The hosts the run will contact.
    pub hosts: Vec<String>,
    /// The sentence saying whose files those hosts hold.
    pub whose: String,
    /// The calls made so far, oldest first.
    pub calls: Vec<Call>,
    /// The vendor whose filaments are offered.
    pub vendor: String,
    /// The printer they are offered for.
    pub printer: String,
    /// Whether ticked filaments are to be removed, not added.
    pub removing: bool,
    /// The filaments offered, by family.
    pub families: Vec<Family>,
    /// Where the cursor is: the family, then the row in it.
    pub cursor: (usize, usize),
    /// What the person typed to find a filament, while they are finding.
    pub find: Option<String>,
    /// The names of the presets the plan adds.
    pub adds: Vec<String>,
    /// The names of the presets the plan removes.
    pub removes: Vec<String>,
    /// The folder of Bambu Studio the plan writes in.
    pub folder: String,
    /// Each change of the approved plan and how it stands.
    pub work: Vec<Work>,
    /// The changes that failed, each with its reason.
    pub failed: Vec<(String, String)>,
    /// Where the audit file is.
    pub audit: String,
    /// What the run left alone, as a sentence.
    pub untouched: String,
    /// Whether the person asked for every record.
    pub details: bool,
    /// The page shown in place of the state's own screen, when there is one.
    pub page: Option<Page>,
    /// How the run is shown.
    pub manner: Manner,
}

impl View {
    /// A view of a run that has just entered this state, with nothing yet
    /// gathered.
    pub fn at(state: State) -> View {
        View {
            state,
            ..View::default()
        }
    }
}
