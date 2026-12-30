//! The golden sample and the Studio profiles it needs are pinned by digest:
//! every fixture file is listed in the manifest and hashes to what it records.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Where the fixtures stand, from this crate's manifest directory.
const FIXTURES_FROM_CRATE: &str = "../../fixtures";
const MANIFEST_NAME: &str = "MANIFEST.sha256";
/// What parts a manifest line into its digest and its path, as `shasum` writes it.
const DIGEST_GAP: &str = "  ";
/// The separator a manifest path is written with, and the one Windows answers with.
const MANIFEST_SEPARATOR: &str = "/";
const WINDOWS_SEPARATOR: char = '\\';
/// A digest known from the standard, and the message it belongs to.
const KNOWN_MESSAGE: &[u8] = b"abc";
const KNOWN_DIGEST: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

/// SHA-256 as FIPS 180-4 states it: sizes, the padding mark, the offsets the
/// message schedule reaches back by, and the rotation triples of its functions.
const STATE_WORDS: usize = 8;
const BLOCK_BYTES: usize = 64;
const WORD_BYTES: usize = 4;
const LENGTH_BYTES: usize = 8;
const BITS_PER_BYTE: u64 = 8;
const PAD_MARK: u8 = 0x80;
const PAD_FILL: u8 = 0;
const SCHEDULE_WORDS: usize = 64;
const GIVEN_WORDS: usize = 16;
const BACK_NEAR: usize = 2;
const BACK_MID: usize = 7;
const BACK_FAR: usize = 15;
const TRIPLE: usize = 3;
const SMALL_ZERO: [u32; TRIPLE] = [7, 18, 3];
const SMALL_ONE: [u32; TRIPLE] = [17, 19, 10];
const BIG_ZERO: [u32; TRIPLE] = [2, 13, 22];
const BIG_ONE: [u32; TRIPLE] = [6, 11, 25];
const INITIAL: [u32; STATE_WORDS] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];
const ROUND: [u32; SCHEDULE_WORDS] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

fn small(word: u32, [near, mid, shift]: [u32; TRIPLE]) -> u32 {
    word.rotate_right(near) ^ word.rotate_right(mid) ^ (word >> shift)
}

fn big(word: u32, [near, mid, far]: [u32; TRIPLE]) -> u32 {
    word.rotate_right(near) ^ word.rotate_right(mid) ^ word.rotate_right(far)
}

fn padded(message: &[u8]) -> Vec<u8> {
    let bits = (message.len() as u64).wrapping_mul(BITS_PER_BYTE);
    let mut bytes = message.to_vec();
    bytes.push(PAD_MARK);
    let short = (BLOCK_BYTES - (bytes.len() + LENGTH_BYTES) % BLOCK_BYTES) % BLOCK_BYTES;
    bytes.resize(bytes.len() + short, PAD_FILL);
    bytes.extend_from_slice(&bits.to_be_bytes());
    bytes
}

fn schedule(block: &[u8]) -> Vec<u32> {
    let (given, _) = block.as_chunks::<WORD_BYTES>();
    let mut words: Vec<u32> = given.iter().map(|word| u32::from_be_bytes(*word)).collect();
    for at in GIVEN_WORDS..SCHEDULE_WORDS {
        let near = small(words[at - BACK_NEAR], SMALL_ONE).wrapping_add(words[at - BACK_MID]);
        let far = small(words[at - BACK_FAR], SMALL_ZERO).wrapping_add(words[at - GIVEN_WORDS]);
        words.push(near.wrapping_add(far));
    }
    words
}

fn round([a, b, c, d, e, f, g, h]: [u32; STATE_WORDS], keyed: u32) -> [u32; STATE_WORDS] {
    let choose = (e & f) ^ (!e & g);
    let majority = (a & b) ^ (a & c) ^ (b & c);
    let first = h
        .wrapping_add(big(e, BIG_ONE))
        .wrapping_add(choose)
        .wrapping_add(keyed);
    let second = big(a, BIG_ZERO).wrapping_add(majority);
    [
        first.wrapping_add(second),
        a,
        b,
        c,
        d.wrapping_add(first),
        e,
        f,
        g,
    ]
}

fn compressed(state: [u32; STATE_WORDS], block: &[u8]) -> [u32; STATE_WORDS] {
    let keyed = ROUND
        .iter()
        .zip(schedule(block))
        .map(|(key, word)| key.wrapping_add(word));
    let mixed = keyed.fold(state, round);
    let mut next = state;
    next.iter_mut()
        .zip(mixed)
        .for_each(|(word, add)| *word = word.wrapping_add(add));
    next
}

fn sha256_hex(message: &[u8]) -> String {
    let bytes = padded(message);
    let (blocks, _) = bytes.as_chunks::<BLOCK_BYTES>();
    let state = blocks
        .iter()
        .fold(INITIAL, |state, block| compressed(state, block));
    state.iter().map(|word| format!("{word:08x}")).collect()
}

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURES_FROM_CRATE)
}

/// Every manifest line as the digest it records and the path it records it for.
fn recorded() -> io::Result<Vec<(String, String)>> {
    let text = fs::read_to_string(fixtures().join(MANIFEST_NAME))?;
    let lines = text.lines().filter_map(|line| line.split_once(DIGEST_GAP));
    Ok(lines
        .map(|(digest, path)| (digest.to_string(), path.to_string()))
        .collect())
}

fn entries(dir: &Path) -> Vec<PathBuf> {
    let read = fs::read_dir(dir).into_iter().flatten().flatten();
    read.map(|entry| entry.path()).collect()
}

fn manifest_path(file: &Path) -> Option<String> {
    let relative = file.strip_prefix(fixtures()).ok()?.to_string_lossy();
    Some(relative.replace(WINDOWS_SEPARATOR, MANIFEST_SEPARATOR))
}

/// Every file under the fixtures root, as the manifest would spell its path.
fn fixture_files() -> Vec<String> {
    let mut pending = vec![fixtures()];
    let mut found = Vec::new();
    while let Some(dir) = pending.pop() {
        let (dirs, files): (Vec<PathBuf>, Vec<PathBuf>) =
            entries(&dir).into_iter().partition(|path| path.is_dir());
        pending.extend(dirs);
        found.extend(files.iter().filter_map(|file| manifest_path(file)));
    }
    found
}

// contract: PRE-5
#[test]
fn fixtures_manifest_digest_matches_the_standard() {
    let digest = sha256_hex(KNOWN_MESSAGE);
    assert_eq!(
        digest, KNOWN_DIGEST,
        "the digest agrees with the standard's own example"
    );
}

// contract: PRE-6
#[test]
fn fixtures_manifest_matches() -> io::Result<()> {
    for (recorded, path) in recorded()? {
        let actual = sha256_hex(&fs::read(fixtures().join(&path))?);
        assert_eq!(recorded, actual, "{path} differs from its recorded digest");
    }
    Ok(())
}

// contract: PRE-7
#[test]
fn fixtures_manifest_lists_every_fixture_file() -> io::Result<()> {
    let listed: Vec<String> = recorded()?.into_iter().map(|(_, path)| path).collect();
    let mut unlisted = fixture_files();
    unlisted.retain(|path| path != MANIFEST_NAME && !listed.contains(path));
    assert!(
        unlisted.is_empty(),
        "fixture files the manifest does not pin: {unlisted:?}"
    );
    Ok(())
}
