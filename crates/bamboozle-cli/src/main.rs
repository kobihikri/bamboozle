//! `bamboozle` — the composition root. It reads the command line into the one
//! thing asked for, wires the pure preset logic to the Studio writer, and owns
//! nothing else.

mod args;
mod arguments;
mod catalogue;
mod compose;
mod dry_writer;
mod exit;
mod journal;
mod pipeline;
mod plan;
mod studio_folder;
mod vendor_source;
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
const CATALOGUE_TAKES: &str =
    "catalogue list|choose [--catalogue-url <url> | --catalogue-dir <dir>] [--studio-dir <dir>]";
/// The word that asks which package this is, and the version it was built as.
const VERSION_FLAG: &str = "--version";
const VERSION: &str = env!("CARGO_PKG_VERSION");
/// How many leading arguments name the program itself.
const PROGRAM_WORDS: usize = 1;
/// Exit codes: a refusal names its cause; a usage error names the command.
const EXIT_REFUSED: u8 = 1;
const BETWEEN_WORDS: &str = " ";

/// The command. Contract: docs/contracts/command.md
fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(PROGRAM_WORDS).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let versioned = (words == [VERSION_FLAG]).then(version);
    let listed = || catalogue::parse(&words).map(|listing| ended(catalogue::run(&listing)));
    let imported = || args::parse(&words).map(|asked| ended(pipeline::run(&asked)));
    let plainly = || arguments::parse(&words).filter(arguments::Arguments::plainly);
    let guided = || plainly().map(|asked| compose::guided(&asked));
    let answered = versioned.or_else(guided).or_else(listed).or_else(imported);
    answered.unwrap_or_else(|| usage(&words))
}

/// Says which package this is.
fn version() -> ExitCode {
    println!("{NAME} {VERSION}");
    ExitCode::SUCCESS
}

/// Says which words were not understood, teaches every verb and flag, and
/// answers as a usage error.
fn usage(words: &[&str]) -> ExitCode {
    let verbs = [IMPORT_TAKES, VERIFY_TAKES, CATALOGUE_TAKES];
    let lines = verbs.map(|takes| format!("{NAME} {takes}"));
    eprintln!("{NAME}: not understood — {}", words.join(BETWEEN_WORDS));
    let (taught, flags) = (lines.join("\n       "), arguments::help());
    eprintln!("usage: {taught}\n       {flags}");
    ExitCode::from(exit::NOT_UNDERSTOOD)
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
