//! A vendor's published files as the program carries them: a zip archive laid
//! out as the vendor's site, read from memory. It stands behind the site and
//! answers what the site does not. The archive is unpacked once, when it is
//! first asked; each file after that is one pass over its entries.

use std::cell::OnceCell;

use bamboozle_preset::{unpacked, CatalogueSource, Refusal, INDEX_FILE};

/// What a file the archive does not hold is refused as.
const NOT_CARRIED: &str = "is not among the files carried with the program";

/// The catalogue the program carries.
/// Contract: docs/contracts/vendor-source.md
pub struct CarriedCatalogue {
    archive: &'static [u8],
    /// Its files once unpacked, each with its path.
    held: OnceCell<Vec<(String, Vec<u8>)>>,
    before: Option<Box<dyn CatalogueSource>>,
    /// Whether the archive is itself what is asked for, and not a file of it.
    whole: bool,
}

impl CarriedCatalogue {
    /// The catalogue this archive holds; nothing is unpacked yet.
    pub fn of(archive: &'static [u8]) -> Self {
        let (held, before, whole) = (OnceCell::new(), None, false);
        Self {
            archive,
            held,
            before,
            whole,
        }
    }

    /// The catalogue of a vendor whose package is this very archive.
    pub fn whole(archive: &'static [u8]) -> Self {
        let whole = true;
        Self {
            whole,
            ..Self::of(archive)
        }
    }

    /// The same catalogue, answering only what this source refuses.
    pub fn behind(self, source: Box<dyn CatalogueSource>) -> Self {
        let before = Some(source);
        Self { before, ..self }
    }

    /// A file of the archive, or this refusal when it holds none.
    fn carried(&self, path: &str, refused: Refusal) -> Result<Vec<u8>, Refusal> {
        let unpacked = || unpacked(self.archive).unwrap_or_default();
        let held = self.held.get_or_init(unpacked);
        let found = held.iter().find(|(name, _)| name == path);
        found.map(|(_, bytes)| bytes.clone()).ok_or(refused)
    }
}

impl CatalogueSource for CarriedCatalogue {
    fn index(&self) -> Result<Vec<u8>, Refusal> {
        let absent = || Err(Refusal::of(INDEX_FILE, NOT_CARRIED));
        let asked = self
            .before
            .as_ref()
            .map_or_else(absent, |site| site.index());
        asked.or_else(|refused| {
            let archive = self.whole.then(|| self.archive.to_vec());
            archive.map_or_else(|| self.carried(INDEX_FILE, refused), Ok)
        })
    }

    fn preset(&self, path: &str) -> Result<Vec<u8>, Refusal> {
        let absent = || Err(Refusal::of(path, NOT_CARRIED));
        let asked = self.before.as_ref();
        let asked = asked.map_or_else(absent, |site| site.preset(path));
        asked.or_else(|refused| self.carried(path, refused))
    }
}
