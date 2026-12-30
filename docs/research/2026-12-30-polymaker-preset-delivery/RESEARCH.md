```json
{
  "question": "How does Polymaker's own preset tool deliver Bambu Studio filament presets, and what is the most efficient machine way to obtain the presets a user needs?",
  "date": "2026-12-30",
  "slug": "polymaker-preset-delivery",
  "sources": [
    {"url": "https://presets.polymaker.com/", "fetched": "2026-12-30", "standing": "primary: vendor site, index.html 368143 bytes"},
    {"url": "https://presets.polymaker.com/app.js", "fetched": "2026-12-30", "standing": "primary: vendor source, 96544 bytes, last-modified 2026-12-14, etag \"6b1f8e83-17920\""},
    {"url": "https://presets.polymaker.com/index.json", "fetched": "2026-12-30", "standing": "primary: vendor index, 477418 bytes, version 1.0, etag \"6b1f8e83-748ea\""},
    {"url": "https://presets.polymaker.com/preset/PolyLite%20PLA/BBL/H2D/BambuStudio/PolyLite%20PLA%20@BBL%20H2D.json", "fetched": "2026-12-30", "standing": "primary: one sample preset, 5562 bytes"},
    {"url": "https://api.github.com/repos/Polymaker3D/Polymaker-Preset", "fetched": "2026-12-30", "standing": "primary: GitHub API repository record"},
    {"url": "https://api.github.com/repos/Polymaker3D/Polymaker-Preset/git/trees/main?recursive=1", "fetched": "2026-12-30", "standing": "primary: GitHub API tree listing, truncated false"},
    {"url": "https://api.github.com/repos/Polymaker3D/Polymaker-Preset/releases", "fetched": "2026-12-30", "standing": "primary: GitHub API, answered []"},
    {"url": "https://raw.githubusercontent.com/Polymaker3D/Polymaker-Preset/main/README.md", "fetched": "2026-12-30", "standing": "primary: vendor documentation"},
    {"url": "https://raw.githubusercontent.com/Polymaker3D/Polymaker-Preset/main/bbsfltLogic.md", "fetched": "2026-12-30", "standing": "primary: vendor note on the bundle format"},
    {"url": "https://raw.githubusercontent.com/Polymaker3D/Polymaker-Preset/main/worker/subscribe/README.md", "fetched": "2026-12-30", "standing": "primary: vendor documentation of its only server component"},
    {"url": "https://raw.githubusercontent.com/Polymaker3D/Polymaker-Preset/main/.github/workflows/auto-update-index-json.yml", "fetched": "2026-12-30", "standing": "primary: vendor workflow"},
    {"url": "https://wiki.polymaker.com/polymaker-products/printer-profiles/filament-preset-downloader", "fetched": "2026-12-30", "standing": "vendor wiki, read through a summarising fetcher, not byte-exact"},
    {"url": "https://www.layerhub3d.com/", "fetched": "2026-12-30", "standing": "linked from the vendor site, read through a summarising fetcher, not byte-exact"}
  ],
  "verdict": "answered",
  "tags": ["polymaker", "bambu-studio", "bbsflmt", "preset", "acquisition", "catalogue", "github-pages", "index.json"],
  "staleness": {"class": "volatile", "review_by": "2027-03-30"}
}
```

# How Polymaker's preset tool delivers Bambu Studio presets

## Question

How does Polymaker's own preset tool deliver Bambu Studio filament presets, and what is the
most efficient machine way to obtain the presets a user needs? In particular: is there a
server-side API, what does the site request and in which order, and how is the downloaded
file assembled.

## Findings

Labels: DOCUMENTED (the source says or does it, seen in its bytes), INFERENCE (reasoned from
documented facts), ASSUMPTION (not checked).

### 1. What the front end does: static files only, no server API for presets

