//! A vendor's package the person downloaded: found in a folder by the
//! name the vendor publishes it under, the newest when a browser kept
//! several copies. Nothing here reaches the network. Linear in the
//! entries of the folder and in the bytes of the file taken.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use bamboozle_run::{Acquisition, Answer, Catalogue, Package, Refusal};

use crate::opened::repacked;
use crate::whose::said;

/// What parts a file's name from its kind.
const KIND_BEGINS: char = '.';
const EMPTY: u64 = 0;
const NOT_THERE: &str = "holds no file named";
const DOWNLOAD_AT: &str = "download it from";

/// The finding of a package the person brought.
/// Contract: docs/contracts/acquisition.md
pub struct Bring {
    folder: PathBuf,
}

impl Bring {
    /// A bring that looks in this folder.
    pub fn looking_in(folder: PathBuf) -> Self {
        Self { folder }
    }

    /// The package of this name with where it lies: the file, or the folder a
    /// browser unpacked it into.
    fn found(&self, wanted: &str) -> Option<(Vec<u8>, PathBuf)> {
        let file = newest(&self.folder, wanted);
        let read = file.and_then(|path| Some((fs::read(&path).ok()?, path)));
        read.or_else(|| repacked(&self.folder, wanted))
    }
}

/// Whether a file's name is the published one, or a copy of it a browser
/// numbered: the same opening and the same kind.
fn published(name: &str, wanted: &str) -> bool {
    let whole = (wanted, Default::default());
    let (opens, kind) = wanted.rsplit_once(KIND_BEGINS).unwrap_or(whole);
    name.starts_with(opens) && name.ends_with(kind)
}

/// The file of a folder changed last among those with the published name. An
/// empty one is passed over: a browser lays it while the file still arrives.
fn newest(folder: &Path, wanted: &str) -> Option<PathBuf> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let named = entries.filter(|entry| published(&entry.file_name().to_string_lossy(), wanted));
    let dated = named.filter_map(|entry| {
        let about = entry.metadata().ok().filter(|about| about.len() > EMPTY)?;
        Some((about.modified().ok()?, entry.path()))
    });
    let last = dated.max_by_key(|(changed, _)| *changed);
    last.map(|(_, path)| path)
}

impl Acquisition for Bring {
    fn package(&self, vendor: &dyn Catalogue) -> Answer<Package> {
        let (wanted, page) = (vendor.package_name(), vendor.page());
        let missing = || {
            let looked = self.folder.display();
            let reason = format!("{looked} {NOT_THERE} {wanted}; {DOWNLOAD_AT} {page}");
            let way_on = None;
            Refusal { reason, way_on }
        };
        let (bytes, path) = self.found(wanted).ok_or_else(missing)?;
        let moved = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        let source = path.display().to_string();
        Ok((Package { bytes, source }, moved))
    }
    fn contacts(&self, _: &dyn Catalogue) -> Vec<String> {
        Vec::new()
    }
    fn folder(&self, _: &dyn Catalogue) -> Option<PathBuf> {
        Some(self.folder.clone())
    }
    fn retrieved(&self, vendor: &dyn Catalogue) -> Option<SystemTime> {
        let (_, found) = self.found(vendor.package_name())?;
        fs::metadata(found).and_then(|about| about.modified()).ok()
    }
    fn whose(&self, vendor: &dyn Catalogue) -> String {
        said(vendor)
    }
}
