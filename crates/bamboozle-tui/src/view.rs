use bamboozle_run::State;

use crate::call::Call;
use crate::family::Family;
use crate::manner::Manner;

/// Everything one frame is drawn from: the run as it stands at this moment.
/// Contract: docs/contracts/screen.md
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    /// The state the run is in.
    pub state: State,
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
    /// How many changes the approved plan holds.
    pub planned: usize,
    /// The changes that failed, each with its reason.
    pub failed: Vec<(String, String)>,
    /// Where the audit file is.
    pub audit: String,
    /// What the run left alone, as a sentence.
    pub untouched: String,
    /// Whether the person asked for every record.
    pub details: bool,
    /// How the run is shown.
    pub manner: Manner,
}

impl View {
    /// A view of a run that has just entered this state, with nothing yet
    /// gathered.
    pub fn at(state: State) -> View {
        View {
            state,
            hosts: Vec::new(),
            whose: String::new(),
            calls: Vec::new(),
            vendor: String::new(),
            printer: String::new(),
            families: Vec::new(),
            cursor: Default::default(),
            find: None,
            adds: Vec::new(),
            removes: Vec::new(),
            folder: String::new(),
            planned: Default::default(),
            failed: Vec::new(),
            audit: String::new(),
            untouched: String::new(),
            details: false,
            manner: Manner::default(),
        }
    }
}