- DOCUMENTED. The page loads four scripts that matter: `analytics.js`, JSZip 3.10.1 from
  jsDelivr, `i18n.js`, `app.js`. Source: `index.html` lines 20 and 12432-12434
  (`<script src="https://cdn.jsdelivr.net/npm/jszip@3.10.1/dist/jszip.min.js">`,
  `<script src="i18n.js">`, `<script src="app.js">`).
- DOCUMENTED. `app.js` lines 1-4 name every preset URL the site will ever request:
  `var INDEX_JSON_URL = './index.json';` and `var RAW_BASE = '';` under the comment
  `// Same repo: index.json and preset files are served from the same origin as the page`.
- DOCUMENTED. Request 1 is the index, unconditionally at load: `app.js` line 687
  `fetch(INDEX_JSON_URL)`. No query parameter, no header.
- DOCUMENTED. Every later preset request is one GET of a static file whose URL is the index
  entry's path run through `encodeURI`: `app.js` line 630
  `var url = preset.url || (preset.path ? (RAW_BASE + encodeURI(preset.path)) : '#');` and
  line 1705 `var url = p.path ? (base + encodeURI(p.path)) : '#';`. The fetch is
  `fetch(url, { mode: 'cors' })` (lines 637, 1056, 1858, 1907, 1975).
- DOCUMENTED. The fetches for a selection run in parallel, one per selected source preset,
  and are joined with `Promise.all(fetchPromises)` (`app.js` lines 624-655). A failed fetch
  is logged and that preset is dropped; the bundle is still built (lines 647-650).
- DOCUMENTED. The only query parameter `app.js` reads is `theme`: line 94-95
  `new URLSearchParams(window.location.search || '')` then `params.get('theme')`.
- DOCUMENTED. Nothing is uploaded to build a bundle. All archives are made with
  `new JSZip()` and `generateAsync({ type: 'blob' })` and handed to the browser through an
  object URL (`app.js` lines 523, 566-572, 1040, 1083, 1248, 1296, 1306).
- DOCUMENTED. The site is GitHub Pages: response header `server: GitHub.com`; the
  repository has `has_pages: true` and a `CNAME` file. GitHub Pages serves static files.
- DOCUMENTED. The repository's one server component is unrelated to presets:
  `worker/subscribe/` is a Cloudflare Worker whose README opens "The banner POSTs emails to
  this Worker. The Worker writes contacts to a dedicated Brevo list, `LayerHub Waitlist`."
- DOCUMENTED. Probed paths answered 404 on 2026-12-30: `/api/`, `/api/presets`,
  `/api/v1/presets`, `/download`, `/bundle.zip`, `/manifest.json`, `/presets.json`.
- DOCUMENTED. Other network traffic of the page is analytics only: Google Tag Manager,
  Klaviyo and PostHog (`index.html` lines 22 and 32; `analytics.js` `api_host:
  'https://us.i.posthog.com'`). `app.js` `trackUsageEvent` sends `download_bundle`,
  `download_selected`, `download_single`, `download_bundle_batch` events after a download.
- INFERENCE. The "dedicated API" of this tool is `index.json` plus the static preset files.
  There is no bundle, zip or download endpoint and no versioned API path; the index's own
  `"version": "1.0"` field is the only version marker.

### 2. How the downloaded file is assembled

All of this is DOCUMENTED in `app.js` unless marked.

- One source preset becomes one output preset per printer named in the preset's own
  `compatible_printers` array (read from the fetched preset, not from the index): lines
  328-355, `var filename = material + ' @' + printerName + '.json';`.
- The only field rewritten inside a preset is `name`: lines 553-557
  `modifiedData.name = nameWithoutExtension;` then `JSON.stringify(modifiedData, null, 4)`.
  `filament_settings_id`, `compatible_printers`, `filament_id`, `setting_id`, `inherits` and
  `from` are never assigned anywhere in `app.js` (a search of the file for
  `filament_settings_id`, `setting_id` and `filament_id` finds no line). The same rewrite is
  repeated at lines 603-605, 1123-1126 and 1285-1289.
