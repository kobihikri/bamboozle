//! The import pipeline, composed at this one site: the bundle reader, Studio's
//! system profiles, the flattener, the identity rule and the folder installer,
//! each behind its port, each recording what it decided in the one journal.

use crate::args::Asked;
use crate::journal::{preset_path, JsonLines};
use crate::plan::Plan;
use crate::verify::verified;
use bamboozle_preset::ports::{
    import, BundleReader, Identity, Installer, Journal, ProfileLibrary, Stages,
};
use bamboozle_preset::{standalone_presets, Preset, Refusal, StudioFlattener, ZipBundleReader};
use bamboozle_studio::{
    logged_in_folder, new_info, replacing_info, user_filament_dir, while_closed, FolderInstaller,
    ListedStudio, SystemProfileLibrary, INFO_EXTENSION,
};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Why an import that otherwise finished is still refused.
const JOURNAL_LOST: &str = "a row of the journal could not be written";
/// What the journal is called in a refusal when no file was named for it.
const NO_JOURNAL: &str = "the journal";

/// The stages that depend on one Studio directory: who is logged in there,
/// its system profiles, where custom filaments stand, and a new `.info`.
pub struct StudioStages<'a> {
    user: Option<String>,
    library: SystemProfileLibrary,
    dir: PathBuf,
    folder: FolderInstaller,
    info: String,
    journal: &'a JsonLines,
}

/// Seconds since the epoch, as a `.info` file states its time.
fn now() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map(|elapsed| elapsed.as_secs()).unwrap_or_default()
}

impl<'a> StudioStages<'a> {
    pub fn of(asked: &Asked, journal: &'a JsonLines) -> Self {
        let user = logged_in_folder(&asked.studio_dir);
        let info = new_info(user.as_deref(), now());
        let dir = user_filament_dir(&asked.studio_dir);
        let library = SystemProfileLibrary::open(&asked.system_dir);
        let guarded = FolderInstaller::into(&dir).reserving(&library.names());
        let folder = if asked.replace {
            guarded.replacing()
        } else {
            guarded
        };
        Self {
            user,
            library,
            dir,
            folder,
            info,
            journal,
        }
    }

    /// Where this Studio keeps custom filaments.
    pub fn dir(&self) -> &Path {
        &self.dir
    }
}

impl BundleReader for StudioStages<'_> {
    fn read(&self, bundle: &[u8]) -> Result<Vec<Preset>, Refusal> {
        ZipBundleReader.presets(bundle)
    }
}

impl ProfileLibrary for StudioStages<'_> {
    fn chain(&self, preset: &Preset) -> Result<Vec<Preset>, Refusal> {
        let chain = self.library.resolve(preset)?;
        let parents = chain.iter();
        parents.for_each(|parent| self.journal.resolved(preset, parent));
        Ok(chain)
    }
}

impl Identity for StudioStages<'_> {
    fn identify(&self, flat: &Preset) -> Vec<Preset> {
        let presets = standalone_presets(flat, self.user.as_deref(), &[]);
        let named = presets.iter();
        named.for_each(|preset| self.journal.identified(preset));
        presets
    }
}

impl Installer for StudioStages<'_> {
    fn install(&self, identified: &Preset) -> Result<(), Refusal> {
        let beside = preset_path(&self.dir, identified).with_extension(INFO_EXTENSION);
        let replaced = fs::read_to_string(beside).ok();
        let later = replaced.map(|standing| replacing_info(&standing, now()));
        let info = later.unwrap_or_else(|| self.info.clone());
        self.folder.install(identified, &info)
    }
}

impl Journal for StudioStages<'_> {
    fn record(&self, stage: &str, preset: &Preset) {
        println!("{stage}: {}", preset.name());
        let file = preset_path(&self.dir, preset);
        self.journal.placed(stage, &file);
    }
}

fn refusal_at(place: &Path, cause: &dyn ToString) -> Refusal {
    Refusal::of(&place.to_string_lossy(), &cause.to_string())
}

/// The bundle the command line named, read whole.
pub fn bundle_bytes(asked: &Asked) -> Result<Vec<u8>, Refusal> {
    let read = fs::read(&asked.bundle);
    read.map_err(|error| refusal_at(&asked.bundle, &error))
}

/// Runs the import or the verification that was asked for, answering the presets installed, or
/// planned on a dry run, or why nothing was; a refusal is journaled too.
pub fn run(asked: &Asked) -> Result<Vec<Preset>, Refusal> {
    let named = asked.journal.as_deref();
    let place = named.unwrap_or(Path::new(NO_JOURNAL));
    let opened = JsonLines::to(named);
    let journal = opened.map_err(|error| refusal_at(place, &error))?;
    let act = if asked.verify { verified } else { imported };
    let done = act(asked, &journal);
    let done = done.inspect_err(|refusal| journal.refused(refusal));
    let lost = refusal_at(place, &JOURNAL_LOST);
    done.and_then(|presets| journal.kept().then_some(presets).ok_or(lost))
}

/// The import, run only while the Studio that reads the folder is closed: a
/// folder no running Studio reads, and a dry run, are not held to that.
fn imported(asked: &Asked, journal: &JsonLines) -> Result<Vec<Preset>, Refusal> {
    if !asked.live || asked.dry_run {
        return written(asked, journal);
    }
    let mut done = Vec::new();
    let keep = || written(asked, journal).map(|presets| done = presets);
    while_closed(
        ListedStudio::on(env::consts::OS).as_ref(),
        asked.restart,
        keep,
    )?;
    Ok(done)
}

/// The import itself, every stage recording through the journal handed in.
fn written(asked: &Asked, journal: &JsonLines) -> Result<Vec<Preset>, Refusal> {
    let bytes = bundle_bytes(asked)?;
    let studio = StudioStages::of(asked, journal);
    staged(&studio, asked.dry_run, (&studio, &bytes))
}

/// One import through the stages of a Studio folder, its bytes read by the
/// reader that understands them; a dry run plans and writes nothing.
pub fn staged(
    studio: &StudioStages,
    dry_run: bool,
    source: (&dyn BundleReader, &[u8]),
) -> Result<Vec<Preset>, Refusal> {
    let plan = Plan::into(&studio.dir, studio.journal);
    let real: (&dyn Installer, &dyn Journal) = (studio, studio);
    let (installer, journal) = if dry_run {
        (&plan as &dyn Installer, &plan as &dyn Journal)
    } else {
        real
    };
    let flattener = &StudioFlattener;
    let stages: Stages<'_> = (source.0, studio, flattener, studio, installer, journal);
    import(&stages, source.1)
}
