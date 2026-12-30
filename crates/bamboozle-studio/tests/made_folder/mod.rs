//! The Studio folder a writer case works in: made fresh here over the
//! fixture copy of Studio's system presets, with the changes a made-up
//! vendor's files ask for and the files they leave.

use bamboozle_preset::PRESET_EXTENSION;
use bamboozle_run::{Answer, Change, Files, Plan, Preset, PresetWriter, Studio};
use bamboozle_studio::{FolderWriter, INFO_EXTENSION};
use std::fs;
use std::io;
use std::iter;
use std::path::{Path, PathBuf};

use crate::scratch::scratch;
use crate::support::system_dir;

/// What stands before the printer in a preset's name.
const FOR: char = '@';
/// Where the user's filaments stand in the folder made here, and the file
/// the tool notes its own in.
const FILAMENTS: &str = "user/4411/filament/base";
const RECORD: &str = "noted-by-the-tool";
/// A preset and its info file.
pub const PAIR: usize = 2;

/// A fresh Studio folder for one case, and the writer over it.
pub fn studio(case: &str) -> (FolderWriter, Studio) {
    let data = scratch(case);
    drop(fs::remove_dir_all(&data));
    let filaments = data.join(FILAMENTS);
    let studio = Studio { data, filaments };
    (writer(&studio), studio)
}

/// A writer over a Studio folder made here, keeping the tool's record in it.
pub fn writer(studio: &Studio) -> FolderWriter {
    FolderWriter::keeping(&system_dir(), &studio.data.join(RECORD))
}

/// What a writer answers to each change of a plan, in the plan's order.
pub fn answers(writer: &dyn PresetWriter, studio: &Studio, plan: &Plan) -> Vec<Answer<Files>> {
    let changes = plan.changes.iter();
    changes.map(|change| writer.apply(studio, change)).collect()
}

/// A folder and everything under it, each path beside the bytes it holds.
pub fn snapshot(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let below = within(dir).into_iter().flat_map(|path| snapshot(&path));
    let own = (dir.to_path_buf(), fs::read(dir).unwrap_or_default());
    iter::once(own).chain(below).collect()
}

/// Every entry of a folder, in name order; none when it does not stand.
pub fn within(dir: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(dir).into_iter().flatten();
    let mut paths: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
    paths.sort();
    paths
}

/// The fixture's system preset made for a printer, which every vendor file
/// here inherits: the first, two folders down, whose name states one.
pub fn systems() -> String {
    let sets = within(&system_dir());
    let kinds = sets.iter().flat_map(|set| within(set));
    let presets = kinds.flat_map(|kind| within(&kind));
    let stems = presets.filter_map(|preset| preset.file_stem().map(ToOwned::to_owned));
    let mut names = stems.map(|stem| stem.to_string_lossy().into_owned());
    names.find(|name| name.contains(FOR)).unwrap_or_default()
}

/// The change that adds a preset as its vendor stores it, at a price.
pub fn add(name: &str, cost: &str) -> Change {
    add_over(name, cost, (&systems(), ""))
}

/// The same change for a file that inherits this parent and states these
/// further members, each written as JSON with the comma that follows it.
pub fn add_over(name: &str, cost: &str, (inherits, more): (&str, &str)) -> Change {
    let (filament, printer) = name.split_once(FOR).unwrap_or_default();
    let body = format!(
        r#"{{"type":"filament","name":"{filament}{FOR}Maker","from":"User","inherits":"{inherits}",{more}"compatible_printers":["{printer}"],"filament_cost":["{cost}"]}}"#
    );
    let (name, inherits) = (name.to_string(), inherits.to_string());
    Change::Add(Preset {
        name,
        inherits,
        body,
    })
}

/// A copy of the fixture's system presets for one case to change, and the
/// folder of filament profiles in it.
pub fn own_system(case: &str) -> (PathBuf, PathBuf) {
    let system = scratch(case);
    drop(fs::remove_dir_all(&system));
    copied(&system_dir(), &system);
    let filaments = within(&system).into_iter().find(|entry| entry.is_dir());
    let profiles = within(&filaments.unwrap_or_default()).into_iter().next();
    (system, profiles.unwrap_or_default())
}

/// Copies a folder and everything under it; what cannot be copied is
/// missed by the case that needs it.
fn copied(from: &Path, to: &Path) {
    drop(fs::create_dir_all(to));
    for source in within(from) {
        let target = to.join(source.file_name().unwrap_or_default());
        if source.is_dir() {
            copied(&source, &target);
        } else {
            drop(fs::copy(&source, &target));
        }
    }
}

/// The change that removes the preset of a name.
pub fn gone(name: &str) -> Change {
    Change::Remove(name.to_string())
}

/// Where a preset and its info file stand in the user's filament folder.
pub fn files(studio: &Studio, name: &str) -> [PathBuf; PAIR] {
    let at = |kind| studio.filaments.join(format!("{name}.{kind}"));
    [PRESET_EXTENSION, INFO_EXTENSION].map(at)
}

/// A preset and its info file as they stand, and the bytes they hold.
pub fn read(pair: &[PathBuf; PAIR]) -> io::Result<(String, String, u64)> {
    let [preset, info] = pair;
    let (written, beside) = (fs::read_to_string(preset)?, fs::read_to_string(info)?);
    let bytes = u64::try_from(written.len() + beside.len()).unwrap_or(u64::MAX);
    Ok((written, beside, bytes))
}
