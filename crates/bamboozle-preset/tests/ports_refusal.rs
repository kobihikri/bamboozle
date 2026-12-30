//! A refusal anywhere ends the import: a preset whose parent is missing
//! stops every preset of its bundle from being installed, and an installer's
//! refusal is the import's answer.

use bamboozle_preset::ports::{
    import, BundleReader, Flattener, Identity, Installer, Journal, ProfileLibrary, Stages,
};
use bamboozle_preset::{Preset, Refusal};
use std::cell::RefCell;

const RESOLVING: &str = "Vendor PA6 @BBL X1E";
const ORPHANED: &str = "Vendor PC @BBL X1E";
const NO_PARENT: &str = "names a parent nobody holds";
const DISK_FULL: &str = "the disk is full";
/// Bundle bytes a stub reader never looks at.
const UNREAD: &[u8] = &[];

/// Every stage at once: a reader of two presets, a library that may refuse
/// one of them, and an installer that may refuse everything.
struct Stub {
    orphan: Option<&'static str>,
    disk_full: bool,
    installed: RefCell<Vec<String>>,
}

impl Stub {
    fn refusing(orphan: Option<&'static str>, disk_full: bool) -> Self {
        let installed = RefCell::default();
        Self {
            orphan,
            disk_full,
            installed,
        }
    }

    fn landed(&self) -> usize {
        self.installed.borrow().len()
    }

    fn imported(&self) -> Result<Vec<Preset>, Refusal> {
        let stages: Stages<'_> = (self, self, self, self, self, self);
        import(&stages, UNREAD)
    }
}

impl BundleReader for Stub {
    fn read(&self, _bundle: &[u8]) -> Result<Vec<Preset>, Refusal> {
        Ok(vec![Preset::named(RESOLVING), Preset::named(ORPHANED)])
    }
}

impl ProfileLibrary for Stub {
    fn chain(&self, preset: &Preset) -> Result<Vec<Preset>, Refusal> {
        let refused = self.orphan.filter(|orphan| *orphan == preset.name());
        refused.map_or(Ok(Vec::new()), |orphan| Err(Refusal::of(orphan, NO_PARENT)))
    }
}

impl Flattener for Stub {
    fn flatten(&self, preset: &Preset, _chain: &[Preset]) -> Preset {
        preset.clone()
    }
}

impl Identity for Stub {
    fn identify(&self, flat: &Preset) -> Vec<Preset> {
        vec![flat.clone()]
    }
}

impl Installer for Stub {
    fn install(&self, identified: &Preset) -> Result<(), Refusal> {
        let name = identified.name();
        let refused = self.disk_full.then(|| Refusal::of(name, DISK_FULL));
        refused.map_or(Ok(()), Err)?;
        self.installed.borrow_mut().push(name.to_string());
        Ok(())
    }
}

impl Journal for Stub {
    fn record(&self, _stage: &str, _preset: &Preset) {}
}

#[test]
fn ports_refusal_of_a_parent_installs_nothing() {
    let orphaned = Stub::refusing(Some(ORPHANED), false);
    let whole = Stub::refusing(None, false);

    let refused = orphaned.imported();
    let done = whole.imported().map(|presets| presets.len());

    let missing = Err(Refusal::of(ORPHANED, NO_PARENT));
    assert_eq!(refused, missing, "the missing parent is the answer");
    assert_eq!(orphaned.landed(), usize::MIN, "nothing of it lands");
    assert_eq!(done, Ok(whole.landed()), "both land when both resolve");
}

#[test]
fn ports_refusal_of_an_install_is_answered() {
    let full = Stub::refusing(None, true);

    let refused = full.imported();

    let unplaced = Err(Refusal::of(RESOLVING, DISK_FULL));
    assert_eq!(refused, unplaced, "the installer's refusal is the answer");
}