- A source preset with no `compatible_printers` is left out of the output: lines 544-551,
  "Skipping preset without compatible_printers".
- Why the rewrite exists, in the vendor's words (`index.html` line 12130-12131): "BambuStudio
  matches filament presets to printers by checking whether the full printer preset name
  (e.g. "Bambu Lab X1 Carbon 0.4 nozzle") appears inside the preset's `name` field.
  Polymaker source files use the abbreviation `@BBL X1`, so the substring check fails and AMS
  slot temperature / type do not populate" and "Download presets using the JSON or .bbsflmt
  buttons on this page — do not copy raw JSON files directly from GitHub."
- When two source presets of one material yield the same output name, the site asks the
  visitor which to keep (`findDuplicateFilenames`, lines 363-420;
  `showDuplicateResolutionDialog`, line 2342; `filterDuplicates`, line 2450).
- Folder inside a bundle: the vendor, taken from the preset's `filament_vendor[0]`, else the
  word after `@` in the file name, else the brand path segment (lines 296-320). The index
  entries carry no `filament_vendor`, and the mapping passes the index entry, so for a stored
  file named `... @BBL H2D.json` the folder resolves to `BBL` — INFERENCE from lines 298-308
  and the index entry shape; no generated bundle was opened to confirm.
- `bundle_structure.json` (lines 470-478, written with two-space indent at line 563), keys in
  this order: `bundle_id` = `'0_' + filamentName + '_' + <unix seconds>`, `bundle_type` =
  `'filament config bundle'`, `filament_name`, `filament_vendor` = list of
  `{ filament_path: ['<vendor>/<file>.json', ...], vendor: '<vendor>' }`, `version` =
  `'02.05.00.56'`.
- Four download shapes:

| Button | Output file | Layout | Lines |
|---|---|---|---|
| Row `.bbsflmt` (one source preset) | `<material, sanitised>-<YYYY-MM-DD>.bbsflmt`; several presets `polymaker-bundle-<n>-<date>.bbsflmt` | `bundle_structure.json` + `<vendor>/<material> @<printer>.json` | 273-289, 516-588 |
| Bundle of a selection | `polymakerPresetBundle-<number of materials>.zip` | outer zip holding one `<material, sanitised>.bbsflmt` per material, each as above | 1227-1311 |
| Selection as plain zip | `polymaker-presets-<n>.zip` | folder `polymaker-presets/` with the expanded, renamed JSON files; no manifest | 1040-1087, 1113-1127 |
| Row `JSON` for Bambu Studio | `<material>.zip` | renamed JSON files at the root; no manifest | 1890-1927 |

- The sample stored preset (`PolyLite PLA @BBL H2D.json`, 5562 bytes) carries
  `"name": "PolyLite PLA @BBL H2D"`, `"filament_settings_id": ["PolyLite PLA @BBL H2D"]`,
  `"compatible_printers": ["Bambu Lab H2D 0.4 nozzle"]`, `"filament_vendor": ["Polymaker"]`,
  `"from": "User"`, `"inherits": ""`, `"version": "0.0.0.0"`, `"filament_id": "PMPL15"`.
  INFERENCE: after the site's rewrite its `name` is `PolyLite PLA @Bambu Lab H2D 0.4 nozzle`
  while `filament_settings_id` still reads `PolyLite PLA @BBL H2D`.
- The site shows two warnings before a Bambu Studio download: missing nozzle variants
  (`missingExtruderVariants` from the index, lines 1003-1031) and "restart Bambu Studio after
  import" (`showBambuRestartWarning`; `index.html` lines 12172-12176 cite BambuStudio issue
  10583).

### 3. Documentation, releases, other official tools

- DOCUMENTED. The README documents a download page and manual import only. Its "Download
  Presets" section is one line: "Visit our download page: https://presets.polymaker.com".
  It names no API, no CLI and no endpoint. It says of the index: "Check the `index.json`
  file for the latest update timestamp (`updatedAt` field)" and lists `index.json` as
  "Auto-generated index of all presets".
