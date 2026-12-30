<p align="center">
  <img src="assets/banner.svg" alt="bamboozle: the tedious parts of Bambu Studio, done for you" width="100%">
</p>

<p align="center">
  <a href="https://github.com/kobihikri/bamboozle/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/kobihikri/bamboozle?color=3fb950&label=release"></a>
  <a href="LICENSE"><img alt="MIT licence" src="https://img.shields.io/badge/licence-MIT-3fb950"></a>
  <img alt="macOS, Windows, Linux" src="https://img.shields.io/badge/runs%20on-macOS%20%C2%B7%20Windows%20%C2%B7%20Linux-30363d">
  <img alt="No telemetry" src="https://img.shields.io/badge/telemetry-none-30363d">
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#use">Use</a> ·
  <a href="#the-tedious-way-and-the-fast-way">Why</a> ·
  <a href="#how-it-behaves">How it behaves</a> ·
  <a href="#what-is-proven-and-where">What is proven</a>
</p>

---

**bamboozle** is a small command-line assistant for people who print with
Bambu Lab printers. It takes the repetitive jobs in the Bambu ecosystem and
does them for you, the way the vendors meant them to be done: with the
materials they publish, in the places their software already looks.

Its first job is filament profiles. Polymaker publishes a tuned profile for
each of its filaments and each printer. `bamboozle` lists them for the
printers you own, and installs the ones you tick as **real custom filaments**
in Bambu Studio, each carrying the vendor's own values.

<p align="center">
  <img src="assets/demo-fast.gif" alt="Install bamboozle, run it, tick PolyLite PLA, press enter, and Bambu Studio lists it as a custom filament with Polymaker's values" width="100%">
</p>

## Install

One command, in a terminal.

**macOS and Linux**

```sh
curl -fsSL https://raw.githubusercontent.com/kobihikri/bamboozle/main/install.sh | sh
```

**Windows (PowerShell)**

```powershell
irm https://raw.githubusercontent.com/kobihikri/bamboozle/main/install.ps1 | iex
```

Each fetches the newest release for your platform and puts `bamboozle` in a
folder of your own: `~/.local/bin`, or `%LOCALAPPDATA%\bamboozle` on Windows,
which it adds to your PATH.

<details>
<summary>Other ways to install</summary>

