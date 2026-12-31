---
name: polymaker-preset-source
description: Where Polymaker officially publishes slicer filament presets and the machine-readable index a CLI can GET (verified 2026-12-29)
metadata:
  type: reference
---

Polymaker's official preset source is the GitHub repository `Polymaker3D/Polymaker-Preset` (default branch `main`, MIT licence), published through GitHub Pages at `https://presets.polymaker.com/`.

- Index: `https://presets.polymaker.com/index.json` (same bytes at `https://raw.githubusercontent.com/Polymaker3D/Polymaker-Preset/main/index.json`); keys `version, updatedAt, materials, brands, models, slicers, presets`.
- File: `<base>/` + URL-encoded `presets[].path`, layout `preset/<Material>/<Brand>/<Model>/<Slicer>/<Material> @<Brand> <Model>.json`.
- No `.bbsflmt` files are stored anywhere; the site builds them in the browser with JSZip (`app.js`), renaming each preset to `<material> @<compatible printer full name>`.
- Stored preset names are `... @BBL H2C`, not `... @Bambu Lab H2C 0.4 nozzle`; the long form only exists in bundles the site generates.

- There is no server API for presets (re-checked 2026-12-30): the site's whole interface is `index.json` plus static files; `worker/subscribe` in the repo is only a newsletter sign-up. The site's build step rewrites `name` alone, never `filament_settings_id` or `compatible_printers`.
- Full evidence packet: `docs/research/2026-12-30-polymaker-preset-delivery/RESEARCH.md` (research records live under `docs/research/`, indexed by `index.jsonl`).

Counts drift (526 Bambu Studio presets on 2026-12-29); re-read the index rather than trusting this number. Related: [[bambu-studio-bundle-format]].
