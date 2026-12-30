//! Where Studio keeps its data on each system it runs on, found from the
//! variables that system sets. One lookup in a table of three: constant time.

use std::path::PathBuf;

/// The systems Studio runs on, as Rust names them.
/// Contract: docs/contracts/studio-locator.md
pub const MACOS: &str = "macos";
/// Contract: docs/contracts/studio-locator.md
pub const WINDOWS: &str = "windows";
/// Contract: docs/contracts/studio-locator.md
pub const LINUX: &str = "linux";
/// The variables each system places a user's data by.
/// Contract: docs/contracts/studio-locator.md
pub const HOME_VARIABLE: &str = "HOME";
/// Contract: docs/contracts/studio-locator.md
pub const APPDATA_VARIABLE: &str = "APPDATA";
/// Contract: docs/contracts/studio-locator.md
pub const XDG_CONFIG_VARIABLE: &str = "XDG_CONFIG_HOME";
/// The folder Studio's data stands in.
/// Contract: docs/contracts/studio-locator.md
pub const DATA_FOLDER: &str = "BambuStudio";
/// Where applications keep data under a home folder on macOS and on Linux.
const MACOS_UNDER_HOME: &[&str] = &["Library", "Application Support"];
const LINUX_UNDER_HOME: &str = ".config";

/// The rule that finds, through a system's variables, the folder Studio's
/// data folder stands in.
type Place = fn(&dyn Fn(&str) -> Option<String>) -> Option<PathBuf>;

/// Each system beside its rule.
const PLACES: &[(&str, Place)] = &[(MACOS, on_macos), (WINDOWS, on_windows), (LINUX, on_linux)];

/// Studio's data directory on a system, read through its variables, or
/// nothing on a system nobody placed or one whose variable is unset.
/// Contract: docs/contracts/studio-locator.md
pub fn studio_data_dir(system: &str, variable: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let (_, place) = PLACES.iter().find(|(named, _)| *named == system)?;
    place(variable).map(|parent| parent.join(DATA_FOLDER))
}

/// The folder a variable names; a variable set to nothing is unset.
fn stated(variable: &dyn Fn(&str) -> Option<String>, name: &str) -> Option<PathBuf> {
    let value = variable(name).filter(|value| !value.is_empty());
    value.map(PathBuf::from)
}

fn on_macos(variable: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let home = stated(variable, HOME_VARIABLE)?;
    let parts = MACOS_UNDER_HOME.iter();
    Some(parts.fold(home, |dir, part| dir.join(part)))
}

fn on_windows(variable: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    stated(variable, APPDATA_VARIABLE)
}

fn on_linux(variable: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let home = stated(variable, HOME_VARIABLE);
    let under_home = home.map(|home| home.join(LINUX_UNDER_HOME));
    stated(variable, XDG_CONFIG_VARIABLE).or(under_home)
}
