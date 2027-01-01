//! The Studio folder and the vendor folder each case is run against.

use std::fs;
use std::io;
use std::iter;
use std::path::{Path, PathBuf};

use super::{kept, named, BETWEEN_WORDS, INDEX, SIZE, STORED_AS, STUDIO_PROFILES, VENDOR_PRESET};

/// A package shaped like the second vendor's, written beside its strategy.
pub(super) const PACKAGE: &str = "../bamboozle-catalogue/tests/fixtures/esun/Bambu_Lab.zip";

/// A stored preset the writer refuses: its parent is none Studio ships.
const ORPHAN: &str =
    r#"{"name":"An Orphan","from":"User","inherits":"A Parent Studio Never Shipped"}"#;

/// Copies a folder and everything under it.
fn copied(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    let mut entries = fs::read_dir(from)?.flatten().map(|entry| entry.path());
    let placed = |source: PathBuf| {
        let target = to.join(source.file_name().unwrap_or_default());
        match source.is_dir() {
            true => copied(&source, &target),
            false => fs::copy(&source, &target).map(drop),
        }
    };
    entries.try_for_each(placed)
}

/// A Studio folder with the one machine set up at one size.
pub fn studio(around: &Path) -> io::Result<PathBuf> {
    let size = SIZE.split_whitespace().next().unwrap_or_default();
    sized(around, size)
}

/// A Studio folder with the one machine set up at these sizes.
pub(super) fn sized(around: &Path, sizes: &str) -> io::Result<PathBuf> {
    let (studio, (_, machine)) = (around.join("studio-folder"), named());
    let library = STUDIO_PROFILES
        .rsplit(BETWEEN_WORDS)
        .next()
        .unwrap_or_default();
    copied(&kept(STUDIO_PROFILES), &studio.join(library))?;
    let machines = format!(r#"{{"models":[{{"model":"{machine}","nozzle_diameter":"{sizes}"}}]}}"#);
    fs::write(studio.join("BambuStudio.conf"), machines)?;
    Ok(studio)
}

/// One offer of the vendor's list: a material for the machine, and where
/// its preset is stored.
fn offer(material: &str, path: &str) -> String {
    let (_, machine) = named();
    let printers = format!(r#"[{{"fullName":"{machine}{SIZE}"}}]"#);
    format!(
        r#"{{"material":"{material}","slicer":"BambuStudio","path":"{path}","compatiblePrinters":{printers}}}"#
    )
}

/// A vendor folder offering the one filament for that machine, and beside
/// it each material named here, stored as a preset the writer refuses.
pub fn vendor(around: &Path, unreadable: &[&str]) -> io::Result<PathBuf> {
    let vendor = around.join("vendor-folder");
    let stored = vendor.join(STORED_AS);
    let kind = stored.extension().unwrap_or_default().to_os_string();
    fs::create_dir_all(stored.parent().unwrap_or(&vendor))?;
    let brought = vendor.join(Path::new(PACKAGE).file_name().unwrap_or_default());
    fs::copy(kept(VENDOR_PRESET), stored).and_then(|_| fs::copy(PACKAGE, brought))?;
    let listed = listed(&vendor, unreadable)?;
    let index = vendor.join(INDEX).with_extension(kind);
    fs::write(index, listed).map(|()| vendor)
}

/// The vendor's list: the one filament, then each refused material,
/// whose file is placed on the way.
fn listed(vendor: &Path, unreadable: &[&str]) -> io::Result<String> {
    let (material, _) = named();
    let broken = |material: &&str| {
        let placed = fs::write(vendor.join(material), ORPHAN);
        placed.map(|()| offer(material, material))
    };
    let good = iter::once(Ok(offer(material, STORED_AS)));
    let offers: io::Result<Vec<String>> = good.chain(unreadable.iter().map(broken)).collect();
    offers.map(|offers| {
        format!(
            r#"{{"updatedAt":"today","presets":[{all}]}}"#,
            all = offers.join(",")
        )
    })
}
