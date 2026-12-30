# What was looked up for the redesign (2026-12-30)

Findings of a delegated researcher, with its sources. Nothing here was
re-checked by a second reader.

## A second filament vendor

What already ships inside Bambu Studio as system filaments
(`resources/profiles/BBL/filament` of `bambulab/BambuStudio`, 2,231
entries): SUNLU 62 files, Overture 32, Polymaker 90, eSUN 14 (PLA+ only).
Importing what Studio already carries adds little.

| Vendor | What it publishes for Bambu Studio | Verified | Notes |
|---|---|---|---|
| colorFabb | <https://github.com/colorfabb/printer-profiles>, linked from <https://colorfabb.com/filament-profiles>: `BambuStudio/filament/*.json`, 53 files, MIT | yes | no index file (the repository's file tree serves); one preset per filament, no per-printer or per-nozzle variants; `compatible_printers` empty, `filament_vendor` "Generic"; also 5 process presets; "optimized for 0.4mm nozzle" |
| eSUN | <https://www.esun3d.com/parameters-download>: by a search snippet, one package per printer brand, JSON | no: the page refused automated reading (403) | likely the most popular of the candidates; only its PLA+ is bundled in Studio |
| Overture | an official page of ZIPs importable as configs, by search results | no: both addresses answered 404 | 32 presets already bundled |
| Siraya Tech | per printer on its site, some inside project files | no | — |
| Prusament, Elegoo, Extrudr, Spectrum | no vendor-published Bambu Studio profiles found | absence of search hits only | — |

No sales or market-share figure was obtained for any vendor.

### eSUN, as seen in a browser (owner's choice, 2026-12-30)

The owner chose eSUN as the second vendor, its page to be checked first.
Opened in Firefox on the recording machine, the page reads: "Calibrated,
slicer-ready profiles for eSUN filaments ... free, no account needed";
"17 printer models — Bambu Lab and Creality, one package per brand";
"Ready for common slicers — Bambu Studio, OrcaSlicer and Creality Print";
"After downloading, use File → Import → Import Configs in your slicer, or
drag the .json files into an open window." Its download list holds six
packages, each dated 2026-11-30: Anycubic.zip 15.3 KB, Bambu_Lab.zip
565.2 KB, Creality.zip 121.2 KB, Elegoo.zip 22.1 KB, Flashforge.zip
21.7 KB, Snapmaker.zip 40.9 KB. The site carries "Terms & Conditions" and
"Intellectual Property Rights" pages.

Bambu_Lab.zip, downloaded with the owner's leave to the recording machine
only (578,765 bytes): 1,175 JSON files in one folder per printer under
`Bambu Lab/` — A1, A1 Mini, A2L, H2C, H2D, H2S, H3C, P1P, P1S, P2S, X1,
X1C, X2D among them. `H2C/` holds 98 files, a pair per filament:
`H2C eSUN ABS Filament.json` and `H2C eSUN ABS Process.json`. The filament
file reads `"from": "User"`, `"inherits": "Generic ABS @BBL H2C 0.4
nozzle"`, `"name": "H2C eSUN ABS Filament"`, `"version": "2.5.0.14"`. So:
one filament preset per printer, 0.4 nozzle, inheriting Studio's generic
preset the way Polymaker's do; the tool would import the Filament files,
rename them `eSUN ABS @Bambu Lab H2C 0.4 nozzle`, and leave the Process
files alone. A Snapmaker.zip (41,909 bytes) was also downloaded there by
a mis-aimed click; it was not opened.

eSUN's terms (<https://www.esun3d.com/wiki/terms-conditions>, read in the
same browser; a shop's general terms in nineteen sections, hosted on the
Ueeshop platform). Section 2, General Conditions, says: "You agree not to
reproduce, duplicate, copy, sell, resell or exploit any portion of the
Service ... without express written permission by us." Nothing on the
download page itself grants more than "free, no account needed". The
"Intellectual Property Rights" page is empty.

The terms were then read whole, all nineteen sections, and recorded in
`docs/research/2026-12-30-esun-terms/RESEARCH.md`. Section 12 forbids
using the site to "spider, crawl, or scrape". What follows for the tool:
it never carries or republishes eSUN's files, and eSUN's package is
brought, not fetched: the person downloads it from eSUN's page and the
tool finds it.

Not yet known: the package's address and whether it is stable, other
nozzle sizes, and the vendor field's value. The page answers a script with 403, so a plain
request from the tool may be refused where a browser is served.

## ratatui

- Version 0.30.2 (2026-06-19), needs Rust 1.88 or newer
  (<https://ratatui.rs/installation/>). It uses crossterm 0.29 by default,
  the version this repository pins; keep the direct crossterm dependency
  on the same major version.
- Rendering is immediate-mode: every frame redraws everything inside
  `Terminal::draw` and the library sends only what changed. It does not
  read input. `ratatui::run` for ordinary applications; `init` and
  `restore` for a hand-written loop; `init` installs a panic hook that
  puts the terminal back
  (<https://docs.rs/ratatui/0.30.2/ratatui/fn.init.html>).
- Tests without a terminal: `TestBackend::new(width, height)`, then
  `assert_buffer_lines` or a snapshot
  (<https://ratatui.rs/recipes/testing/snapshots/>).
- Widgets: List, Table, Scrollbar, Gauge, LineGauge, Paragraph, Tabs,
  Block, Clear. No checkbox or grouped-list widget: headings and ticks are
  rows the application composes.
- Not an async library; a plain loop of read key, update, draw may do
  (<https://ratatui.rs/faq/>). A worker thread sending progress over a
  channel is the researcher's inference, not a documented recipe.
- Windows: keys arrive on press and on release; act on presses only.
  True colour may glitch where unsupported; use the named colours.

Not read: ratatui's licence; any official word on the legacy Windows
console's colours.
