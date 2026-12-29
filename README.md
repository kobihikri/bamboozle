# bamboozle

A command-line assistant for Bambu Studio. Its first job: take a filament
profile a vendor publishes and install it in Bambu Studio as a custom filament
that Studio keeps across a restart and a cloud sync.

Bambu Studio's own "Import Configs" stores a vendor profile as a preset that
inherits from a system preset. `bamboozle` writes a standalone custom filament
instead: every setting resolved the way Studio resolves it, one filament for
each printer the profile is for, named `<vendor> <material> @<printer preset>`.

## Install

Download the package for your platform from this repository's Releases page,
unpack it, and run `bamboozle` from a terminal.

| Platform | Package |
|---|---|
| macOS, Apple silicon | `bamboozle-<version>-aarch64-apple-darwin.tar.gz` |
| macOS, Intel | `bamboozle-<version>-x86_64-apple-darwin.tar.gz` |
| Windows | `bamboozle-<version>-x86_64-pc-windows-msvc.zip` |
| Linux | `bamboozle-<version>-x86_64-unknown-linux-gnu.tar.gz` |

**The packages are not code-signed.** macOS will refuse to open a downloaded
copy until you clear its quarantine mark, `xattr -d com.apple.quarantine
./bamboozle`, and Windows may show a SmartScreen warning you have to accept.
If you would rather not, build from source: `cargo install --path crates/bfi-cli`.

## Use

```
bamboozle import filament <bundle>.bbsflmt [--dry-run] [--replace] [--restart]
bamboozle verify filament <bundle>.bbsflmt [--synced]
bamboozle catalogue list --catalogue-dir <dir>
bamboozle --version
```

- `import` installs the filaments of a vendor bundle. `--dry-run` prints what
  it would write and writes nothing. Studio reads presets only when it starts,
  so the import refuses while Studio is running; `--restart` lets it quit
  Studio first and reopen it afterwards.
- `verify` checks that what an import wrote still stands as written.
  `--synced` also demands that Studio's cloud has taken it.
- `catalogue list` shows what a vendor's catalogue offers for the printers set
  up in your Studio, as a checkbox list with the filaments this tool installed
  ticked.

`--studio-dir <dir>` points any of these at a Studio data folder other than
your own.

## What is proven, and where

- **macOS:** the import was run against a real Bambu Studio 02.09.02.65 and
  the filament survived a restart and a cloud sync.
- **Windows and Linux:** the command builds and its tests run there in the
  release workflow. The check that Studio is closed, and `--restart`, exist
  for macOS only so far; on Windows and Linux close Studio yourself before an
  import.
- **Catalogue:** listing works from a folder laid out like Polymaker's preset
  site. Installing and removing by ticking, and fetching the catalogue from the
  site itself, are built as parts and not yet joined into the command.

## Licence

MIT. Vendor profiles belong to their vendors; this tool ships none of them
beyond the test fixtures.
