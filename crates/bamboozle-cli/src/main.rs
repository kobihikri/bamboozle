//! `bamboozle` — the composition root. It reads the command line into what
//! was asked for, has the strategies chosen and the run called, and owns
//! nothing else.

mod arguments;
mod arrivals;
mod chosen;
mod compose;
mod exit;
mod knowing;
mod shown;
mod terminal;

use std::env;
use std::process::ExitCode;

/// The name this binary was built under.
const NAME: &str = env!("CARGO_BIN_NAME");
/// The word that asks which package this is, and the version it was built as.
const VERSION_FLAG: &str = "--version";
const VERSION: &str = env!("CARGO_PKG_VERSION");
/// How many leading arguments name the program itself.
const PROGRAM_WORDS: usize = 1;
const BETWEEN_WORDS: &str = " ";

/// The command. Contract: docs/contracts/command.md
fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(PROGRAM_WORDS).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let versioned = (words == [VERSION_FLAG]).then(version);
    let shown = |asked: &arguments::Arguments| asked.plainly() || terminal::interactive();
    let understood = || arguments::parse(&words).filter(shown);
    let guided = || understood().map(|asked| compose::guided(&asked));
    let answered = versioned.or_else(guided);
    answered.unwrap_or_else(|| usage(&words))
}

/// Says which package this is.
fn version() -> ExitCode {
    println!("{NAME} {VERSION}");
    ExitCode::SUCCESS
}

/// Says which words were not understood, teaches every flag, and answers as
/// a usage error.
fn usage(words: &[&str]) -> ExitCode {
    eprintln!("{NAME}: not understood — {}", words.join(BETWEEN_WORDS));
    eprintln!("usage: {NAME} {}", arguments::help());
    ExitCode::from(exit::NOT_UNDERSTOOD)
}
