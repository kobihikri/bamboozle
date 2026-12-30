//! What the ticks in the catalogue ask for: a ticked filament not yet
//! installed is installed, an unticked one the tool installed is removed,
//! and everything already as ticked is left alone.

use bamboozle_preset::Changes;

const KEPT: &str = "Maker PLA @Bambu Lab H2C 0.4 nozzle";
const DROPPED: &str = "Maker PETG @Bambu Lab H2C 0.4 nozzle";
const WANTED: &str = "Maker ABS @Bambu Lab P1P 0.4 nozzle";

fn names(listed: &[&str]) -> Vec<String> {
    listed.iter().map(|name| name.to_string()).collect()
}

#[test]
fn catalogue_changes_install_the_ticked_and_remove_the_unticked() {
    let asked = Changes::between(&names(&[KEPT, DROPPED]), &names(&[WANTED, KEPT]));

    assert_eq!(asked.install, [WANTED], "ticked and not yet installed");
    assert_eq!(
        asked.remove,
        [DROPPED],
        "installed by the tool and no longer ticked"
    );
}

#[test]
fn catalogue_changes_are_none_when_ticks_match_installs() {
    let asked = Changes::between(&names(&[KEPT, DROPPED]), &names(&[DROPPED, KEPT]));

    assert!(
        asked.install.is_empty() && asked.remove.is_empty(),
        "nothing to do: {:?} {:?}",
        asked.install,
        asked.remove
    );
}
