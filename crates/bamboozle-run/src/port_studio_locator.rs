use crate::answer::Answer;
use crate::printer::Printer;
use crate::studio::Studio;

/// Finds the installed Bambu Studio and reads what the user set up in it.
/// Contract: docs/contracts/studio-locator.md
pub trait StudioLocator {
    /// Studio's data folder and the user's filament folder.
    fn find(&self) -> Answer<Studio>;
    /// The printers the user has set up; none is an answer, not a refusal.
    fn printers(&self, studio: &Studio) -> Answer<Vec<Printer>>;
    /// Whether Studio runs at this moment.
    fn is_running(&self) -> Answer<bool>;
}
