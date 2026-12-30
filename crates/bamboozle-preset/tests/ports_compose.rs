//! The skeleton's promise: a stub of every stage, composed in order, hands
//! one preset from the bundle to the installer unchanged.

use bamboozle_preset::ports::{
    import, BundleReader, Flattener, Identity, Installer, Journal, ProfileLibrary, Stages,
    STAGE_INSTALL,
};
use bamboozle_preset::{Preset, Refusal};
use std::cell::RefCell;

const CARRIED_NAME: &str = "Vendor TPU @BBL A1";
/// Bundle bytes a stub reader never looks at.
const UNREAD_BYTES: &[u8] = &[];
/// The names the stub writes down as each stage is reached.
const READ: &str = "read";
const RESOLVE: &str = "resolve";
const FLATTEN: &str = "flatten";
const IDENTIFY: &str = "identify";
const JOURNAL: &str = "journal";

/// One stub standing in for every stage: each hands its preset on untouched
/// and writes its name down, and the installer remembers what reached it.
#[derive(Default)]
struct Stub {
    reached: RefCell<Vec<&'static str>>,
    installed: RefCell<Vec<Preset>>,
}

impl Stub {
    fn reach(&self, stage: &'static str) {
        self.reached.borrow_mut().push(stage);
    }
}

impl BundleReader for Stub {
    fn read(&self, _bundle: &[u8]) -> Result<Vec<Preset>, Refusal> {
        self.reach(READ);
        Ok(vec![Preset::named(CARRIED_NAME)])
    }
}

impl ProfileLibrary for Stub {
    fn chain(&self, _preset: &Preset) -> Result<Vec<Preset>, Refusal> {
        self.reach(RESOLVE);
        Ok(Vec::new())
    }
}

impl Flattener for Stub {
    fn flatten(&self, preset: &Preset, _chain: &[Preset]) -> Preset {
        self.reach(FLATTEN);
        preset.clone()
    }
}

impl Identity for Stub {
    fn identify(&self, flat: &Preset) -> Vec<Preset> {
        self.reach(IDENTIFY);
        vec![flat.clone()]
    }
}

impl Installer for Stub {
    fn install(&self, identified: &Preset) -> Result<(), Refusal> {
        self.reach(STAGE_INSTALL);
        self.installed.borrow_mut().push(identified.clone());
        Ok(())
    }
}

impl Journal for Stub {
    fn record(&self, _stage: &str, _preset: &Preset) {
        self.reach(JOURNAL);
    }
}

fn imported(stub: &Stub) -> Vec<Preset> {
    let stages: Stages<'_> = (stub, stub, stub, stub, stub, stub);
    import(&stages, UNREAD_BYTES).unwrap_or_default()
}

#[test]
fn ports_compose_carries_preset() {
    let stub = Stub::default();

    let answered = imported(&stub);

    let carried = vec![Preset::named(CARRIED_NAME)];
    assert_eq!(
        answered, carried,
        "the composition answers with the preset it carried"
    );
    assert_eq!(
        *stub.installed.borrow(),
        carried,
        "the installer receives that preset"
    );
}

#[test]
fn ports_compose_walks_the_stages_in_order() {
    let stub = Stub::default();

    imported(&stub);

    let order = vec![READ, RESOLVE, FLATTEN, IDENTIFY, STAGE_INSTALL, JOURNAL];
    assert_eq!(
        *stub.reached.borrow(),
        order,
        "each stage is reached once, in pipeline order"
    );
}