- DOCUMENTED. No releases: the GitHub API releases listing answered `[]`; the repository
  record has `has_downloads: false`.
- DOCUMENTED. Top-level tree (GitHub API, not truncated): `.github`, `AGENTS.md`, `CNAME`,
  `DESIGN.md`, `LICENSE`, `README.md`, `TEST_COVERAGE.md`, `TEST_RIGOR.md`, `analytics.js`,
  `app.js`, `assets`, `bbsfltLogic.md`, `docs`, `favicon.ico`, two Google verification
  files, `i18n.js`, `index.html`, `index.json`, `package-lock.json`, `package.json`,
  `preset`, `robots.txt`, `scripts`, `sitemap.xml`, `style.css`, `tests`, `worker`. No CLI
  and no API directory.
- DOCUMENTED. `package.json` scripts are tests and generators only (`generate-index`,
  `generate-seo`); the index is produced by `scripts/generate-index-json.mjs`, run by the
  workflow `auto-update-index-json.yml` on pull requests touching `preset/**`.
- DOCUMENTED (summarised fetch). Polymaker's wiki page "filament preset downloader" embeds
  `https://presets.polymaker.com/` and describes selecting a slicer, filament and printer and
  downloading, with bulk download; it names no API and no other tool.
- DOCUMENTED (summarised fetch). LayerHub, linked from the site's banner
  (`index.html` line 12003, `https://www.layerhub3d.com`), describes itself as "a community
  knowledge base for 3D printing settings" using "JSON configuration import for Orca-based
  slicers and INI import for PrusaSlicer". No API, app or CLI is stated on its front page.
- INFERENCE. Polymaker's dedicated tool is the web page at presets.polymaker.com (the "Filament
  Preset Downloader" of the wiki); its machine interface is the static index and files. No
  other official tool or API was found.

### 4. Sizes and counts

- DOCUMENTED. `index.json`: 477418 bytes (`content-length: 477418`); 22213 bytes on the wire
  with gzip (`curl --compressed`, `size_download` 22213).
- DOCUMENTED. Index entries by slicer: 526 `BambuStudio`, 111 `Orcaslicer`, 67 `OrcaSlicer`,
  56 `ElegooSlicer`, 48 `CrealityPrint`, 38 `PrusaSlicer`; 846 in all. Newest `updatedAt` in
  the file: `2026-12-10T15:00:20+08:00`.
- DOCUMENTED. Preset blobs in the tree: 846, 4341578 bytes in all. Of these 526 are under a
  `BambuStudio` folder: 3302736 bytes, smallest 2330, largest 11308, mean 6279.
- DOCUMENTED. GitHub API `size` for the repository: 13537 (kilobytes by the API's
  convention). `pushed_at` 2026-12-14T06:36:19Z; licence MIT; default branch `main`.
- INFERENCE. Cost of a selection the way the site does it: 1 request for the index plus 1
  request per selected source preset (one per material and printer model), each about 2-11 kB
  raw, run in parallel. Ten presets cost about 11 requests and, uncompressed, about 63 kB of
  presets plus the index. All 526 Bambu Studio presets are 3.3 MB over 526 requests.

### 5. Caching headers of index.json (2026-12-30 15:38 GMT)

DOCUMENTED, verbatim:

```
last-modified: Mon, 14 Dec 2026 06:36:51 GMT
etag: "6b1f8e83-748ea"
expires: Wed, 30 Dec 2026 15:48:41 GMT
cache-control: max-age=600
access-control-allow-origin: *
vary: Accept-Encoding
content-length: 477418
```

- DOCUMENTED. A conditional request with `If-None-Match: "6b1f8e83-748ea"` answered 304 with
  0 bytes.
- DOCUMENTED. A preset file carries the same shape of headers; the sample answered
  `etag: "6b1f8e83-15ba"`, `last-modified: Mon, 14 Dec 2026 06:36:51 GMT`,
  `cache-control: max-age=600`.
