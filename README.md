# bamboozle

A command-line assistant for Bambu Studio. Its first job: take a filament
profile a vendor publishes and install it in Bambu Studio as a custom filament
that Studio keeps across a restart and a cloud sync.

Bambu Studio's own "Import Configs" stores a vendor profile as a preset that
inherits from a system preset. `bamboozle` writes a standalone custom filament
instead: every setting resolved the way Studio resolves it, one filament for
each printer the profile is for, named `<vendor> <material> @<printer preset>`.

## Install

One command, in a terminal.

macOS and Linux:

```
curl -fsSL https://raw.githubusercontent.com/kobihikri/bamboozle/main/install.sh | sh
```

Windows (PowerShell):

```
irm https://raw.githubusercontent.com/kobihikri/bamboozle/main/install.ps1 | iex
```

Each fetches the newest release for your platform and puts `bamboozle` in a
folder of your own (`~/.local/bin`, or `%LOCALAPPDATA%\bamboozle` on Windows,
which it adds to your PATH). Then run `bamboozle`.

Or download a package yourself from this repository's Releases page and
unpack it:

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

Close Bambu Studio, then:

```
bamboozle
```

A checkbox screen opens with every filament Polymaker publishes for the
printers set up in your Bambu Studio, one row per filament, its nozzle sizes
beside it with 0.4 already on.

| Key | Does |
|---|---|
| up, down | move between filaments |
| left, right | move to a filament's nozzle sizes |
| space | tick or untick the box under the cursor |
| enter | apply: install what is newly ticked, remove what you unticked |
| q, Esc | leave, changing nothing |

Open Bambu Studio again and the filaments are in its filament list. Run
`bamboozle` again to untick one and it is removed.

The other commands:

```
bamboozle import filament <bundle>.bbsflmt [--dry-run] [--replace] [--restart]
bamboozle verify filament <bundle>.bbsflmt [--synced]
bamboozle catalogue list
bamboozle catalogue choose
bamboozle --version
```

- `import` installs the filaments of a vendor bundle. `--dry-run` prints what
  it would write and writes nothing. Studio reads presets only when it starts,
  so the import refuses while Studio is running; `--restart` lets it quit
  Studio first and reopen it afterwards.
- `verify` checks that what an import wrote still stands as written.
  `--synced` also demands that Studio's cloud has taken it.
- `catalogue list` fetches Polymaker's catalogue and shows what it offers for
  the printers set up in your Studio, as a checkbox list with the filaments
  this tool installed ticked.
- `catalogue choose` is what plain `bamboozle` runs. Where there is no
  terminal (a pipe, a script) it prints the list and reads row numbers
  instead, then an empty line to apply. Only filaments this tool installed
  are ever removed; it keeps its own record of them. A filament that cannot
  be installed is named and the rest are still installed.
  `--catalogue-url <url>` reads another site and `--catalogue-dir <dir>` a
  folder laid out the same way.

`--studio-dir <dir>` points any of these at a Studio data folder other than
your own.

## What is proven, and where

- **macOS:** the import was run against a real Bambu Studio 02.09.02.65 and
  the filament survived a restart and a cloud sync.
- **Windows:** the released 0.1.0 package was downloaded onto a Windows 11
  machine with Bambu Studio 02.09.02.65 installed. It found Studio's data
  folder by itself, imported the test bundle, and its own `verify` passed,
  before and after Studio was started. Not yet seen: the filament in Studio's
  own list there, and a cloud sync.
  The released 0.2.0 package, on the same machine: it refused an import
  while Studio was open; and against a scratch folder holding that Studio's
  system profiles it listed Polymaker's catalogue for the H2C, installed one
  filament from the site and removed it again.
- **Linux:** the command builds and its tests pass in the release workflow.
  It has not been run against a Studio there.
- **Windows and Linux:** from release 0.2.0 an import refuses while Studio
  runs, as on macOS; `--restart` exists for macOS only, so close Studio
  yourself. Release 0.1.0 does not notice a running Studio there. If
  Studio has never been started, it has no system profiles in its data folder
  yet: start it once, or pass `--system-dir` with the `resources/profiles`
  folder of its installation.
- **Catalogue:** on macOS, `catalogue choose` fetched one filament from
  Polymaker's site, installed it into a scratch Studio folder and removed it
  again. It has not yet been run against a real Studio folder, so what Studio
  and its cloud make of a filament installed or removed this way is not known.
  The catalogue commands arrive with release 0.2.0.

## Licence

MIT. Vendor profiles belong to their vendors; this tool ships none of them
beyond the test fixtures.
