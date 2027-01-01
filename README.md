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
  <a href="#use-cases">Use cases</a> ·
  <a href="#how-it-behaves">How it behaves</a> ·
  <a href="#what-is-proven-and-where">What is proven</a>
</p>

---

**bamboozle** is a small command-line assistant for people who print with
Bambu Lab printers. It takes the repetitive jobs in the Bambu ecosystem and
does them for you, the way the vendors meant them to be done: with the
materials they publish, in the places their software already looks.

It grows one use case at a time. The first is
[importing vendor filament profiles](#import-vendor-filament-profiles).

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

Or build it yourself: `cargo install --path crates/bamboozle-cli`.

</details>

## Use cases

Each use case is one tedious job, done for you. More use cases will follow.

### Import vendor filament profiles

Filament makers publish a tuned profile for each of their filaments and each
printer. `bamboozle` lists the ones made for the printers you choose, and
installs the ones you select as **custom filaments** in Bambu Studio, each
carrying the maker's own values.

It opens on **Home**. <kbd>→</kbd> goes one level in and <kbd>←</kbd> one level
back. The second row always says where you are:

```
Home › Filaments › Import › Polymaker
```

| Place | What is there |
|---|---|
| **Home** | the areas: Filaments, Printers, History |
| **Filaments** | Import new ones, or see what is Installed |
| **Import** | the makers; then a maker's filaments; then a filament's nozzle sizes |
| **Installed** | what `bamboozle` added, and where you remove it |
| **Printers** | every Bambu Lab printer, and which ones you want filaments for |
| **History** | what earlier runs did |

Tick what you want with <kbd>space</kbd> and press <kbd>enter</kbd> to review it.
**Nothing is written before you agree there.** The work then shows one bar for
all of it and a line for each filament, and the same lines stay as the result.

| Maker | How its profiles arrive |
|---|---|
| Polymaker | by themselves, from Polymaker's preset site; when it cannot be reached, from the last list `bamboozle` had or the copy that comes with it |
| eSUN | by themselves, from the [Open Filament Database](https://openfilamentdatabase.org); when it cannot be reached, from the last list `bamboozle` had or the copy that comes with it. eSUN's own file is used instead if you download it |

A maker's page says how old its list is, and calls it a copy when it was not
just fetched.

Close Bambu Studio, then:

```sh
bamboozle
```

#### Choose your printers

The printers set up in Bambu Studio are ticked from the start, so most people
have nothing to do here. **Printers** lists every other Bambu Lab printer too.
Tick one with <kbd>space</kbd> and filaments are offered for it from then on;
take a tick away and they no longer are. `bamboozle` remembers the choice.

Bambu Studio shows a filament only for printers it is set up with. What you
install for another one appears there once you add that printer in Studio.

#### Import from Polymaker

Nothing to download first. Open **Filaments**, **Import**, then **Polymaker**.
Find a filament, tick it, press <kbd>enter</kbd> to read what will be done, and
<kbd>enter</kbd> again to do it.

<p align="center">
  <img src="assets/demo-filament-import.webp" alt="In a terminal, bamboozle goes from Home through Filaments and Import to Polymaker. PolyTerra PLA is found by typing, ticked and reviewed, and installed for each nozzle size. Bambu Studio then lists it under Custom." width="100%">
</p>

#### Choose nozzle sizes

A filament is listed once, for all the printers you chose, and its row says how
many nozzle sizes it comes in. Ticking it takes every size. To take only some,
press <kbd>→</kbd> on it: its sizes are listed there, under each printer when
you have several.

Makers often publish one size alone, usually 0.4 mm. For your other sizes
`bamboozle` adapts the maker's nearest one: it keeps the maker's values and puts
them on Bambu Studio's generic preset for that nozzle. On a nozzle finer than the
maker published for, the flow limit is the generic preset's. Such a size is marked
**adapted**: it is a starting point, which the maker did not tune. Filaments with
fibres or particles are not offered for a finer nozzle, which they could clog.

<p align="center">
  <img src="assets/demo-nozzle-sizes.webp" alt="PolyTerra PLA is opened into its four nozzle sizes, three of them marked adapted. 0.4 and 0.6 mm are ticked, reviewed and installed." width="100%">
</p>

#### Import from eSUN

Nothing to download first here either. Open **Filaments**, **Import**, **eSUN**,
and select what you want.

eSUN's terms do not allow a program to fetch its files, or `bamboozle` to pass
them on. So the filaments come from the
[Open Filament Database](https://openfilamentdatabase.org), which gathers what
makers publish and shares it under the MIT licence. Such a preset has eSUN's
temperatures and density, and its fan speeds where they are known. Everything
else, such as flow and pressure advance, is Bambu Studio's generic preset for your
printer. It is a correct starting point, not a tuned profile.

**To get eSUN's own tuned profiles,** download the **Bambu Lab** package,
`Bambu_Lab.zip`, from
[eSUN's parameter page](https://www.esun3d.com/parameters-download).
`bamboozle` finds it in your Downloads folder, uses it from then on and keeps it.

<p align="center">
  <img src="assets/demo-esun-import.webp" alt="In a terminal, bamboozle goes from Home through Filaments and Import to eSUN. eSUN PETG Matte is found by typing, ticked and reviewed, and installed for each nozzle size. Bambu Studio then lists it under Custom." width="100%">
</p>

#### Take filaments out again

Open **Filaments**, **Installed**, tick the ones to take out, and agree. It lists
only what `bamboozle` added; filaments you made yourself are not there.

<p align="center">
  <img src="assets/demo-remove-filaments.webp" alt="Installed lists two filaments. One is ticked, reviewed and removed, and the other stays." width="100%">
</p>

#### Bring a file you downloaded

A maker's own file that you downloaded, such as eSUN's, is read from your
Downloads folder. If you keep the file somewhere else, name the folder, and
<kbd>enter</kbd> on that maker looks there:

```sh
bamboozle --downloads ~/from-esun
```

<p align="center">
  <img src="assets/demo-bring-a-file.webp" alt="Beside eSUN, bamboozle names eSUN's package, its page and the folder given on the command line, then lists eSUN's filaments from it and installs one for each nozzle size." width="100%">
</p>

#### See what it would do

A dry run goes through every step and writes nothing to Bambu Studio's
folder. Every screen says so.

```sh
bamboozle --dry-run
```

<p align="center">
  <img src="assets/demo-dry-run.webp" alt="The same steps under a heading that says dry run, nothing is written. The result says what would be done." width="100%">
</p>

<p align="center"><sub>
All six films were recorded at their real speed on Ubuntu 24.04 with Bambu
Studio 02.09.02.65, set up for a Bambu Lab H2C and not signed in. Studio's own
start-up is cut. The record each filmed run wrote is in
<a href="docs/demo">docs/demo</a>.
</sub></p>

#### The keys

| Key | Does |
|---|---|
| <kbd>↑</kbd> <kbd>↓</kbd> | move in the list |
| <kbd>→</kbd> <kbd>←</kbd> | go one level in, or one level back |
| <kbd>space</kbd> | tick the row under the cursor, or take its tick away |
| <kbd>enter</kbd> | act: open the area, review what is ticked, start the work; when something failed, try again |
| <kbd>esc</kbd> | go one level back; during the work, stop after the change in progress |
| <kbd>/</kbd> | find by typing; <kbd>enter</kbd> keeps the matches, <kbd>esc</kbd> brings the whole list back |
| <kbd>d</kbd> | at the result, show every step that was taken |
| <kbd>?</kbd> | list the keys of the page you are on |
| <kbd>q</kbd> | leave |

The last row of every page names the keys that do something there.

Open Bambu Studio again. The filaments you selected are in its filament list
under **Custom**.

#### What you get: a custom filament

A filament `bamboozle` installs is a standalone custom filament, the same
kind Bambu Studio makes when you create one by hand:

- **The maker's own values.** Nozzle and bed temperatures, flow ratio,
  volumetric speed, pressure advance, density, cooling: every setting the
  maker published, resolved the way Studio resolves it. For eSUN without its own
  file, the temperatures, density and fan, over Studio's generic preset.
- **The maker's name on it,** so it is told apart from "Generic PLA".
- **One per printer and nozzle,** named
  `<maker> <filament> @<printer> <nozzle> nozzle`, so the right one is offered
  for the printer you have selected.

#### By hand, and with bamboozle

| | By hand | With bamboozle |
|---|---|---|
| Find the profiles | Open each maker's site, choose your slicer and your printer, find each filament | One list for each maker, for the printers you already have |
| Get them | Download each one | They are fetched for you |
| Put them in Studio | File → Import → Import Configs, for each file | Press <kbd>enter</kbd> |
| Change your mind | Find each preset in Studio and delete it | Open Installed, select it, and agree |

## How it behaves

`bamboozle` automates; it does not hack. It does what you could do by hand,
with the materials the makers publish for exactly this purpose.

**As the makers intended**

- The profiles come **from the maker's own site**, or from a public database that
  may be shared, and the page of each maker says which. Only when that site
  cannot be reached does `bamboozle` use a copy, and it says so.
- It saves a filament **where and how Bambu Studio keeps custom filaments**,
  in Studio's own folder and Studio's own format.
- It writes **only while Bambu Studio is closed**, and asks you to close it
  otherwise, so it never changes a file Studio is using.
- It does **not** patch or modify Bambu Studio, talk to your printer, touch
  firmware, or call any cloud service. Syncing is left to Studio.
- It removes **only what it installed**, from its own record, and only when
  you ask. Filaments you made yourself are never touched.
- Every run writes a record of what it read, fetched and wrote, one line for
  each step, and says where that file is.

**Your privacy**

- No account, no sign-in, no telemetry, no analytics.
- It contacts two sites: `presets.polymaker.com`, for Polymaker's list and the
  profiles you select, and `api.openfilamentdatabase.org`, for eSUN's filaments.
  It sends nothing about you or your printers.
- It reads the list of printers in Bambu Studio's settings, Studio's profile
  folders, and the package you downloaded. All of it stays on your computer.

**Licences**

- `bamboozle` is MIT-licensed.
- Polymaker publishes its presets under the MIT licence, and `bamboozle` carries
  a dated copy of them with that licence. eSUN's terms do not allow its files to
  be reproduced, so `bamboozle` neither carries nor fetches them, and uses the
  Open Filament Database (MIT) instead, unless you download
  eSUN's file yourself.
- `bamboozle` is an independent project, not affiliated with Bambu Lab,
  Polymaker or eSUN. See [NOTICE.md](NOTICE.md) for what comes from where.

## Flags

With no flags, in a terminal, the guided screen opens. In a pipe, or with
`--plain`, each step is one line and nothing waits for a key:

```sh
bamboozle --plain --add "PolyTerra PLA" --nozzle 0.4 --yes
```

| Flag | Does |
|---|---|
| `--plain` | plain lines in place of the guided screen |
| `--add <filament>` | in plain lines, install this filament; may be given more than once |
| `--remove <filament>` | in plain lines, remove this filament; may be given more than once |
| `--printer <printer>` | in plain lines, act only on filaments for this printer, which may be any Bambu Lab printer |
| `--nozzle <size>` | in plain lines, install for this nozzle size |
| `--yes` | in plain lines, go ahead; without it the plan is printed and nothing is written |
| `--dry-run` | go through every step and write nothing to Studio's folder |
| `--downloads <folder>` | look for the package you downloaded here, not in your Downloads folder |
| `--studio-dir <folder>` | use this Bambu Studio data folder, not your own |
| `--catalogue-dir <folder>` | read Polymaker's list and profiles from this folder, not from its site |
| `--vendor <maker>` | accepted, but has no effect yet |
| `--help`, `--version` | name every flag; print the version |

It exits with 0 when everything planned was done, 1 when something failed, 2
when Bambu Studio was open, and 3 when it did not understand a flag.

## What is proven, and where

This project says only what it has seen.

- **The guided screen, on Linux with real Bambu Studio 02.09.02.65.** On
  Ubuntu 24.04, set up for the H2C, it installed filaments from Polymaker and
  from eSUN, and Studio listed them under Custom. That is what the films show.
  Studio was not signed in, so nothing is known there about syncing. Nothing
  was sliced or printed with them.
- **Not yet seen for the guided screen:** real Bambu Studio on macOS or on
  Windows. The automated tests
  pass on macOS and on Linux.
- **Earlier versions, macOS, same Studio version.** 0.3.0 installed
  Polymaker's PolyLite PLA for the H2C, and Studio listed it with the
  published values. A bundle import survived a restart and a cloud sync.
- **Earlier versions, a real printer.** On an idle H2C, a filament slot set
  to an installed filament read back by that filament's name and temperature
  range. Not yet seen: a print made with it.
- **Earlier versions, Windows 11, same Studio version.** 0.1.0 and 0.2.0
  found Studio's folder, imported, verified, and refused while Studio was
  open.
- **Good to know.** If Bambu Studio has never been started it has no profiles
  in its data folder yet: start it once.
- **Good to know.** On the Linux machine the films were made on, Bambu Studio
  often crashed while starting, with these filaments and without them. The
  [acceptance record](docs/acceptance/guided-screen.md) has the counts.

[docs/LESSONS.md](docs/LESSONS.md) records what was learned along the way.

## Licence

[MIT](LICENSE). Vendor profiles belong to their vendors.
