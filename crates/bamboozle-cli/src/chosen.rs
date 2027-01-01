//! The strategy chosen for each port, from the arguments and the system the
//! command runs on.

use std::env;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use bamboozle_catalogue::{Bring, CarriedCatalogue, Carry, Esun};
use bamboozle_catalogue::{Fetch, Keep, Polymaker, SiteCatalogue};
use bamboozle_preset::{CatalogueSource, FolderCatalogue};
use bamboozle_run::{Catalogue, PresetWriter, Recorder};
use bamboozle_studio::{studio_data_dir, AuditFile, DryRun, FolderWriter};
use bamboozle_studio::{InstalledStudio, ListedStudio, HOME_VARIABLE, LINUX};

use crate::arguments::{Arguments, CATALOGUE_DIR, DOWNLOADS, DRY_RUN, STUDIO_DIR};
use crate::arrivals::Arrivals;

/// Where Studio keeps the presets it ships with, and the file the tool
/// notes its own installs in, both inside Studio's folder.
const SHIPPED: &str = "system";
const NOTED: &str = "bamboozle/installed.txt";
/// The folder beside the audits what arrived is kept in.
const PACKAGES: &str = "bamboozle-packages";
/// The site the first vendor's preset files are read from.
const PRESET_SITE: &str = "https://presets.polymaker.com";
/// The copy of that vendor's list and profiles the program carries, and when
/// it was retrieved, in seconds since 1970.
const CARRIED: &[u8] = include_bytes!("../../../data/polymaker/presets.zip");
const RETRIEVED: &str = include_str!("../../../data/polymaker/retrieved.txt");
/// How long a fetch may take, and how many bytes it may bring.
const PATIENCE: Duration = Duration::from_secs(30);
const LIMIT: u64 = 32 * 1024 * 1024;
/// Where a person's folder stands by each system's variable, and the folder
/// in it a browser saves to.
const HOMES: [&str; 2] = [HOME_VARIABLE, "USERPROFILE"];
const SAVED_TO: &str = "Downloads";

/// Every strategy of one run.
pub struct Chosen {
    pub locator: InstalledStudio,
    pub polymaker: Polymaker,
    pub esun: Esun,
    pub arrivals: Arrivals,
    pub writer: Box<dyn PresetWriter>,
    pub recorder: AuditFile,
}

/// What a variable of this system is set to.
pub(crate) fn set(name: &str) -> Option<String> {
    env::var(name).ok()
}

/// The Studio folder the arguments name, unless it is the one this system
/// keeps: that one is asked of the system, and so is whether Studio runs.
pub(crate) fn named(asked: &Arguments) -> Option<PathBuf> {
    let own = studio_data_dir(env::consts::OS, &set);
    let given = asked.all(STUDIO_DIR).pop().map(PathBuf::from);
    given.filter(|given| own.as_ref() != Some(given))
}

fn locator(named: Option<&Path>) -> InstalledStudio {
    let system = env::consts::OS;
    let own = || InstalledStudio::on(system, &set, ListedStudio::on(system));
    named.map_or_else(own, InstalledStudio::at)
}

/// The audit of this run: beside the folder named, or where this system
/// keeps a person's data.
fn recorder(named: Option<&Path>, noted: &Path) -> AuditFile {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let begun = now.map_or(u64::MIN, |since| since.as_secs());
    let around = named.and_then(Path::parent);
    let beside = |_: &str| around.map(|around| around.to_string_lossy().into_owned());
    let audit = match named {
        Some(_) => AuditFile::on(LINUX, &beside, begun),
        None => AuditFile::on(env::consts::OS, &set, begun),
    };
    audit.noting(noted)
}

/// The first vendor, its files read from the folder named or from its site,
/// and from the copy carried when that does not give them.
fn polymaker(folder: Option<&String>) -> Polymaker {
    let source: Box<dyn CatalogueSource> = match folder {
        Some(folder) => Box::new(FolderCatalogue::in_folder(Path::new(folder))),
        None => {
            let site = Box::new(SiteCatalogue::at(PRESET_SITE));
            Box::new(CarriedCatalogue::of(CARRIED).behind(site))
        }
    };
    Polymaker::reading(source)
}

/// The folder a browser saves to for the person running the command.
fn saved_to() -> PathBuf {
    let home = HOMES.iter().find_map(|variable| set(variable));
    PathBuf::from(home.unwrap_or_default()).join(SAVED_TO)
}

/// The fetch of a package, which is kept here; the list carried stands behind
/// both.
fn fetch(packages: &Path) -> Carry {
    let fetch = Box::new(Fetch::within(PATIENCE, LIMIT));
    let keep = Keep::of(fetch, packages.to_path_buf());
    let since = RETRIEVED.trim().parse().map(Duration::from_secs);
    let when = UNIX_EPOCH + since.unwrap_or_default();
    Carry::behind(Box::new(keep), (CarriedCatalogue::of(CARRIED), when))
}

/// The second vendor's package is brought from the downloads; the first
/// vendor's is read from its folder when one is given, fetched otherwise.
fn arrivals(asked: &Arguments, makers: (&str, &str), audit: &Path) -> Arrivals {
    let (first, second) = makers;
    let downloads = asked.all(DOWNLOADS).pop().map(PathBuf::from);
    let downloads = downloads.unwrap_or_else(saved_to);
    let folder = asked.all(CATALOGUE_DIR).pop().map(PathBuf::from);
    let users = audit.parent().and_then(Path::parent).unwrap_or(audit);
    let packages = users.join(PACKAGES);
    let bring = Box::new(Bring::looking_in(downloads));
    let keep = Keep::of(bring, packages.clone());
    Arrivals {
        brought: vec![(second.to_string(), keep)],
        given: folder.map(|folder| (first.to_string(), Bring::looking_in(folder))),
        fetch: fetch(&packages),
    }
}

/// The writer over Studio's folder, or its dry run.
fn writer(data: &Path, dry: bool) -> Box<dyn PresetWriter> {
    let real = FolderWriter::keeping(&data.join(SHIPPED), &data.join(NOTED));
    match dry {
        true => Box::new(DryRun::of(real)),
        false => Box::new(real),
    }
}

/// Chooses every strategy for these arguments.
pub fn chosen(asked: &Arguments) -> Chosen {
    let named = named(asked);
    let own = || studio_data_dir(env::consts::OS, &set).unwrap_or_default();
    let data = named.clone().unwrap_or_else(own);
    let folder = asked.all(CATALOGUE_DIR).pop();
    let (polymaker, esun) = (polymaker(folder.as_ref()), Esun);
    let recorder = recorder(named.as_deref(), &data.join(NOTED));
    let makers = (polymaker.vendor(), esun.vendor());
    let arrivals = arrivals(asked, makers, &recorder.path());
    Chosen {
        locator: locator(named.as_deref()),
        arrivals,
        polymaker,
        esun,
        writer: writer(&data, asked.has(DRY_RUN)),
        recorder,
    }
}
