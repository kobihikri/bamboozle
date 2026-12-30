//! The ticks of `bamboozle catalogue choose` carried out: a ticked filament
//! the tool has not installed is fetched and installed through the import's
//! own stages, an installed one no longer ticked is removed, and the tool's
//! record is kept in step with both.
//!
//! Every preset is fetched before anything is written, so a catalogue that
//! cannot be reached changes nothing.

use super::RECORD;
use crate::args::{kept_by_this_system, Asked};
use crate::journal::JsonLines;
use crate::pipeline::{staged, StudioStages};
use bamboozle_preset::ports::BundleReader;
use bamboozle_preset::{
    chosen_for, preset_from_json, CatalogueSource, Changes, Offer, Preset, Refusal,
};
use bamboozle_studio::{removed, while_closed, InstallRecord, ListedStudio};
use std::env;
use std::path::{Path, PathBuf};

#[path = "progress.rs"]
pub mod progress;

/// What a preset the catalogue served is called in a refusal.
const STORED: &str = "the catalogue's preset";
/// How each change is said once it is made.
const INSTALLED: &str = "installed";
const REMOVED: &str = "removed";
/// How a filament that could not be installed or removed is said aside.
const REFUSED: &str = "not done";
/// What stands between the printers of one refused filament.
const BESIDE: &str = ", ";

/// Reads a vendor's stored preset as the one preset to install for the
/// printers chosen.
pub struct Choice {
    pub printers: Vec<String>,
}

impl BundleReader for Choice {
    fn read(&self, stored: &[u8]) -> Result<Vec<Preset>, Refusal> {
        let read = preset_from_json(stored);
        let preset = read.map_err(|cause| Refusal::of(STORED, &cause))?;
        Ok(vec![chosen_for(&preset, &self.printers)])
    }
}

/// Makes what the tool has installed in a Studio folder match the filaments
/// ticked, each named beside the offer it comes from.
pub fn carried_out(
    studio: &Path,
    source: &dyn CatalogueSource,
    ticked: &[(String, Offer)],
) -> Result<(), Refusal> {
    let record = InstallRecord::at(&studio.join(RECORD));
    let names: Vec<String> = ticked.iter().map(|(name, _)| name.clone()).collect();
    let changes = Changes::between(&record.names(), &names);
    let wanted = ticked
        .iter()
        .filter(|(name, _)| changes.install.contains(name));
    let served = wanted.map(|(_, offer)| fetched_for(source, offer));
    let fetched: Vec<(Vec<u8>, &Offer)> = served.collect::<Result<_, _>>()?;
    let write = || written(studio, &record, (&fetched, &changes.remove));
    guarded(studio, fetched.len() + changes.remove.len(), write)
}

/// One ticked filament's preset fetched, said as it is.
fn fetched_for<'a>(
    source: &dyn CatalogueSource,
    offer: &'a Offer,
) -> Result<(Vec<u8>, &'a Offer), Refusal> {
    progress::downloading(offer);
    source.preset(&offer.path).map(|bytes| (bytes, offer))
}

/// Runs the write: at once when nothing changes or no running Studio reads
/// the folder, and otherwise only while that Studio is closed.
fn guarded<W>(studio: &Path, changes: usize, write: W) -> Result<(), Refusal>
where
    W: FnOnce() -> Result<(), Refusal>,
{
    let own = kept_by_this_system().is_some_and(|own| own == studio);
    if own && changes != usize::MIN {
        return while_closed(ListedStudio::on(env::consts::OS).as_ref(), false, write);
    }
    write()
}

/// Installs each fetched filament, then removes each one no longer ticked.
fn written(
    studio: &Path,
    record: &InstallRecord,
    work: (&[(Vec<u8>, &Offer)], &[String]),
) -> Result<(), Refusal> {
    let opened = JsonLines::to(None);
    let journal = opened.map_err(|error| Refusal::of(RECORD, &error.to_string()))?;
    let asked = unattended(studio);
    let stages = StudioStages::of(&asked, &journal);
    let installs = work.0.iter();
    let installs = installs.map(|fetched| installed(&stages, record, fetched));
    let removals = work
        .1
        .iter()
        .map(|name| removed(stages.dir(), record, name).map(|()| println!("{REMOVED}: {name}")));
    let tried: Vec<Result<(), Refusal>> = installs.chain(removals).collect();
    progress::summed(&tried, work.0.len());
    told(tried)
}

/// Says aside every refusal but the last, which is what the run answers
/// with; a run where nothing was refused answers well.
fn told(tried: Vec<Result<(), Refusal>>) -> Result<(), Refusal> {
    let mut refused: Vec<Refusal> = tried.into_iter().filter_map(Result::err).collect();
    let last = refused.pop();
    let said = refused.iter();
    said.for_each(|refusal| eprintln!("{REFUSED} — {refusal}"));
    last.map_or(Ok(()), Err)
}

/// One filament installed for its offer's printers and noted in the record.
fn installed(
    stages: &StudioStages,
    record: &InstallRecord,
    (stored, offer): &(Vec<u8>, &Offer),
) -> Result<(), Refusal> {
    let reader = Choice {
        printers: offer.printers.clone(),
    };
    let label = format!("{} @{}", offer.material, offer.printers.join(BESIDE));
    let tried = staged(stages, false, (&reader, stored));
    let presets = tried.map_err(|refusal| Refusal::of(&label, &refusal.to_string()))?;
    presets.iter().try_for_each(|preset| {
        println!("{INSTALLED}: {}", preset.name());
        let noted = record.noting(preset.name());
        noted.map_err(|error| Refusal::of(preset.name(), &error.to_string()))
    })
}

/// An import into a Studio folder as nobody typed it: its own system
/// profiles, a real write, nothing replaced.
pub fn unattended(studio: &Path) -> Asked {
    Asked {
        bundle: PathBuf::new(),
        studio_dir: studio.to_path_buf(),
        system_dir: studio.join("system"),
        dry_run: false,
        journal: None,
        synced: false,
        replace: false,
        restart: false,
        live: false,
        verify: false,
    }
}
