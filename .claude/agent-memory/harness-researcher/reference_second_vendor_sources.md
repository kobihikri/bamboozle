---
name: second-vendor-preset-sources
description: Which filament vendors besides Polymaker publish machine-fetchable Bambu Studio presets, and which are already Bambu Studio system presets (checked 2026-12-30)
metadata:
  type: reference
---

Checked 2026-12-30 while looking for a second vendor after [[polymaker-preset-source]].

- colorFabb is the only other vendor found with an official, licensed, machine-fetchable source: GitHub `colorfabb/printer-profiles` (branch `main`, MIT, linked from `https://colorfabb.com/filament-profiles`). Layout `BambuStudio/filament/<name>.json` (53 files) and `BambuStudio/process/` (5 files). No index file: enumerate with the GitHub git-trees API. One preset per filament, no per-printer variants, `compatible_printers: []`, `filament_vendor: ["Generic"]`, no `inherits`.
- Already shipped inside Bambu Studio (`bambulab/BambuStudio`, `resources/profiles/BBL/filament`): `SUNLU/` (62 files), `Polymaker/` (21), plus top-level `Overture*` (32), `PolyLite*` (55), `PolyTerra*` (14), `eSUN PLA+*` (14). No Elegoo, Creality, Prusament, colorFabb, Extrudr, Spectrum, Siraya, Kingroon or JAYO filament presets there.
- eSUN (`https://www.esun3d.com/parameters-download`) and Overture's profile pages return 403/404 to automated fetches; their format and terms could not be read without a browser.

Counts drift; re-run the tree query rather than trusting them.
