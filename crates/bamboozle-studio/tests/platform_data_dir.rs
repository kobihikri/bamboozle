//! Studio's data directory is found from the system the command runs on and
//! the variables that system sets; a system nobody placed, or one whose
//! variable is unset, has no directory to offer.

use bamboozle_studio::{
    studio_data_dir, APPDATA_VARIABLE, DATA_FOLDER, HOME_VARIABLE, LINUX, MACOS, WINDOWS,
    XDG_CONFIG_VARIABLE,
};
use std::path::{Path, PathBuf};

const HOME: &str = "/Users/someone";
const ROAMING: &str = "C:/Users/someone/AppData/Roaming";
const XDG: &str = "/srv/config";
const MACOS_PARENT: &str = "/Users/someone/Library/Application Support";
const LINUX_PARENT: &str = "/Users/someone/.config";
const UNSET: &str = "";
/// What a machine with a home and a roaming folder sets.
const USUAL: &[(&str, &str)] = &[(HOME_VARIABLE, HOME), (APPDATA_VARIABLE, ROAMING)];

/// The data directory on a system whose environment holds these variables.
fn placed(system: &str, set: &[(&str, &str)]) -> Option<PathBuf> {
    let variable = |name: &str| {
        let held = set.iter().find(|(named, _)| *named == name);
        held.map(|(_, value)| (*value).to_string())
    };
    studio_data_dir(system, &variable)
}

fn studio_under(parent: &str) -> Option<PathBuf> {
    Some(Path::new(parent).join(DATA_FOLDER))
}

// contract: LOC-8
#[test]
fn platform_data_dir_follows_each_system() {
    let configured = [(HOME_VARIABLE, HOME), (XDG_CONFIG_VARIABLE, XDG)];

    assert_eq!(placed(MACOS, USUAL), studio_under(MACOS_PARENT), "macOS");
    assert_eq!(placed(WINDOWS, USUAL), studio_under(ROAMING), "Windows");
    assert_eq!(placed(LINUX, USUAL), studio_under(LINUX_PARENT), "Linux");
    assert_eq!(
        placed(LINUX, &configured),
        studio_under(XDG),
        "Linux, configured"
    );
}

// contract: LOC-9
#[test]
fn platform_data_dir_refuses_what_it_cannot_place() {
    let emptied = [(HOME_VARIABLE, HOME), (XDG_CONFIG_VARIABLE, UNSET)];

    assert_eq!(placed("plan9", USUAL), None, "a system nobody placed");
    assert_eq!(placed(MACOS, &[]), None, "no home, no directory");
    assert_eq!(
        placed(LINUX, &emptied),
        studio_under(LINUX_PARENT),
        "an empty variable is unset"
    );
}
