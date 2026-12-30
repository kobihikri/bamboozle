//! What the ticks in the catalogue ask for, as the difference between the
//! filaments the tool has installed and the filaments now ticked.
//!
//! Each list is looked up in the other: quadratic in the filaments named,
//! which are the few a user ticks.

/// The filaments to install and the filaments to remove, each in the order
/// its own list names them.
pub struct Changes {
    pub install: Vec<String>,
    pub remove: Vec<String>,
}

impl Changes {
    /// The changes that make what is installed match what is ticked: a
    /// ticked filament not installed is installed, an installed one not
    /// ticked is removed, and one in both is left alone.
    pub fn between(installed: &[String], ticked: &[String]) -> Self {
        Self {
            install: lacking(ticked, installed),
            remove: lacking(installed, ticked),
        }
    }
}

/// The names of one list that another does not hold.
fn lacking(names: &[String], other: &[String]) -> Vec<String> {
    let absent = names.iter().filter(|name| !other.contains(name));
    absent.cloned().collect()
}
