# Design: `bamboozle import filament`

One command turns a vendor filament bundle into a Bambu Studio custom filament
that the slicer lists, the cloud keeps, and the printer identifies by its own id:

```
bamboozle import filament <bundle>.bbsflmt
```

The plan that builds this is `docs/filament-import-path/ledger.json`; this page
is the contract the plan's steps are proven against.

## The problem

A vendor bundle (Polymaker's generator at <https://presets.polymaker.com/>) holds
presets that **inherit** a Bambu system preset, e.g. `Generic PLA @BBL H2C 0.4
nozzle`. Bambu Studio imports them, but an inheriting preset is a second-class
filament:

| What Studio does | Where (BambuStudio 02.09.02.62) | Consequence |
|---|---|---|
| A preset with a parent takes the parent's `filament_id`; the file's own id is discarded | `src/libslic3r/Preset.cpp:1530` | The printer is told "Generic PLA" |
| The AMS slot picker lists only presets with no parent | `src/slic3r/GUI/AMSMaterialsSetting.cpp:1982` | The vendor filament cannot be chosen for a slot |
| The slot is sent to the printer as `tray_info_idx = filament_id` and matched back by the same id | `src/slic3r/GUI/DeviceManager.cpp:1853`, `AMSMaterialsSetting.cpp:2034` | Identification stands or falls with the id |

Studio's own "Create custom filament" produces the first-class form: a preset
with no parent, its own id, stored under `user/<uid>/filament/base/`. The tool
produces that same form from the vendor bundle.

## The pipeline

Five stages, each a port in `bfi-preset` so the composition root only wires:

| Stage | Port | Owner crate | What it does |
|---|---|---|---|
| read | `BundleReader` | `bfi-preset` | Unzips the `.bbsflmt`; yields every filament preset, ignoring folder paths and `bundle_structure.json`, as Studio does (`PresetBundle.cpp:1284`–`1300`) |
| resolve | `ProfileLibrary` | `bfi-studio` | Finds the preset's parent chain and `include` templates in Studio's system profiles |
| flatten | `Flattener` | `bfi-preset` | Merges the chain into one explicit preset by Studio's rules |
| identify | `Identity` | `bfi-preset` | Names the preset, derives its id, strips what marks it as a child |
| install | `Installer` | `bfi-studio` | Writes the preset and its `.info` where Studio keeps custom filaments |

`bfi-cli` builds the `bambu` binary and holds no logic of its own.

### Flatten: Studio's merge rules

The flattened preset must equal what Studio itself resolves, so the rules are
Studio's, not invented:

- **Plain keys:** the child's value replaces the parent's; a key the child does
  not mention keeps the parent's value (`PrintConfig.cpp:10830`–`10835`).
- **Per-variant keys:** values are aligned by the names in
  `filament_extruder_variant`, never by position. A child declaring two variants
  over a parent with three writes only the two it names
  (`PrintConfig.cpp:10805`–`10816`).
- **`nil`:** a `nil` slot means "the parent's value for this variant". No `nil`
  may survive for a key the chain defines, because a standalone preset has no
  parent left to answer it (`PresetBundle.cpp:1385`–`1391`).
- **`include`:** template presets named under `include` are merged before the
  child's own values.

The oracle is Studio: `fixtures/golden/<sample>/studio-resolved.json` is captured
from a project Studio saved with the vendor preset selected, and the flattener is
held equal to it.

### Identify: the custom filament's identity

- **Id:** `P` + the first seven hex digits of `md5(<filament name>[@<user id>])`;
  the `@<user id>` part only when a user is logged in. A collision with another
  name retries with `#<attempt>` appended to the hashed text
  (`CreatePresetsDialog.cpp:525`–`543`). Confirmed against an id Studio itself
  generated on the proof machine.
- **Filament name:** the bundle's material name, e.g. `Polymaker HT-PLA Pro`.
- **Preset name:** `<filament name> @<printer>`, one preset per entry of
  `compatible_printers`, all sharing the one id — the AMS picker de-duplicates by
  id and reads the name before ` @` as the alias.
- **Standalone shape:** `inherits` empty, `filament_settings_id` equal to the
  preset name, `from` = `User`, no `setting_id`, no `base_id`, no `include`.

### Install: where and how

- **Where:** `<data dir>/user/<preset_folder>/filament/base/<preset name>.json`
  with a sibling `.info`. `preset_folder` is read from `BambuStudio.conf`;
  `default` when nobody is logged in.
- **New preset:** `.info` carries an empty `setting_id` and empty `sync_info`;
  Studio then creates it in the cloud on its next sync (`GUI_App.cpp:7105`).
- **Replacing a synced preset:** `sync_info = update` and an `updated_time`
  later than the one on disk, or the cloud copy wins and overwrites the file at
  launch. Observed 2026-12-29: a preset stamped with the local clock was
  reverted, because the cloud's timestamps ran about eight hours ahead of it.
- **Atomic, never partial:** written to a temporary file and renamed. Studio
  deletes a user preset it cannot parse (`Preset.cpp:1578`–`1583`), so a
  half-written file is lost work.
- **Studio must not be running:** it reads presets only at launch and may
  rewrite them on sync. The installer refuses while Studio runs; `--restart`
  quits it gracefully and reopens it afterwards.

### Refusals

Every refusal names its cause and exits 1; nothing is written.

| Case | Why it is refused |
|---|---|
| The bundle holds a printer or process preset, or no version | Not a filament bundle |
| The parent is not among Studio's system profiles | Studio would skip the preset too (`PresetBundle.cpp:1396`) |
| A system preset already has the name | Studio refuses the same (`PresetBundle.cpp:1362`) |
| A user preset with a parent already has the name | The vendor bundle was imported the ordinary way; the owner chooses `--replace` |
| A different standalone preset already has the name | Never overwritten silently; `--replace` states the intent |
| Studio is running | See above |

Importing the same bundle twice is a no-op.

## Platforms

The tool runs wherever Bambu Studio does: **macOS, Windows and Linux**. Nothing
in `bfi-preset` knows the operating system — it is pure by construction. Every
platform difference sits in `bfi-studio`, behind a port with one strategy per
platform chosen at the single composition site, never an inline `cfg` branch in
a stage:

| What differs | Port | macOS | Windows | Linux |
|---|---|---|---|---|
| Studio's data directory | `StudioLocation` | `~/Library/Application Support/BambuStudio` | `%APPDATA%\BambuStudio` | `$XDG_CONFIG_HOME/BambuStudio`, else `~/.config/BambuStudio`; the Flatpak build keeps its own under `~/.var/app/` |
| Studio's system profiles | `StudioLocation` | inside the application bundle, mirrored to `<data dir>/system` | beside the executable, mirrored to `<data dir>/system` | under the install prefix or the AppImage mount, mirrored to `<data dir>/system` |
| Whether Studio runs; quit and reopen | `StudioProcess` | by process name; reopened with `open -a` | by image name; reopened from its install path | by process name; reopened from `PATH` or the Flatpak id |
| Replacing a file atomically | `Installer` | rename over the old file | a rename that replaces, since a plain rename refuses an existing target | rename over the old file |

The paths in the table are the expected ones and are not yet proven: the step
that implements each strategy reads the rule from Bambu Studio's source and
cites it here, as the rest of this page does.

Rules that hold on every platform:

- `--studio-dir` and `--system-dir` override discovery, so a portable or
  relocated install is always reachable.
- The mirrored `<data dir>/system` is preferred for the parent chain: it is the
  set Studio itself resolved against, and it is found the same way everywhere.
- A preset name becomes a file name. A name carrying a character one platform
  forbids in file names is refused by name on every platform, so a bundle
  imports the same everywhere or nowhere.
- Paths are built from components, never by joining strings with a separator.
- The gate runs on all three platforms before a release; the `live` phase is
  attested on the machine that has the printer, and names which platform that was.

## Distribution

A user installs the tool by downloading a package from this repository's
releases page; nobody needs a Rust toolchain to use it.

- **One package per platform and architecture:** macOS (Apple silicon and
  Intel), Windows (x86-64) and Linux (x86-64 and arm64). Each is an archive
  holding the single `bambu` executable, the licence and a short README.
- **Self-contained:** the executable needs nothing installed beside it — no
  runtime, no shared library a user would have to find.
- **Verifiable:** every release publishes a SHA-256 for each package, and
  `bamboozle --version` names the release it came from.
- **Built by the release workflow, from a tag:** each package is built on its
  own platform, the gate runs there first, and the release probe unpacks the
  package and runs a dry-run import of the golden bundle before it is published.

Not yet decided, and owned by the step that builds the packages: whether the
macOS executable is signed and notarised, and whether the Windows one is
signed. Unsigned, each platform warns the user on first run.

## The command surface

```
bamboozle import filament <bundle>.bbsflmt [--dry-run] [--replace] [--restart]
                                       [--studio-dir <dir>] [--system-dir <dir>]
                                       [--journal <file>]
bamboozle verify filament <bundle>.bbsflmt [--synced] [--studio-dir <dir>]
                                       [--system-dir <dir>] [--journal <file>]
```

- `--dry-run` prints the plan — parents resolved, id, files — and writes nothing.
- `verify` takes the bundle the import took: it works out again what that
  import would write and holds each preset that stands against it. It exits 1
  when a value the import wrote no longer stands or the file is gone, and,
  with `--synced`, when the cloud assigned no `setting_id`. Keys Studio added
  to the file are not held against it. Nothing is stored between the two
  commands.
- Exit codes: 0 done, 1 refused or verification failed, 2 usage.

Every decision — parent chosen, id derived, file written, refusal — is one row
of a JSON-lines journal through a single injected logging port. The journal is
the file `--journal` names; without the flag none is kept.

As built so far, the command checks that Studio is closed before it writes the
folder Studio on this system reads, and `--restart` quits and reopens Studio
around the write. `--skip-running-check` writes without asking. The check asks
the macOS way only, so on Windows and Linux it does not yet see a running Studio.

## What "all the way" means, and its limits

| Promise | How it is proven |
|---|---|
| Listed in the slicer with the vendor's values | `verify` after a real Studio launch (ledger phase `live`) |
| Kept by cloud sync | `verify` sees a `setting_id` and unchanged values |
| Selectable for an AMS slot and recognised afterwards | Owner-attested on the H2C (ledger phase `live`) |

- **One bundle, its printers.** A bundle is tuned for the printers it names. The
  tool imports for exactly those; it never copies one printer's tuning onto
  another. Import each printer's bundle; presets of one material share one id.
- **The printer decides about custom filaments.** Studio's bundled H2C
  definition says `support_user_preset: false` and lets the printer's firmware
  override it at runtime (`DeviceManager.cpp:4879`). If the firmware says no,
  the slicer half still works and the plan records the ruling.
- **Choosing the slot's filament stays manual.** Third-party spools carry no
  Bambu tag, so nothing can detect them.

## Golden sample

`fixtures/golden/polymaker-ht-pla-pro-h2c/` — Polymaker HT-PLA Pro for the H2C:

| File | What it is |
|---|---|
| `source.json` | The preset as Polymaker's generator serves it (fetched 2026-12-29) |
| `Polymaker-HT-PLA-Pro.bbsflmt` | The bundle assembled as the generator's own script assembles it: the preset renamed `<material> @<printer>` under `Polymaker/`, plus `bundle_structure.json` |
| `studio-resolved.json` | The oracle, captured from Studio by the ledger step `oracle-captured-from-studio` |

`fixtures/studio-system/` holds the six system profiles the sample's parent chain
needs, copied from Bambu Studio 02.09.02.65 (profile set 02.09.00.93). They are
Bambu Lab's files, published under AGPL-3.0 with Bambu Studio; the vendor preset
is Polymaker's. Both are test data here and are not redistributed as this
project's own.

## Dependencies

| Crate | For | Why this one |
|---|---|---|
| `serde_json` with `preserve_order` | Presets | Key order is kept so a written preset diffs cleanly against Studio's |
| `zip` (deflate only) | Reading bundles | The format is a plain zip |
| `md-5` | The filament id | The id rule is an MD5 prefix |

No async runtime, no network, no GUI automation: the tool reads files and writes
files.

## Catalogue: choosing vendor profiles (required, not yet planned)

Stated by the owner on 2026-12-29. Nothing below is built, and no ledger step covers it yet.

- **List.** The tool lists the filament profiles Polymaker offers, so the user sees what can be installed.
- **Choose by checkbox.** Each listed profile has a checkbox. Checking it installs the profile into Bambu Studio as a standalone custom filament; unchecking it removes from Bambu Studio what the tool installed for it.
- **Printers.** The tool reads which printers are configured in Bambu Studio. The user chooses which profiles to offer and for which of those printers; a profile is installed once per chosen printer.

What this adds to the pipeline above: a catalogue source in front of the bundle reader, a record of what the tool itself installed (so that unchecking removes only that), a reader of Studio's configured printers, and an interactive surface. Removal is a write to Studio's folder and falls under the same guards as an import: Studio closed, nothing of the user's own overwritten or deleted.

Decided by the owner on 2026-12-29:

- **Surface:** a keyboard-driven checkbox list in the terminal; no window and no browser page.
- **Source:** the catalogue is fetched from Polymaker when the tool runs; no snapshot ships with a release, so listing needs a network connection.
- **Vendors:** Polymaker only for now, behind a catalogue port so that another vendor is a new strategy and not a rework.
- **Profile names:** exactly the name Studio gives a custom filament, `<vendor> <material> @<printer preset name>`, with no marker of the tool in it. The tool recognises its own installs by a record it keeps of what it installed, never by the name alone, so that unchecking never removes a filament the user made by hand.
- **What the tool is:** an assistant for Bambu Studio whose first capability is importing filament profiles end to end; further capabilities may follow. It is called `bamboozle`, the owner's choice on 2026-12-29; the earlier name `bambu` read as Bambu Lab's own product and is retired.

### Where the catalogue comes from (researched 2026-12-29)

Polymaker publishes its presets in one place: the repository `Polymaker3D/Polymaker-Preset` (branch `main`), served at `https://presets.polymaker.com/`. Fetched and seen on that date:

- **Index, one request:** `https://presets.polymaker.com/index.json` (about 477 kB) lists every preset with `material`, `brand`, `model`, `slicer`, `path`, `filename`, `updatedAt` and `compatiblePrinters[].fullName`. Of 846 presets, 526 are for Bambu Studio, across 71 materials and the models A1, A1M, A2L, H2C, H2D, H2S, P1P, P1S, P2S, X1 and X2D.
- **A preset file:** the site's base plus the percent-encoded `path`; names hold spaces, `+` and `@`.
- **No bundle is hosted.** The site builds each `.bbsflmt` in the visitor's browser. The catalogue therefore fetches the preset JSON itself; it does not need a bundle.
- **Stored names differ from installed names.** A stored preset is one file per material and printer model, named `<material> @BBL <model>`, and names the printers it is for in `compatible_printers`. The site's bundle names one preset per printer, `<material> @<printer preset name>`, which is the name this tool installs under.
- **Irregularities to tolerate:** the slicer is spelled both `OrcaSlicer` and `Orcaslicer`; one entry names a model `H3C`; 134 Bambu Studio entries are marked `missingExtruderVariants`, their missing nozzle options left `nil`.
- **Licence:** the repository carries the MIT licence. Nothing speaks of the preset files in particular, so fetching them for the user at run time rests on the repository-wide licence; the tool ships none of them.

Not verified: whether the site rewrites `name` and `filament_settings_id` inside a preset when it builds a bundle; whether the index always matches the files (it was four days older than the last change).

The printers to offer profiles for are read from Studio's settings file, `BambuStudio.conf`, whose `models` list holds each model set up with its nozzle sizes.

Fetching needs an HTTP client, which this repository does not yet hold; it enters through the adoption gate like every other dependency.
