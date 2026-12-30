//! Installing and journaling compose: a placed preset reaches the installer
//! and leaves exactly one journal row naming the install stage.

use bamboozle_preset::ports::{placed, Installer, Journal, STAGE_INSTALL};
use bamboozle_preset::{Preset, Refusal};
use std::cell::RefCell;

const STANDALONE_NAME: &str = "Vendor ABS @BBL P1S";

/// An installer and a journal that remember what reached them.
#[derive(Default)]
struct Stub {
    installed: RefCell<Vec<Preset>>,
    rows: RefCell<Vec<(String, String)>>,
}

impl Installer for Stub {
    fn install(&self, identified: &Preset) -> Result<(), Refusal> {
        self.installed.borrow_mut().push(identified.clone());
        Ok(())
    }
}

impl Journal for Stub {
    fn record(&self, stage: &str, preset: &Preset) {
        let row = (stage.to_string(), preset.name().to_string());
        self.rows.borrow_mut().push(row);
    }
}

fn place(stub: &Stub) {
    let done = placed(stub, stub, &Preset::named(STANDALONE_NAME));
    assert_eq!(done, Ok(()), "the stub installer takes the preset");
}

#[test]
fn ports_install_journal_installs_the_preset() {
    let stub = Stub::default();

    place(&stub);

    let expected = vec![Preset::named(STANDALONE_NAME)];
    assert_eq!(
        *stub.installed.borrow(),
        expected,
        "the installer receives the preset"
    );
}

#[test]
fn ports_install_journal_leaves_one_install_row() {
    let stub = Stub::default();

    place(&stub);

    let expected = vec![(STAGE_INSTALL.to_string(), STANDALONE_NAME.to_string())];
    assert_eq!(
        *stub.rows.borrow(),
        expected,
        "one row names the stage and the preset"
    );
}
