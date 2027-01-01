//! Every nozzle size of the person's printer, from both vendors: CMD-23.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::laid::sized;
use super::vendors::second;
use super::{files, flag, named, program, said, scratch, vendor, Held};
use super::{ADD, CATALOGUE_DIR, DOWNLOADS, PLAIN, SIZE, STUDIO_DIR, WRITTEN, YES};

/// The generic preset Studio ships for the size both vendors publish.
const GENERIC: &str = "system/BBL/filament/Generic PLA @BBL H2C 0.4 nozzle.json";
/// The sizes the printer is set up with, and those no vendor here publishes.
const SET_UP: &str = "0.2;0.4;0.6";
const OTHERS: [&str; 2] = [" 0.2 nozzle", " 0.6 nozzle"];
/// The place of the flag that asks for a size.
const NOZZLE: usize = 6;
const BETWEEN: char = ':';

/// What only the generic presets of the other sizes say, so that a preset
/// made from one of them can be told from any other.
const OPENS: &str = "{";
const MARKED: &str = r#"{"sizes_suite":"of its own size","#;

/// Ships the generic preset for the other sizes too, each marked.
fn ship(studio: &Path) -> io::Result<()> {
    let shipped = fs::read_to_string(studio.join(GENERIC))?;
    let marked = shipped.replacen(OPENS, MARKED, usize::from(true));
    let ship = |size: &str| {
        let path = studio.join(GENERIC.replace(SIZE, size));
        fs::write(path, marked.replace(SIZE, size))
    };
    OTHERS.into_iter().try_for_each(ship)
}

/// A Studio folder whose printer has three sizes, each with its generic
/// preset, and the folder both vendors' files are in.
fn laid(case: &str) -> io::Result<(PathBuf, PathBuf)> {
    let around = scratch(case)?;
    let studio = sized(&around, SET_UP)?;
    ship(&studio)?;
    vendor(&around, &[]).map(|vendor| (studio, vendor))
}

/// Asks for both vendors' filaments and answers the files that stand
/// afterwards, with what the program said.
fn written(case: &str, more: &[&str]) -> io::Result<(Vec<Held>, String)> {
    let (studio, vendor) = laid(case)?;
    let (first, _) = named();
    let mut command = program();
    command.args([PLAIN, YES].map(flag));
    command.arg(flag(STUDIO_DIR)).arg(&studio);
    command.arg(flag(CATALOGUE_DIR)).arg(&vendor);
    command.arg(flag(DOWNLOADS)).arg(&vendor);
    command.args([flag(ADD), first, flag(ADD), second()]);
    let ended = command.args(more).output()?;
    Ok((files(&studio), said(&ended)))
}

/// Whether both vendors' presets for one size stand among these, made from
/// the generic preset of that size.
fn both(written: &[Held], size: &str) -> bool {
    let (material, _) = named();
    let first = WRITTEN.replace(SIZE, size);
    let other = first.replace(material, second());
    let own = MARKED.trim_start_matches(OPENS).split(BETWEEN).next();
    let marked = |body: &[u8]| String::from_utf8_lossy(body).contains(own.unwrap_or_default());
    let stands = |wanted: &String| {
        let mut made = written.iter().filter(|(name, _)| name == wanted);
        made.any(|(_, body)| marked(body) != (size == SIZE))
    };
    [first, other].iter().all(stands)
}

// contract: CMD-23
#[test]
fn each_nozzle_size_is_offered_and_installed() -> io::Result<()> {
    for size in OTHERS {
        let asked = size.split_whitespace().next().unwrap_or_default();
        let (written, said) = written("each-nozzle-size-is-offered", &[flag(NOZZLE), asked])?;

        assert!(both(&written, size), "both at {size}: {said}");
    }
    Ok(())
}

// contract: CMD-23
#[test]
fn each_nozzle_size_left_open_is_one_the_vendor_published() -> io::Result<()> {
    let (written, said) = written("each-nozzle-size-left-open", &[])?;

    assert!(both(&written, SIZE), "both as published: {said}");
    Ok(())
}
