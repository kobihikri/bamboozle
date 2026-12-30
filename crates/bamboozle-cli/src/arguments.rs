//! What the words after the program's name ask the guided command for.

use std::slice::Iter;

use bamboozle_cli::Flags;

/// The flags that stand alone, then the flags that take the word after them.
const ALONE: &str = "--plain --yes --dry-run --help --version";
const TAKING: &str = "--vendor --printer --add --remove --nozzle --studio-dir --catalogue-dir \
    --catalogue-url";
const PLAIN: usize = 0;
const YES: usize = 1;
pub const DRY_RUN: usize = 2;
pub const HELP: usize = 3;
const PRINTER: usize = 1;
const ADD: usize = 2;
const REMOVE: usize = 3;
const NOZZLE: usize = 4;
pub const STUDIO_DIR: usize = 5;
pub const CATALOGUE_DIR: usize = 6;
pub const CATALOGUE_URL: usize = 7;

/// The flags given: those standing alone, and those given with a word.
pub struct Arguments {
    alone: Vec<String>,
    taking: Vec<(String, String)>,
}

/// Every flag the command takes, as the help says them.
pub fn help() -> String {
    format!("flags: {ALONE} {TAKING}")
}

/// The arguments the words spell; none when a word is not a flag this
/// command takes, a flag lacks its word, or there are no words at all.
pub fn parse(words: &[&str]) -> Option<Arguments> {
    let mut asked = Arguments {
        alone: Vec::new(),
        taking: Vec::new(),
    };
    let mut left = words.iter();
    while let Some(word) = left.next() {
        asked.given(word, &mut left)?;
    }
    (!words.is_empty()).then_some(asked)
}

impl Arguments {
    /// Takes one flag in, with the word after it when it takes one.
    fn given(&mut self, word: &str, left: &mut Iter<&str>) -> Option<()> {
        if ALONE.split_whitespace().any(|flag| flag == word) {
            self.alone.push(word.to_string());
            return Some(());
        }
        let known = TAKING.split_whitespace().find(|flag| *flag == word)?;
        let with = left.next()?.to_string();
        self.taking.push((known.to_string(), with));
        Some(())
    }

    /// Whether the flag standing alone at this place was given.
    pub fn has(&self, place: usize) -> bool {
        let flag = ALONE.split_whitespace().nth(place).unwrap_or_default();
        self.alone.iter().any(|given| given == flag)
    }

    /// Every word given with the flag at this place, in the order given.
    pub fn all(&self, place: usize) -> Vec<String> {
        let flag = TAKING.split_whitespace().nth(place).unwrap_or_default();
        let given = self.taking.iter().filter(|(name, _)| name == flag);
        given.map(|(_, word)| word.clone()).collect()
    }

    /// Whether these arguments ask for the command that speaks in plain
    /// lines, or for its help.
    pub fn plainly(&self) -> bool {
        self.has(PLAIN) || self.has(HELP)
    }

    /// What the plain face answers from.
    pub fn flags(&self) -> Flags {
        Flags {
            add: self.all(ADD),
            remove: self.all(REMOVE),
            printer: self.all(PRINTER).pop(),
            nozzle: self.all(NOZZLE).pop(),
            yes: self.has(YES),
        }
    }
}
