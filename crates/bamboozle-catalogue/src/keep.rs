//! A vendor's package kept on this machine once another strategy had it, so
//! that it is had again when that strategy refuses. The date of the file is
//! when the package was retrieved. Linear in the bytes of the package.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use bamboozle_run::{Acquisition, Answer, Catalogue, Package};

/// What a file is called until it is whole.
const UNFINISHED: &str = "unfinished";

/// The keeping of what another strategy had.
/// Contract: docs/contracts/acquisition.md
pub struct Keep {
    had: Box<dyn Acquisition>,
    store: PathBuf,
}

impl Keep {
    /// The keeping, in this folder, of what this strategy has.
    pub fn of(had: Box<dyn Acquisition>, store: PathBuf) -> Self {
        Self { had, store }
    }

    /// Where a vendor's package is kept.
    fn place(&self, vendor: &dyn Catalogue) -> PathBuf {
        let own = self.store.join(vendor.vendor());
        own.join(vendor.package_name())
    }
}

/// Keeps these bytes here, dated when they were retrieved: written beside
/// first, so that a package half written is never found.
fn kept(place: &Path, bytes: &[u8], when: SystemTime) -> io::Result<()> {
    let beside = place.with_extension(UNFINISHED);
    fs::create_dir_all(place.parent().unwrap_or(place))?;
    fs::write(&beside, bytes)?;
    let dated = File::options().write(true).open(&beside);
    dated.and_then(|file| file.set_modified(when))?;
    fs::rename(beside, place)
}

/// These bytes as a package had from there, with how many they are.
pub(crate) fn answered(bytes: Vec<u8>, source: String) -> (Package, u64) {
    let moved = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    (Package { bytes, source }, moved)
}

impl Acquisition for Keep {
    fn package(&self, vendor: &dyn Catalogue) -> Answer<Package> {
        let place = self.place(vendor);
        match self.had.package(vendor) {
            Ok((package, moved)) => {
                let when = self.had.retrieved(vendor);
                let when = when.unwrap_or_else(SystemTime::now);
                let _kept = kept(&place, &package.bytes, when);
                Ok((package, moved))
            }
            Err(refused) => {
                let read = fs::read(&place).map_err(|_| refused);
                read.map(|bytes| answered(bytes, place.display().to_string()))
            }
        }
    }
    fn contacts(&self, vendor: &dyn Catalogue) -> Vec<String> {
        self.had.contacts(vendor)
    }
    fn folder(&self, vendor: &dyn Catalogue) -> Option<PathBuf> {
        self.had.folder(vendor)
    }
    fn retrieved(&self, vendor: &dyn Catalogue) -> Option<SystemTime> {
        let about = || fs::metadata(self.place(vendor));
        let kept = || about().and_then(|about| about.modified()).ok();
        self.had.retrieved(vendor).or_else(kept)
    }
    fn whose(&self, vendor: &dyn Catalogue) -> String {
        self.had.whose(vendor)
    }
}
