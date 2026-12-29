//! `bambu import filament <bundle>.bbsflmt` — the composition root. It wires
//! the pure preset logic to the Studio writer and owns nothing else.

mod pipeline;

use std::env;
use std::path::Path;
use std::process::ExitCode;

/// The words of the one command this binary answers.
const IMPORT: &str = "import";
use bfi_studio::FILAMENT_KIND as FILAMENT;
const STUDIO_DIR_FLAG: &str = "--studio-dir";
const SYSTEM_DIR_FLAG: &str = "--system-dir";
/// Where Studio keeps its system profiles under its data directory.
const SYSTEM_FOLDER: &str = "system";
const USAGE: &str =
    "usage: bambu import filament <bundle>.bbsflmt --studio-dir <dir> [--system-dir <dir>]";
/// How many leading arguments name the program itself.
const PROGRAM_WORDS: usize = 1;
/// Exit codes: a refusal names its cause; a usage error names the command.
const EXIT_REFUSED: u8 = 1;
const EXIT_USAGE: u8 = 2;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(PROGRAM_WORDS).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        [IMPORT, FILAMENT, bundle, STUDIO_DIR_FLAG, studio] => {
            let system = Path::new(studio).join(SYSTEM_FOLDER);
            imported(Path::new(studio), &system, Path::new(bundle))
        }
        [IMPORT, FILAMENT, bundle, STUDIO_DIR_FLAG, studio, SYSTEM_DIR_FLAG, system] => {
            imported(Path::new(studio), Path::new(system), Path::new(bundle))
        }
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(EXIT_USAGE)
        }
    }
}

/// Runs the import and answers with its exit code, naming a refusal's cause.
fn imported(studio_dir: &Path, system_dir: &Path, bundle: &Path) -> ExitCode {
    match pipeline::run(studio_dir, system_dir, bundle) {
        Ok(_) => ExitCode::SUCCESS,
        Err(cause) => {
            eprintln!("bambu: refused — {cause}");
            ExitCode::from(EXIT_REFUSED)
        }
    }
}