- INFERENCE. The ETag's first half (`6b1f8e83`) is the same for `index.json`, `app.js` and
  the sample preset and all three share one `last-modified`, so it marks the site deployment,
  not the file: every file's ETag changes at each deployment whether or not its bytes did.

## Verdict

Answered. No server-side API exists for presets. Polymaker's tool is a static site: one GET
of `index.json`, then one GET per selected preset file at `<base>/<encodeURI(path)>`, then
assembly in the browser. The bundle it hands over is derived, not stored: per printer in the
preset's `compatible_printers` one copy, with `name` rewritten to
`<material> @<printer full name>` and nothing else changed.

Acquisition shapes the evidence supports:

- **Index plus per-preset files, fetched on demand** — the site's own sequence; conditional
  requests are honoured (304 on a matching ETag).
- **A bundle the user downloaded from the site** — a `.bbsflmt`, or the zip of `.bbsflmt`
  files, or a plain zip of JSON files, whose layouts are given above.
- **The whole repository as one archive** — exists as a GitHub facility, 13.5 MB by the API's
  figure against 3.3 MB of Bambu Studio presets; not examined.

No shape exists in which Polymaker serves one ready-made package of chosen presets.

## Could not verify

- No generated bundle was opened: the layout and the folder name (`BBL`) are read from the
  source code, not from a file the site produced. Downloading one bundle in a browser and
  listing it would settle it.
- Whether any stored preset lists more than one printer in `compatible_printers`, and how
  many selections trigger the duplicate-name dialog. Reading every Bambu Studio entry's
  `compatiblePrinters` in the index would settle it.
- Whether the index matches the files at every moment. The index's newest `updatedAt` is
  2026-12-10 and the deployment is dated 2026-12-14; the workflow regenerates it only on pull
  requests.
- Whether Bambu Studio needs `filament_settings_id` to equal `name`. The site leaves them
  different; Bambu Studio's source would settle what it does with the mismatch.
- The wiki and LayerHub pages were read through a summarising fetcher, so their quotations
  are not byte-exact. Polymaker's LayerHub announcement page answered HTTP 403.
- Rate limits of GitHub Pages for many parallel requests were not measured.
- `i18n.js` (134907 bytes) was not read; it is loaded before `app.js` and supplies `t()`.
  `AGENTS.md` and `DESIGN.md` of the vendor repository were searched for "API" and
  "endpoint" with no match, but not read in full.

## Sources

- https://presets.polymaker.com/ (index.html, 368143 bytes, 2026-12-30)
- https://presets.polymaker.com/app.js (96544 bytes, last-modified 2026-12-14)
- https://presets.polymaker.com/index.json (477418 bytes, version 1.0)
- https://presets.polymaker.com/preset/PolyLite%20PLA/BBL/H2D/BambuStudio/PolyLite%20PLA%20@BBL%20H2D.json
- https://api.github.com/repos/Polymaker3D/Polymaker-Preset
- https://api.github.com/repos/Polymaker3D/Polymaker-Preset/git/trees/main?recursive=1
- https://api.github.com/repos/Polymaker3D/Polymaker-Preset/releases
- https://raw.githubusercontent.com/Polymaker3D/Polymaker-Preset/main/README.md
- https://raw.githubusercontent.com/Polymaker3D/Polymaker-Preset/main/bbsfltLogic.md
- https://raw.githubusercontent.com/Polymaker3D/Polymaker-Preset/main/worker/subscribe/README.md
- https://raw.githubusercontent.com/Polymaker3D/Polymaker-Preset/main/.github/workflows/auto-update-index-json.yml
- https://raw.githubusercontent.com/Polymaker3D/Polymaker-Preset/main/package.json
- https://wiki.polymaker.com/polymaker-products/printer-profiles/filament-preset-downloader
- https://www.layerhub3d.com/
