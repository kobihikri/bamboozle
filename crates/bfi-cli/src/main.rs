//! `bambu import filament <bundle>.bbsflmt` — the composition root. It wires
//! the pure preset logic to the Studio writer and owns nothing else.

mod args;
mod journal;
mod pipeline;
mod plan;
mod verify;

use std::env;
use std::process::ExitCode;

const USAGE: &str = "usage: bambu import filament <bundle>.bbsflmt [--studio-dir <dir>] \
                     [--system-dir <dir>] [--dry-run] [--replace] [--restart] [--skip-running-check] [--journal <file>]\n       \
                     bambu verify filament <bundle>.bbsflmt [--studio-dir <dir>] \
                     [--system-dir <dir>] [--synced] [--journal <file>]";
/// How many leading arguments name the program itself.
const PROGRAM_WORDS: usize = 1;
/// Exit codes: a refusal names its cause; a usage error names the command.
const EXIT_REFUSED: u8 = 1;
const EXIT_USAGE: u8 = 2;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(PROGRAM_WORDS).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match args::parse(&words) {
        Some(asked) => imported(&asked),
        None => {
            eprintln!("{USAGE}");
            ExitCode::from(EXIT_USAGE)
        }
    }
}

/// Runs the import and answers with its exit code, naming a refusal's cause.
fn imported(asked: &args::Asked) -> ExitCode {
    match pipeline::run(asked) {
        Ok(_) => ExitCode::SUCCESS,
        Err(cause) => {
            eprintln!("bambu: refused — {cause}");
            ExitCode::from(EXIT_REFUSED)
        }
    }
}
