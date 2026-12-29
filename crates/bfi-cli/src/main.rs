//! `bambu import filament <bundle>.bbsflmt` — the composition root. It wires
//! the pure preset logic to the Studio writer and owns nothing else.

mod pipeline;

use std::env;
use std::path::Path;
use std::process::ExitCode;

/// The words of the one command this binary answers.
const IMPORT: &str = "import";
pub(crate) const FILAMENT: &str = "filament";
const STUDIO_DIR_FLAG: &str = "--studio-dir";
const USAGE: &str = "usage: bambu import filament <bundle>.bbsflmt --studio-dir <dir>";
/// How many leading arguments name the program itself.
const PROGRAM_WORDS: usize = 1;
/// Exit codes: a refusal names its cause; a usage error names the command.
const EXIT_REFUSED: u8 = 1;
const EXIT_USAGE: u8 = 2;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(PROGRAM_WORDS).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        [IMPORT, FILAMENT, bundle, STUDIO_DIR_FLAG, studio_dir] => {
            imported(Path::new(studio_dir), Path::new(bundle))
        }
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(EXIT_USAGE)
        }
    }
}

/// Runs the import and answers with its exit code, naming a refusal's cause.
fn imported(studio_dir: &Path, bundle: &Path) -> ExitCode {
    match pipeline::run(studio_dir, bundle) {
        Ok(_) => ExitCode::SUCCESS,
        Err(cause) => {
            eprintln!("bambu: refused — {cause}");
            ExitCode::from(EXIT_REFUSED)
        }
    }
}
