//! The strategy chosen for each port, from the arguments and the system the
//! command runs on.

use std::env;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use bamboozle_catalogue::{Bring, CarriedCatalogue, Carry, Esun, EverySize};
use bamboozle_catalogue::{Fetch, Keep, OpenEsun, Polymaker, SiteCatalogue};
use bamboozle_preset::{CatalogueSource, FolderCatalogue};
use bamboozle_run::{Acquisition, Catalogue, Package, PresetWriter, Recorder};
use bamboozle_studio::{studio_data_dir, AuditFile, DryRun, FolderWriter};
use bamboozle_studio::{ChosenPrinters, InstalledStudio, ListedStudio};
use bamboozle_studio::{StudioGenerics, HOME_VARIABLE, LINUX};

use crate::arguments::{Arguments, CATALOGUE_DIR, DOWNLOADS, DRY_RUN, PRINTER, STUDIO_DIR};
use crate::arrivals::Arrivals;

/// Where Studio keeps the presets it ships with, and the file the tool
/// notes its own installs in, both inside Studio's folder.
const SHIPPED: &str = "system";
const NOTED: &str = "bamboozle/installed.txt";
/// The folder beside the audits what arrived is kept in, and the file there
/// the choice of printers is kept in.
const PACKAGES: &str = "bamboozle-packages";
const CHOICE: &str = "bamboozle-printers.txt";
/// The site the first vendor's preset files are read from.
const PRESET_SITE: &str = "https://presets.polymaker.com";
/// The copy of that vendor's list and profiles the program carries, and when
/// it was retrieved, in seconds since 1970.
const CARRIED: &[u8] = include_bytes!("../../../data/polymaker/presets.zip");
const RETRIEVED: &str = include_str!("../../../data/polymaker/retrieved.txt");
/// The same of the second vendor's filaments, as open data has them.
const OPEN_DATA: &[u8] = include_bytes!("../../../data/esun/esun_3d.zip");
const GATHERED: &str = include_str!("../../../data/esun/retrieved.txt");
/// How long a fetch may take, and how many bytes it may bring.
const PATIENCE: Duration = Duration::from_secs(30);
const LIMIT: u64 = 32 * 1024 * 1024;
/// Where a person's folder stands by each system's variable, and the folder
/// in it a browser saves to.
const HOMES: [&str; 2] = [HOME_VARIABLE, "USERPROFILE"];
const SAVED_TO: &str = "Downloads";

/// Every strategy of one run.
pub struct Chosen {
    pub locator: ChosenPrinters,
    pub polymaker: Box<dyn Catalogue>,
    pub esun: Box<dyn Catalogue>,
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

/// Studio, and the printers chosen: its shipped profiles and the file of the
/// choice are where these say.
fn locator(named: Option<&Path>, (shipped, choice): (&Path, &Path)) -> ChosenPrinters {
    let system = env::consts::OS;
    let own = || InstalledStudio::on(system, &set, ListedStudio::on(system));
    let studio = named.map_or_else(own, InstalledStudio::at);
    ChosenPrinters::keeping(studio, shipped, choice)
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

/// A vendor at every nozzle size this Studio ships a generic preset for.
fn every_size(vendor: Box<dyn Catalogue>, system: &Path) -> Box<dyn Catalogue> {
    let generics = Box::new(StudioGenerics::under(system));
    Box::new(EverySize::of(vendor, generics))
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

/// The folder a browser saves to for the person running the command, unless
/// the arguments name another.
fn downloads(asked: &Arguments) -> PathBuf {
    let home = HOMES.iter().find_map(|variable| set(variable));
    let saved_to = || PathBuf::from(home.unwrap_or_default()).join(SAVED_TO);
    let given = asked.all(DOWNLOADS).pop().map(PathBuf::from);
    given.unwrap_or_else(saved_to)
}

/// What is kept under this name beside the folder of this audit.
fn beside(audit: &Path, name: &str) -> PathBuf {
    let users = audit.parent().and_then(Path::parent).unwrap_or(audit);
    users.join(name)
}

/// The fetch of a package, which is kept here; the copy carried, retrieved
/// then, stands behind both.
fn fetch(packages: &Path, (copy, retrieved): (CarriedCatalogue, &str)) -> Carry {
    let fetch = Box::new(Fetch::within(PATIENCE, LIMIT));
    let keep = Keep::of(fetch, packages.to_path_buf());
    let since = retrieved.trim().parse().map(Duration::from_secs);
    let when = UNIX_EPOCH + since.unwrap_or_default();
    Carry::behind(Box::new(keep), (copy, when))
}

/// The second vendor and the way its package arrives: its own file where the
/// person downloaded it, now or before; open data otherwise. Where no Studio
/// stands no download is looked for.
fn esun(
    downloads: PathBuf,
    (system, packages): (&Path, &Path),
) -> (Box<dyn Catalogue>, Box<dyn Acquisition>) {
    let bring = Box::new(Bring::looking_in(downloads));
    let own = Keep::of(bring, packages.to_path_buf());
    let whole = |(package, _): (Package, u64)| Esun.offers(&package, &[]).is_ok();
    let standing = system.is_dir();
    if standing && own.package(&Esun).is_ok_and(whole) {
        return (Box::new(Esun), Box::new(own));
    }
    let open = OpenEsun::over(Box::new(StudioGenerics::under(system)));
    let copy = (CarriedCatalogue::whole(OPEN_DATA), GATHERED);
    (Box::new(open), Box::new(fetch(packages, copy)))
}

/// The second vendor's package arrives its own way; the first vendor's is
/// read from its folder when one is given, fetched otherwise.
fn arrivals(
    folder: Option<&String>,
    (first, own): (&str, (String, Box<dyn Acquisition>)),
    packages: &Path,
) -> Arrivals {
    let given = folder.map(|folder| (first.to_string(), Bring::looking_in(PathBuf::from(folder))));
    let fetch = fetch(packages, (CarriedCatalogue::of(CARRIED), RETRIEVED));
    Arrivals { own, given, fetch }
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
    let system = data.join(SHIPPED);
    let polymaker = every_size(Box::new(polymaker(folder.as_ref())), &system);
    let recorder = recorder(named.as_deref(), &data.join(NOTED));
    let [packages, choice] = [PACKAGES, CHOICE].map(|name| beside(&recorder.path(), name));
    let (esun, way) = esun(downloads(asked), (&system, &packages));
    let own = (esun.vendor().to_string(), way);
    let arrivals = arrivals(folder.as_ref(), (polymaker.vendor(), own), &packages);
    Chosen {
        locator: locator(named.as_deref(), (&system, &choice)).also(asked.all(PRINTER)),
        arrivals,
        polymaker,
        esun: every_size(esun, &system),
        writer: writer(&data, asked.has(DRY_RUN)),
        recorder,
    }
}
