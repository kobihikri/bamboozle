---
name: zip
description: How this repository reads a vendor .bbsflmt bundle with the zip crate — the pinned version and features, the one module allowed to call it, and the rules for archives nobody here wrote. Use before touching crates/bamboozle-preset/src/bundle*.rs or the zip dependency.
---
# zip — reading a vendor bundle

A `.bbsflmt` bundle is a plain zip of JSON presets. This repository only READS zips, and only
from memory: the bytes are handed in, nothing is extracted to disk.

**Pinned:** `zip` 9.10.1 (MSRV 1.89; this workspace pins 1.95), `default-features = false`,
`features = ["deflate-flate2-zlib-rs"]`.

## Rules

1. **Deflate only, defaults off.** The default set enables nine features — AES, bzip2, deflate64,
   LZMA, PPMd, xz, zstd and time among them. A bundle uses stored or deflated entries, so every
   default is turned off and `deflate-flate2-zlib-rs` alone is enabled. `deflate-zopfli` is never
   enabled alone: without a `flate2` back-end it compresses and cannot decompress.
2. **Open from memory.** `ZipArchive::new` takes a `Read + Seek`; wrap the bytes in
   `std::io::Cursor`. It reads the central directory and ignores local file headers.
3. **An entry's name is data, never a path.** `ZipFile::name()` "may contain an absolute path"
   or break out of the current directory. This repository never joins an entry name onto a
   path: the name is used to tell `bundle_structure.json` from a preset and to name a refusal,
   and a preset's file name on disk comes from the preset's own content.
4. **Bound what is read.** `ZipFile::size()` is the DECLARED uncompressed size, and the docs do
   not promise it is checked against the bytes that come out. Read an entry through
   `Read::take` with a ceiling and refuse an entry whose declared size is above it.
5. **Refuse by name.** `ZipError` is `#[non_exhaustive]`: match the variants that matter and
   keep a catch-all. Every refusal names the entry and the cause.

## What goes wrong

- Enabling `deflate` (the umbrella feature) pulls in zopfli as well; the back-end it names is
  "unspecified" and "may change in future versions".
- `mangled_name()` "will easily misrepresent trivial paths"; `enclosed_name()` is the safe one
  for extraction — and this repository does not extract at all.
- Overlapping entries let a small archive expand without bound; the ceiling in rule 4 is the
  guard, not the declared sizes.

## The seam

`zip::` is called only from `crates/bamboozle-preset/src/bundle*.rs`, behind the `BundleReader` port.
`scripts/check-zip.sh` fails when a manifest enables the crate's defaults or a file outside the
seam names `zip::`.

## Not established by the sources read

Whether the `zlib-rs` back-end is pure Rust on every platform this tool ships for, and which
`ZipError` variant `ZipArchive::new` answers for bytes that are no zip. The first is settled by
the release build on each platform; the second by the fixture that hands it plain text.

## Sources

- https://docs.rs/zip/9.10.1/zip/ — version, MSRV, feature descriptions, format table
- https://docs.rs/crate/zip/9.10.1/features — the feature flags and the default set
- https://docs.rs/zip/9.10.1/zip/read/struct.ZipArchive.html — `new`, `len`, `by_index`, `by_name`, `file_names`, `has_overlapping_files`
- https://docs.rs/zip/9.10.1/zip/read/struct.ZipFile.html — `name`, `enclosed_name`, `mangled_name`, `size`, `impl Read`
- https://docs.rs/zip/9.10.1/zip/result/enum.ZipError.html — the error variants
