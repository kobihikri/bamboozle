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
