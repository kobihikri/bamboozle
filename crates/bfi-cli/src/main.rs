//! `bamboozle` — the composition root. It reads the command line into the one
//! thing asked for, wires the pure preset logic to the Studio writer, and owns
//! nothing else.

mod args;
mod catalogue;
mod journal;
mod pipeline;
mod plan;
mod verify;

use std::env;
use std::fmt::Display;
use std::process::ExitCode;

/// The name this binary was built under.
const NAME: &str = env!("CARGO_BIN_NAME");
/// What each verb takes, after the name and the verb.
const IMPORT_TAKES: &str = "import filament <bundle>.bbsflmt [--studio-dir <dir>] [--system-dir <dir>] \
                            [--dry-run] [--replace] [--restart] [--skip-running-check] [--journal <file>]";
const VERIFY_TAKES: &str =
    "verify filament <bundle>.bbsflmt [--studio-dir <dir>] [--system-dir <dir>] [--synced] [--journal <file>]";
const CATALOGUE_TAKES: &str = "catalogue list --catalogue-dir <dir> [--studio-dir <dir>]";
/// How many leading arguments name the program itself.
const PROGRAM_WORDS: usize = 1;
/// Exit codes: a refusal names its cause; a usage error names the command.
const EXIT_REFUSED: u8 = 1;
const EXIT_USAGE: u8 = 2;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(PROGRAM_WORDS).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let listed = catalogue::parse(&words).map(|listing| ended(catalogue::run(&listing)));
    let imported = || args::parse(&words).map(|asked| ended(pipeline::run(&asked)));
    listed.or_else(imported).unwrap_or_else(usage)
}

/// Teaches every verb, and answers as a usage error.
fn usage() -> ExitCode {
    let verbs = [IMPORT_TAKES, VERIFY_TAKES, CATALOGUE_TAKES];
    let lines = verbs.map(|takes| format!("{NAME} {takes}"));
    eprintln!("usage: {}", lines.join("\n       "));
    ExitCode::from(EXIT_USAGE)
}

/// The exit code of what was run, a refusal's cause named on the way.
fn ended<T, E: Display>(outcome: Result<T, E>) -> ExitCode {
    match outcome {
        Ok(_) => ExitCode::SUCCESS,
        Err(cause) => {
            eprintln!("{NAME}: refused — {cause}");
            ExitCode::from(EXIT_REFUSED)
        }
    }
}