Download a package from the [Releases page](https://github.com/kobihikri/bamboozle/releases)
and unpack it:

| Platform | Package |
|---|---|
| macOS, Apple silicon | `bamboozle-<version>-aarch64-apple-darwin.tar.gz` |
| macOS, Intel | `bamboozle-<version>-x86_64-apple-darwin.tar.gz` |
| Windows | `bamboozle-<version>-x86_64-pc-windows-msvc.zip` |
| Linux | `bamboozle-<version>-x86_64-unknown-linux-gnu.tar.gz` |

**The packages are not code-signed.** macOS will refuse to open a downloaded
copy until you clear its quarantine mark, `xattr -d com.apple.quarantine
./bamboozle`, and Windows may show a SmartScreen warning you have to accept.

Or build it yourself: `cargo install --path crates/bfi-cli`.

</details>

## Use

Close Bambu Studio, then:

```sh
bamboozle
```

A checkbox screen opens with every filament Polymaker publishes for the
printers set up in your Bambu Studio. Each row is one filament on one
printer, with its nozzle sizes beside it and 0.4 already on.

| Key | Does |
|---|---|
| <kbd>↑</kbd> <kbd>↓</kbd> | move between filaments |
| <kbd>←</kbd> <kbd>→</kbd> | move to a filament's nozzle sizes |
| <kbd>space</kbd> | tick or untick the box under the cursor |
| <kbd>enter</kbd> | apply: install what is newly ticked, remove what you unticked |
| <kbd>q</kbd> <kbd>esc</kbd> | leave, changing nothing |

Open Bambu Studio again. The filaments you ticked are in its filament list
under **Custom**, ready to slice with and to assign to a printer slot. Run
`bamboozle` again and untick one to remove it.

### What you get: a real custom filament

A filament `bamboozle` installs is not a shortcut to a generic profile. It is
a standalone custom filament, the same kind Bambu Studio makes when you
create one by hand:

- **The vendor's own values.** Nozzle and bed temperatures, flow ratio,
  volumetric speed, pressure advance, density, cooling: every setting the
  vendor published, resolved the way Studio resolves it.
- **The vendor's name on it.** Studio shows the vendor as Polymaker and the
  filament by its real name, so a printer slot set to it is named by the
  filament and not by "Generic PLA".
- **One per printer and nozzle,** named `<filament> @<printer preset>`, so
  the right one is offered for the printer you have selected.
- **Kept by Studio.** It survives a restart, and Studio syncs it to your
  account like any filament you made yourself.

## The tedious way and the fast way

| | The tedious way | The fast way |
|---|---|---|
| Find the profile | Open the vendor's preset site, pick the filament, the printer and the slicer | `bamboozle` lists them for the printers you already have |
| Get it | Download a file for each filament and each printer | Tick a box |
| Put it in Studio | File → Import → Import Configs, choose the file, once per file | Press <kbd>enter</kbd> |
| What you end up with | A preset that leans on a system preset | A standalone custom filament with the vendor's values |
| Change your mind | Find each preset in Studio and delete it | Untick the box |

## How it behaves

`bamboozle` automates; it does not hack. It does what you could do by hand,
with the materials the vendors publish for exactly this purpose.

**As the vendors intended**

- It reads the profiles **from the vendor's own published preset site**, the
  same files that site offers you to download.
- It saves a filament **where and how Bambu Studio keeps custom filaments**,
  in Studio's own folder and Studio's own format.
- It writes **only while Bambu Studio is closed**, and refuses otherwise, so
  it never changes a file Studio is using.
- It does **not** patch or modify Bambu Studio, talk to your printer, touch
  firmware, or call any cloud service. Syncing is left to Studio.
- It removes **only what it installed**, from its own record. Filaments you
  made yourself are never touched.

**Your privacy**

- No account, no sign-in, no telemetry, no analytics.
- The only thing it fetches is the vendor's public catalogue and the profiles
  you tick. Nothing about you or your printers is sent anywhere.
- It reads two things on your computer: the list of printers in Bambu
  Studio's settings, and Studio's profile folders. Both stay on your computer.

**Licences**

- `bamboozle` is MIT-licensed and ships no vendor profiles. Profiles are
  fetched from the vendor when you ask, onto your own computer.
- Polymaker publishes its presets under the MIT licence.
- `bamboozle` is an independent project, not affiliated with Bambu Lab or
  Polymaker. See [NOTICE.md](NOTICE.md) for what comes from where.

## Other commands

```
bamboozle import filament <bundle>.bbsflmt [--dry-run] [--replace] [--restart]
bamboozle verify filament <bundle>.bbsflmt [--synced]
bamboozle catalogue list
bamboozle catalogue choose
bamboozle --version
```

- `import` installs the filaments of a vendor bundle file. `--dry-run` prints
  what it would write and writes nothing. `--restart` (macOS) quits Studio
  first and reopens it afterwards.
- `verify` checks that what an import wrote still stands as written.
  `--synced` also demands that Studio's cloud has taken it.
- `catalogue list` prints what the catalogue offers for your printers, with
  the filaments this tool installed ticked.
- `catalogue choose` is what plain `bamboozle` runs. Where there is no
  terminal (a pipe, a script) it prints the list and reads row numbers
  instead, then an empty line to apply. A filament that cannot be installed
  is named and the rest are still installed.
- `--catalogue-url <url>` reads another site and `--catalogue-dir <dir>` a
  folder laid out the same way. `--studio-dir <dir>` points any command at a
  Studio data folder other than your own.

## What is proven, and where

This project says only what it has seen.

- **macOS, real Bambu Studio 02.09.02.65.** Plain `bamboozle` 0.3.0 installed
  Polymaker's PolyLite PLA for the H2C. Reopened, Studio listed it under
  Custom, with vendor Polymaker and the published values. A bundle import
  survived a restart and a cloud sync.
- **A real printer.** On an idle H2C, a filament slot set to an installed
  filament read back by that filament's name and temperature range. Not yet
  seen: a print made with it.
- **Windows 11, same Studio version.** The released 0.1.0 and 0.2.0 packages
  found Studio's folder, imported, verified, and refused while Studio was
  open. Against a scratch folder holding that Studio's system profiles, 0.2.0
  listed the catalogue, installed one filament and removed it. Not yet seen
  there: the checkbox screen of 0.3.0, and the filament in Studio's own list.
- **Linux.** It builds and its tests pass in the release workflow. It has not
  been run against a Studio there.
- **Good to know.** `--restart` exists for macOS only; elsewhere close Studio
  yourself. If Studio has never been started it has no system profiles in its
  data folder yet: start it once.

[docs/LESSONS.md](docs/LESSONS.md) records what was learned along the way.

## Licence

[MIT](LICENSE). Vendor profiles belong to their vendors.
