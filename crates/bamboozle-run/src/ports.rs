use crate::port_acquisition::Acquisition;
use crate::port_catalogue::Catalogue;
use crate::port_clock::Clock;
use crate::port_face::Face;
use crate::port_preset_writer::PresetWriter;
use crate::port_recorder::Recorder;
use crate::port_studio_locator::StudioLocator;

/// The strategies one run is composed of, chosen at the composition site.
/// Contract: docs/contracts/run.md
pub struct Ports<'a> {
    /// The name of the strategy chosen for each port, by the port's name.
    pub strategies: &'a [(&'static str, &'static str)],
    pub locator: &'a dyn StudioLocator,
    /// One catalogue per vendor the run offers.
    pub catalogues: &'a [&'a dyn Catalogue],
    pub acquisition: &'a dyn Acquisition,
    pub writer: &'a dyn PresetWriter,
    pub recorder: &'a dyn Recorder,
    pub face: &'a dyn Face,
    pub clock: &'a dyn Clock,
}
