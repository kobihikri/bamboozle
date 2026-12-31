use std::path::PathBuf;

use crate::fate::Fate;
use crate::look::Shelf;
use crate::offer::Offer;
use crate::plan::Plan;
use crate::ports::Ports;
use crate::refusal::Refusal;
use crate::state::State;
use crate::studio::Studio;
use crate::tick::Tick;

/// One run in progress: its ports and what it has gathered so far.
pub(crate) struct Walk<'a> {
    pub ports: &'a Ports<'a>,
    /// Every state entered, in order.
    pub visited: Vec<State>,
    /// What failed, by name, with its reason.
    pub failed: Vec<(String, Refusal)>,
    /// The places of the vendors the person chose, among the catalogues.
    pub asked: Vec<usize>,
    /// The Studio found, with the folder of the user's own filament presets.
    pub studio: Studio,
    /// Each vendor whose package was had, with it, in the catalogues' order.
    pub shelves: Vec<Shelf<'a>>,
    /// What the vendors offer for the printers found.
    pub offers: Vec<Offer>,
    /// The place of each offer's vendor among the shelves.
    pub owners: Vec<usize>,
    /// The presets this tool installed before the run.
    pub installed: Vec<String>,
    /// What the person ticked.
    pub ticks: Vec<Tick>,
    /// What the ticks ask for, as the person last reviewed it.
    pub plan: Plan,
    /// The installed presets the person named to be removed.
    pub gone: Vec<String>,
    /// The tick behind each addition of the plan, which opens with them.
    pub adds: Vec<Tick>,
    /// What became of each change of the plan so far.
    pub fates: Vec<Fate>,
    /// The names of the changes found as written.
    pub held: Vec<String>,
}

impl<'a> Walk<'a> {
    /// A run that has not yet left its first state.
    pub fn starting(ports: &'a Ports<'a>) -> Walk<'a> {
        let (data, filaments) = (PathBuf::new(), PathBuf::new());
        let nowhere = Studio { data, filaments };
        Walk {
            ports,
            visited: vec![State::Starting],
            failed: Vec::new(),
            asked: Vec::new(),
            studio: nowhere,
            shelves: Vec::new(),
            offers: Vec::new(),
            owners: Vec::new(),
            installed: Vec::new(),
            ticks: Vec::new(),
            plan: Plan::default(),
            gone: Vec::new(),
            adds: Vec::new(),
            fates: Vec::new(),
            held: Vec::new(),
        }
    }
}
