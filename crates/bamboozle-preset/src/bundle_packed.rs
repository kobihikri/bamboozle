//! Files put together into a zip archive in memory, as a vendor packs them.
//! One pass over the files; the archive is the same for the same files.

use std::io::{Cursor, Result as Laid, Write};

use zip::write::SimpleFileOptions;
use zip::ZipWriter;

use crate::bundle::stopped;
use crate::Refusal;

/// A zip archive of these files, each by its name and in this order, which
/// `unpacked` answers again as they are.
/// Contract: docs/contracts/archive.md
pub fn packed(files: &[(String, Vec<u8>)]) -> Result<Vec<u8>, Refusal> {
    let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
    let laid: Laid<()> = files.iter().try_for_each(|(name, bytes)| {
        archive.start_file(name, SimpleFileOptions::default())?;
        archive.write_all(bytes)
    });
    laid.map_err(stopped)?;
    archive.finish().map(Cursor::into_inner).map_err(stopped)
}
